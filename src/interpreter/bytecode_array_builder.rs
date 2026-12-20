// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-builder.cc, src/interpreter/bytecode-array-builder.h

use std::ptr;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::modules;
use crate::src::ast::ast::{AstNode, BinaryOperation, Expression, NaryOperation, NewNumber, Statement, TheHoleValue};
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString, EmptyString, Factory};
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::flags::{DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags, Flags};
use crate::src::base::logging::{cmp_le_impl_i32, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::checked_cast;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, ContextMode, CreateArgumentsType, LanguageMode, LookupHoistingMode,
    MaybeAssignedFlag, NO_SOURCE_POSITION, TypeofMode, UNINITIALIZED_EMBEDDED_FEEDBACK,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory_base::{
    AllocateRaw, AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, DirectHandle,
    EmptyFixedArray, FactoryBase, InitDontPublish, Isolate, NewRawStringWithMap, NewTrustedByteArray, ReadOnlyRoots,
    RootsTable,
};
use crate::src::interpreter::bytecode_array_writer::BytecodeArrayWriter;
use crate::src::interpreter::bytecode_flags_and_tokens::{LiteralFlag, StoreLookupSlotFlags, TestTypeOfFlags};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_operands::{OperandType, OperandTypeInfo, implicit_register_use};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::{
    BytecodeRegisterOptimizer, BytecodeRegisterOptimizerBytecodeWriter,
};
use crate::src::interpreter::bytecode_source_info::{BytecodeSourceInfo, BytecodeSourceInfoPositionType};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::constant_array_builder::{
    ConstantArrayBuilder, IteratorSymbol, NanValue, NewTrustedFixedArray,
};
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::interpreter::interpreter_intrinsics::IntrinsicsHelper;
use crate::src::numbers::conversions::{BigintProcessor, Construct, StringToBigIntHelper, double_to_smi_integer};
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedSmi};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::parsing::token::TokenValue;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::isolate::ForSandbox;
use crate::src::zone::zone::{Zone, ZoneObject};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::FEEDBACK_IS_EMBEDDED, src::common::globals::VariableMode,
    src::common::globals::kJSArgcReceiverSlots, src::interpreter::bytecode_operands::OperandSize,
    src::runtime::runtime::Runtime,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilder {
    pub zone: *mut Zone,
    pub feedback_vector_spec: *mut FeedbackVectorSpec,
    pub bytecode_generated: bool,
    pub constant_array_builder: ConstantArrayBuilder,
    pub handler_table_builder: HandlerTableBuilder,
    pub parameter_count: u16,
    pub max_arguments: u16,
    pub local_register_count: i32,
    pub register_allocator: BytecodeRegisterAllocator,
    pub bytecode_array_writer: BytecodeArrayWriter,
    pub register_optimizer: *mut BytecodeRegisterOptimizer,
    pub latest_source_info: BytecodeSourceInfo,
    pub deferred_source_info: BytecodeSourceInfo,
    pub potentially_throwing_bytecode_count: i32,
}

impl BytecodeArrayBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConstantArrayBuilder::destroy(&raw mut (*this).constant_array_builder); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToBooleanMode {
    /// Perform ToBoolean conversion on accumulator.
    ConvertToBoolean,
    /// Accumulator is already a Boolean.
    AlreadyBoolean,
}

/// JavaScript defines two kinds of 'nil'.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NilValue {
    NullValue,
    UndefinedValue,
}

impl BytecodeArrayBuilder {
    /// Get the number of parameters expected by function.
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> u16 { (*this).parameter_count }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments }

    #[inline]
    pub unsafe fn update_max_arguments(this: *mut Self, max_arguments: i32) {
        let _cmp = cmp_le_impl_i32(max_arguments, Code::MAX_ARGUMENTS);
        rt::check!(_cmp, v8_fatal, c"max_arguments <= Code::kMaxArguments");
        (*this).max_arguments = (*this).max_arguments.max(max_arguments as u16);
    }

    /// Get the number of locals required for bytecode array.
    #[inline]
    // DCHECK_GE(local_register_count, 0);
    pub unsafe fn locals_count(this: *const Self) -> i32 { (*this).local_register_count }

    #[inline]
    pub unsafe fn potentially_throwing_bytecode_count(this: *const Self) -> i32 {
        (*this).potentially_throwing_bytecode_count
    }

    /// Returns the number of fixed (non-temporary) registers.
    #[inline]
    pub unsafe fn fixed_register_count(this: *const Self) -> i32 { Self::locals_count(this) }

    /// Returns the number of fixed and temporary registers.
    #[inline]
    // DCHECK_LE(fixed_register_count(), register_allocator()->maximum_register_count());
    pub unsafe fn total_register_count(this: *const Self) -> i32 {
        BytecodeRegisterAllocator::maximum_register_count(Self::register_allocator(this))
    }

    /// Creates a new handler table entry and returns a {hander_id} identifying the
    /// entry, so that it can be referenced by above exception handling support.
    #[inline]
    pub unsafe fn new_handler_entry(this: *mut Self) -> i32 {
        HandlerTableBuilder::new_handler_entry(Self::handler_table_builder(this))
    }

    #[inline]
    pub unsafe fn get_register_optimizer(this: *mut Self) -> *mut BytecodeRegisterOptimizer {
        (*this).register_optimizer
    }

    #[inline]
    pub unsafe fn set_statement_position(this: *mut Self, stmt: *mut Statement, is_breakable: bool) {
        Self::set_statement_position_i32(this, (*stmt).base.position(), is_breakable);
    }

    #[inline]
    pub unsafe fn maybe_pop_source_position(this: *mut Self, scope_start: i32) -> optional<BytecodeSourceInfo> {
        if !BytecodeSourceInfo::is_valid(&raw const (*this).latest_source_info)
            || BytecodeSourceInfo::source_position(&raw const (*this).latest_source_info) < scope_start
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut source_info = (*this).latest_source_info;
        BytecodeSourceInfo::set_invalid(&raw mut (*this).latest_source_info);
        optional::from_value_4(&raw mut source_info)
    }

    #[inline]
    pub unsafe fn push_source_position(this: *mut Self, source_info: *mut BytecodeSourceInfo) {
        rt::dcheck!(!BytecodeSourceInfo::is_valid(&raw const (*this).latest_source_info));
        (*this).latest_source_info = *source_info;
    }

    #[inline]
    pub unsafe fn set_statement_position_i32(this: *mut Self, position: i32, is_breakable: bool) {
        if position == NO_SOURCE_POSITION {
            return;
        }
        BytecodeSourceInfo::make_statement_position(&raw mut (*this).latest_source_info, position, is_breakable);
    }

    #[inline]
    pub unsafe fn set_expression_position(this: *mut Self, expr: *mut Expression) {
        Self::set_expression_position_i32(this, (*expr).base.position());
    }

    #[inline]
    pub unsafe fn set_expression_position_i32(this: *mut Self, position: i32) {
        if position == NO_SOURCE_POSITION {
            return;
        }
        if !BytecodeSourceInfo::is_statement(&raw const (*this).latest_source_info) {
            // Ensure the current expression position is overwritten with the
            // latest value.
            BytecodeSourceInfo::make_expression_position(&raw mut (*this).latest_source_info, position);
        }
    }

    #[inline]
    pub unsafe fn set_expression_as_statement_position(this: *mut Self, mut expr: *mut Expression, is_breakable: bool) {
        // A binary comma expression is positioned at its right operand, which the
        // parser uses as the end of the preceding arrow function parameter's
        // initializer. As a statement, it starts at its leftmost operand instead,
        // which can also be nested in the first operand of an n-ary one.
        loop {
            if (*expr).base.is_binary_operation()
                && matches!(BinaryOperation::op(AstNode::as_binary_operation(expr as *mut AstNode)), TokenValue::Comma)
            {
                expr = BinaryOperation::left(AstNode::as_binary_operation(expr as *mut AstNode));
            } else if (*expr).base.is_nary_operation()
                && matches!(NaryOperation::op(AstNode::as_nary_operation(expr as *mut AstNode)), TokenValue::Comma)
            {
                expr = NaryOperation::first(AstNode::as_nary_operation(expr as *mut AstNode));
            } else {
                break;
            }
        }
        Self::set_statement_position_i32(this, (*expr).base.position(), is_breakable);
    }

    #[inline]
    pub unsafe fn remainder_of_block_is_dead(this: *const Self) -> bool {
        BytecodeArrayWriter::remainder_of_block_is_dead(&raw const (*this).bytecode_array_writer)
    }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> usize {
        BytecodeArrayWriter::current_bytecode_size(&raw const (*this).bytecode_array_writer)
    }

    /// Accessors
    #[inline]
    pub unsafe fn register_allocator_mut(this: *mut Self) -> *mut BytecodeRegisterAllocator {
        &raw mut (*this).register_allocator
    }

    #[inline]
    pub unsafe fn register_allocator(this: *const Self) -> *const BytecodeRegisterAllocator {
        &raw const (*this).register_allocator
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn constant_array_builder(this: *mut Self) -> *mut ConstantArrayBuilder {
        &raw mut (*this).constant_array_builder
    }

    #[inline]
    pub unsafe fn handler_table_builder(this: *mut Self) -> *mut HandlerTableBuilder {
        &raw mut (*this).handler_table_builder
    }
}

impl rt::Destroy for BytecodeArrayBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayBuilder) { BytecodeArrayBuilder::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTrackingScope {
    pub builder: *mut BytecodeArrayBuilder,
    pub start_count: i32,
}

impl ThrowTrackingScope {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeArrayBuilder) -> Self {
        Self { builder, start_count: BytecodeArrayBuilder::potentially_throwing_bytecode_count(builder) }
    }

    #[inline]
    pub unsafe fn has_emitted_throwing_bytecode(self) -> bool {
        BytecodeArrayBuilder::potentially_throwing_bytecode_count(self.builder) > self.start_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransferWriter {
    pub base: BytecodeRegisterOptimizerBytecodeWriter,
    pub builder: *mut BytecodeArrayBuilder,
}

impl RegisterTransferWriter {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeArrayBuilder) -> Self {
        let mut this = Self { base: BytecodeRegisterOptimizerBytecodeWriter::new(), builder };
        this.base.vptr = rt::table!(REGISTER_TRANSFER_WRITER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterOptimizerBytecodeWriter::destroy(this as *mut BytecodeRegisterOptimizerBytecodeWriter);
    }

    #[inline]
    pub unsafe fn emit_ldar(this: *mut Self, input: Register) {
        BytecodeArrayBuilder::output_ldar_raw((*this).builder, input);
    }

    #[inline]
    pub unsafe fn emit_star(this: *mut Self, output: Register) {
        BytecodeArrayBuilder::output_star_raw((*this).builder, output);
    }

    #[inline]
    pub unsafe fn emit_mov(this: *mut Self, input: Register, output: Register) {
        BytecodeArrayBuilder::output_mov_raw((*this).builder, input, output);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransferWriterVtable {
    pub destroy: unsafe fn(*mut RegisterTransferWriter),
    pub delete: unsafe fn(*mut RegisterTransferWriter),
    pub emit_ldar: unsafe fn(*mut RegisterTransferWriter, u32),
    pub emit_star: unsafe fn(*mut RegisterTransferWriter, u32),
    pub emit_mov: unsafe fn(*mut RegisterTransferWriter, u32, u32),
}

pub static REGISTER_TRANSFER_WRITER_VTABLE: rt::Const<(rt::VTable<RegisterTransferWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegisterTransferWriterVtable {
            destroy: RegisterTransferWriter::destroy,
            delete: |p0| unsafe {
                RegisterTransferWriter::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<RegisterTransferWriter>());
            },
            emit_ldar: |p0, p1| unsafe { RegisterTransferWriter::emit_ldar(p0, rt::same_bytes(p1)) },
            emit_star: |p0, p1| unsafe { RegisterTransferWriter::emit_star(p0, rt::same_bytes(p1)) },
            emit_mov: |p0, p1, p2| unsafe {
                RegisterTransferWriter::emit_mov(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl BytecodeArrayBuilder {
    pub unsafe fn construct_with_zone(
        this: *mut Self,
        zone: *mut Zone,
        parameter_count: i32,
        locals_count: i32,
        feedback_vector_spec: *mut FeedbackVectorSpec,
        source_position_mode: RecordingMode,
    ) {
        (*this).zone = zone;
        (*this).feedback_vector_spec = feedback_vector_spec;
        (*this).bytecode_generated = false;
        ConstantArrayBuilder::construct(&raw mut (*this).constant_array_builder, zone);
        HandlerTableBuilder::construct(&raw mut (*this).handler_table_builder, zone);
        (*this).parameter_count = checked_cast(parameter_count);
        (*this).max_arguments = 0;
        (*this).local_register_count = locals_count;
        (*this).register_allocator = BytecodeRegisterAllocator::new(Self::fixed_register_count(this));
        BytecodeArrayWriter::construct(
            &raw mut (*this).bytecode_array_writer,
            zone,
            &raw mut (*this).constant_array_builder,
            source_position_mode,
        );
        (*this).register_optimizer = ptr::null_mut();
        (*this).latest_source_info = BytecodeSourceInfo::new();
        (*this).deferred_source_info = BytecodeSourceInfo::new();
        (*this).potentially_throwing_bytecode_count = 0;
        rt::dcheck!((*this).parameter_count as i32 >= kJSArgcReceiverSlots);
        rt::dcheck!((*this).parameter_count <= u16::MAX);
        rt::dcheck!((*this).local_register_count >= 0);
        if V8_FLAGS.ignition_reo.to_value() {
            (*this).register_optimizer = Zone::make_bytecode_register_optimizer(
                zone,
                zone,
                &raw mut (*this).register_allocator,
                Self::fixed_register_count(this),
                parameter_count,
                Zone::make(zone, RegisterTransferWriter::new(this)) as *mut BytecodeRegisterOptimizerBytecodeWriter,
            );
        }
    }

    pub unsafe fn parameter(this: *const Self, parameter_index: i32) -> Register {
        rt::dcheck!(parameter_index >= 0);
        // The parameter indices are shifted by 1 (receiver is the
        // first entry).
        Register::from_parameter_index(parameter_index.wrapping_add(1))
    }

    pub unsafe fn receiver(this: *const Self) -> Register { Register::from_parameter_index(0) }

    // DCHECK_LT(index, locals_count());
    pub unsafe fn local(this: *const Self, index: i32) -> Register { Register::new(index) }

    pub unsafe fn to_bytecode_array<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
    ) -> Handle<BytecodeArray>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + Construct<IsolateT>,
        FactoryBase<T>: NewTrustedByteArray
            + NewTrustedFixedArray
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
        *const BytecodeWrapper: DirectHandle<IsolateT, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        Tagged<BytecodeArray>: modules::Handle<IsolateT, BytecodeArray>,
    {
        // DCHECK(remainder_of_block_is_dead());
        // DCHECK(!bytecode_generated);
        (*this).bytecode_generated = true;
        let mut register_count = Self::total_register_count(this);
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::flush((*this).register_optimizer);
            register_count =
                BytecodeRegisterOptimizer::maxiumum_register_index((*this).register_optimizer).wrapping_add(1);
        }
        let handler_table = HandlerTableBuilder::to_handler_table::<_, T>(Self::handler_table_builder(this), isolate);
        BytecodeArrayWriter::to_bytecode_array::<IsolateT, T>(
            &raw mut (*this).bytecode_array_writer,
            isolate,
            register_count,
            Self::parameter_count(this),
            Self::max_arguments(this),
            handler_table,
        )
    }

    // DCHECK(remainder_of_block_is_dead());
    pub unsafe fn to_source_position_table<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
    ) -> handles::DirectHandle<TrustedByteArray>
    where
        BytecodeArrayWriter: ToSourcePositionTable<IsolateT>,
    {
        <BytecodeArrayWriter as ToSourcePositionTable<IsolateT>>::to_source_position_table(
            &raw mut (*this).bytecode_array_writer,
            isolate,
        )
    }

    pub unsafe fn prepare_to_output_bytecode<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>(this: *mut Self) {
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::prepare_for_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(
                (*this).register_optimizer,
            );
        }
    }
}

pub trait ToSourcePositionTable<IsolateT>: Sized {
    unsafe fn to_source_position_table(
        this: *mut BytecodeArrayWriter,
        isolate: *mut IsolateT,
    ) -> handles::DirectHandle<TrustedByteArray>;
}

impl BytecodeArrayBuilder {
    /// Returns the current source position for the given |bytecode|.
    #[inline(always)]
    pub unsafe fn current_source_position(ret: *mut BytecodeSourceInfo, this: *mut Self, bytecode: Bytecode) {
        *ret = BytecodeSourceInfo::new();
        if BytecodeSourceInfo::is_valid(&raw const (*this).latest_source_info) {
            // Statement positions need to be emitted immediately.  Expression
            // positions can be pushed back until a bytecode is found that can
            // throw (if expression position filtering is turned on). We only
            // invalidate the existing source position information if it is used.
            if BytecodeSourceInfo::is_statement(&raw const (*this).latest_source_info)
                || !V8_FLAGS.ignition_filter_expression_positions.to_value()
                || !Bytecodes::is_without_external_side_effects(bytecode)
                || Bytecodes::is_jump_if_to_boolean(bytecode)
            {
                *ret = (*this).latest_source_info;
                BytecodeSourceInfo::set_invalid(&raw mut (*this).latest_source_info);
            }
        }
    }

    /// Sets a deferred source info which should be emitted before any future
    /// source info (either attached to a following bytecode or as a nop).
    pub unsafe fn set_deferred_source_info(this: *mut Self, source_info: *mut BytecodeSourceInfo) {
        if !BytecodeSourceInfo::is_valid(source_info) {
            return;
        }
        (*this).deferred_source_info = *source_info;
    }

    /// Either attach deferred source info to node, or emit it as a nop bytecode
    /// if node already have valid source info.
    pub unsafe fn attach_or_emit_deferred_source_info(this: *mut Self, node: *mut BytecodeNode) {
        if !BytecodeSourceInfo::is_valid(&raw const (*this).deferred_source_info) {
            return;
        }
        if !BytecodeSourceInfo::is_valid(BytecodeNode::source_info(node)) {
            BytecodeNode::set_source_info(node, &mut { (*this).deferred_source_info });
        } else if BytecodeSourceInfo::is_statement(&raw const (*this).deferred_source_info)
            && BytecodeSourceInfo::is_expression(BytecodeNode::source_info(node))
        {
            let mut source_position = *BytecodeNode::source_info(node);
            BytecodeSourceInfo::make_statement_position(
                &raw mut source_position,
                BytecodeSourceInfo::source_position(&raw const source_position),
                true,
            );
            BytecodeNode::set_source_info(node, &mut { source_position });
        }
        BytecodeSourceInfo::set_invalid(&raw mut (*this).deferred_source_info);
    }

    /// All bytecodes but jumps and switches come through here. What C++ does in eight functions, in their order.
    #[inline(never)]
    pub unsafe fn write(this: *mut Self, node: *mut BytecodeNode) {
        let bytecode = (*node).bytecode;
        #[cfg(DEBUG)]
        compare_with_cpp(bytecode);
        let facts = FACTS[bytecode as usize];
        if (*this).deferred_source_info.position_type != BytecodeSourceInfoPositionType::None {
            Self::attach_or_emit_deferred_source_info(this, node);
        }
        (*this).potentially_throwing_bytecode_count =
            (*this).potentially_throwing_bytecode_count.wrapping_add((facts & ACTS != 0) as i32);

        let writer: *mut BytecodeArrayWriter = &raw mut (*this).bytecode_array_writer;
        if (*writer).exit_seen_in_block {
            return;
        }
        (*writer).exit_seen_in_block = facts & LEAVES != 0;
        let has_position = (*node).source_info.position_type != BytecodeSourceInfoPositionType::None;
        if (*writer).elide_noneffectful_bytecodes {
            let bytes = &raw mut (*writer).bytecodes;
            let mut one_has = has_position;
            // The last bytecode loaded the accumulator, and this one writes it without reading it: only this one stays.
            if FACTS[(*writer).last_bytecode as usize] & LOADS != 0
                && Bytecodes::get_implicit_register_use(bytecode) == implicit_register_use::WRITE_ACCUMULATOR
                && !((*writer).last_bytecode_had_source_info && has_position)
            {
                (*bytes).end = (*bytes).data.add((*writer).last_bytecode_offset);
                one_has |= (*writer).last_bytecode_had_source_info;
            }
            (*writer).last_bytecode = bytecode;
            (*writer).last_bytecode_had_source_info = one_has;
            (*writer).last_bytecode_offset = (rt::Pointer::address((*bytes).end) as usize)
                .wrapping_sub(rt::Pointer::address((*bytes).data) as usize);
        }
        // Most functions are compiled without positions, and again if an error needs them.
        if has_position && !SourcePositionTableBuilder::omit(&raw const (*writer).source_position_table_builder) {
            BytecodeArrayWriter::update_source_position_table(writer, node);
        }
        BytecodeArrayWriter::emit_bytecode(writer, node);
    }

    pub unsafe fn write_jump(this: *mut Self, node: *mut BytecodeNode, label: *mut BytecodeLabel) {
        Self::attach_or_emit_deferred_source_info(this, node);
        rt::dcheck!(Bytecodes::is_without_external_side_effects(BytecodeNode::bytecode(node)));
        BytecodeArrayWriter::write_jump(&raw mut (*this).bytecode_array_writer, node, label);
    }

    pub unsafe fn write_jump_loop(this: *mut Self, node: *mut BytecodeNode, loop_header: *mut BytecodeLoopHeader) {
        Self::attach_or_emit_deferred_source_info(this, node);
        // JumpLoop can throw due to interrupt checks (stack overflow, termination).
        (*this).potentially_throwing_bytecode_count = (*this).potentially_throwing_bytecode_count.wrapping_add(1);
        BytecodeArrayWriter::write_jump_loop(&raw mut (*this).bytecode_array_writer, node, loop_header);
    }

    pub unsafe fn write_switch(this: *mut Self, node: *mut BytecodeNode, jump_table: *mut BytecodeJumpTable) {
        Self::attach_or_emit_deferred_source_info(this, node);
        rt::dcheck!(Bytecodes::is_without_external_side_effects(BytecodeNode::bytecode(node)));
        BytecodeArrayWriter::write_switch(&raw mut (*this).bytecode_array_writer, node, jump_table);
    }

    /// Outputs raw register transfer bytecodes without going through the register
    /// optimizer.
    pub unsafe fn output_ldar_raw(this: *mut Self, reg: Register) {
        let operand = reg.to_operand() as u32;
        let mut node = BytecodeNode::ldar(&mut BytecodeSourceInfo::new(), operand);
        Self::write(this, &raw mut node);
    }

    pub unsafe fn output_star_raw(this: *mut Self, reg: Register) {
        let operand = reg.to_operand() as u32;
        let mut short_code = reg.try_to_short_star();
        let mut node: BytecodeNode = if short_code.to_bool() {
            BytecodeNode::new(*optional::deref_mut(&raw mut short_code), &mut BytecodeSourceInfo::new())
        } else {
            BytecodeNode::star(&mut BytecodeSourceInfo::new(), operand)
        };
        Self::write(this, &raw mut node);
    }

    pub unsafe fn output_mov_raw(this: *mut Self, src: Register, dest: Register) {
        let operand0 = src.to_operand() as u32;
        let operand1 = dest.to_operand() as u32;
        let mut node = BytecodeNode::mov(&mut BytecodeSourceInfo::new(), operand0, operand1);
        Self::write(this, &raw mut node);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperandHelper<const TYPE_INFO: u8> {
    pub _empty: u8,
}

impl<const TYPE_INFO: u8> UnsignedOperandHelper<TYPE_INFO> {
    #[inline(always)]
    // DCHECK(is_valid(value));
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, value: usize) -> u32 { value as u32 }

    #[inline(always)]
    // DCHECK_GE(value, 0);
    pub unsafe fn convert_i32(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 {
        Self::convert(builder, value as usize)
    }
}

impl<const TYPE_INFO: u8> Convert<usize> for UnsignedOperandHelper<TYPE_INFO> {
    #[inline(always)]
    unsafe fn convert(builder: *mut BytecodeArrayBuilder, value: usize) -> u32 {
        UnsignedOperandHelper::<TYPE_INFO>::convert(builder, value)
    }
}

impl<const TYPE_INFO: u8> Convert<i32> for UnsignedOperandHelper<TYPE_INFO> {
    #[inline(always)]
    unsafe fn convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 {
        UnsignedOperandHelper::<TYPE_INFO>::convert_i32(builder, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperImm {
    pub _empty: u8,
}

impl OperandHelperImm {
    #[inline(always)]
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 { value as u32 }
}

rt::forward!(OperandHelperImm as Convert<i32>: convert(builder: *mut BytecodeArrayBuilder, value: i32) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperReg {
    pub _empty: u8,
}

impl OperandHelperReg {
    #[inline(always)]
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 {
        BytecodeArrayBuilder::get_input_register_operand(builder, reg)
    }
}

rt::forward!(OperandHelperReg as Convert<Register>: convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegList {
    pub _empty: u8,
}

impl OperandHelperRegList {
    #[inline(always)]
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::get_input_register_list_operand(builder, reg_list)
    }
}

rt::forward!(OperandHelperRegList as Convert<RegisterList>: convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegPair {
    pub _empty: u8,
}

impl OperandHelperRegPair {
    #[inline(always)]
    // DCHECK_EQ(reg_list.register_count(), 2);
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::get_input_register_list_operand(builder, reg_list)
    }
}

rt::forward!(OperandHelperRegPair as Convert<RegisterList>: convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOut {
    pub _empty: u8,
}

impl OperandHelperRegOut {
    #[inline(always)]
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 {
        BytecodeArrayBuilder::get_output_register_operand(builder, reg)
    }
}

rt::forward!(OperandHelperRegOut as Convert<Register>: convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOutList {
    pub _empty: u8,
}

impl OperandHelperRegOutList {
    #[inline(always)]
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::get_output_register_list_operand(builder, reg_list)
    }
}

rt::forward!(OperandHelperRegOutList as Convert<RegisterList>: convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOutPair {
    pub _empty: u8,
}

impl OperandHelperRegOutPair {
    #[inline(always)]
    // DCHECK_EQ(2, reg_list.register_count());
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::get_output_register_list_operand(builder, reg_list)
    }
}

rt::forward!(OperandHelperRegOutPair as Convert<RegisterList>: convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOutTriple {
    pub _empty: u8,
}

impl OperandHelperRegOutTriple {
    #[inline(always)]
    // DCHECK_EQ(3, reg_list.register_count());
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 {
        BytecodeArrayBuilder::get_output_register_list_operand(builder, reg_list)
    }
}

rt::forward!(OperandHelperRegOutTriple as Convert<RegisterList>: convert(builder: *mut BytecodeArrayBuilder, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegInOut {
    pub _empty: u8,
}

impl OperandHelperRegInOut {
    #[inline(always)]
    pub unsafe fn convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 {
        BytecodeArrayBuilder::get_input_output_register_operand(builder, reg)
    }
}

rt::forward!(OperandHelperRegInOut as Convert<Register>: convert(builder: *mut BytecodeArrayBuilder, reg: Register) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder1<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES0: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder2<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilderAddStringConstantInternalize = BytecodeNodeBuilder<
    { Bytecode::Add_StringConstant_Internalize as u8 },
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag8 as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder4<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilderCallAnyReceiver = BytecodeNodeBuilder4<
    { Bytecode::CallAnyReceiver as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCallJSRuntime = BytecodeNodeBuilder<
    { Bytecode::CallJSRuntime as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::NativeContextIndex as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
>;

pub type BytecodeNodeBuilderCallProperty = BytecodeNodeBuilder4<
    { Bytecode::CallProperty as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCallProperty0 = BytecodeNodeBuilder<
    { Bytecode::CallProperty0 as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCallProperty1 = BytecodeNodeBuilder4<
    { Bytecode::CallProperty1 as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilderReg<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilderCallRuntime = BytecodeNodeBuilder<
    { Bytecode::CallRuntime as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::RuntimeId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
>;

pub type BytecodeNodeBuilderCallRuntimeForPair = BytecodeNodeBuilder4<
    { Bytecode::CallRuntimeForPair as u8 },
    { implicit_register_use::CLOBBER_ACCUMULATOR },
    { OperandType::RuntimeId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::RegOutPair as u8 },
>;

pub type BytecodeNodeBuilderCallUndefinedReceiver = BytecodeNodeBuilder4<
    { Bytecode::CallUndefinedReceiver as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCallUndefinedReceiver1 = BytecodeNodeBuilder<
    { Bytecode::CallUndefinedReceiver1 as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCallUndefinedReceiver2 = BytecodeNodeBuilder4<
    { Bytecode::CallUndefinedReceiver2 as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCallWithSpread = BytecodeNodeBuilder4<
    { Bytecode::CallWithSpread as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderCloneObject = BytecodeNodeBuilder<
    { Bytecode::CloneObject as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderConstruct = BytecodeNodeBuilder4<
    { Bytecode::Construct as u8 },
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderConstructWithSpread = BytecodeNodeBuilder4<
    { Bytecode::ConstructWithSpread as u8 },
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeNodeBuilder0<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8> {
    pub _empty: u8,
}

pub type BytecodeNodeBuilderCreateArrayLiteral = BytecodeNodeBuilder<
    { Bytecode::CreateArrayLiteral as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag8 as u8 },
>;

pub type BytecodeNodeBuilderCreateClosure = BytecodeNodeBuilder<
    { Bytecode::CreateClosure as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag8 as u8 },
>;

pub type BytecodeNodeBuilderCreateObjectLiteral = BytecodeNodeBuilder<
    { Bytecode::CreateObjectLiteral as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag8 as u8 },
>;

pub type BytecodeNodeBuilderCreateRegExpLiteral = BytecodeNodeBuilder<
    { Bytecode::CreateRegExpLiteral as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::Flag16 as u8 },
>;

pub type BytecodeNodeBuilderDefineKeyedOwnProperty = BytecodeNodeBuilder4<
    { Bytecode::DefineKeyedOwnProperty as u8 },
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderDefineKeyedOwnPropertyInLiteral = BytecodeNodeBuilder4<
    { Bytecode::DefineKeyedOwnPropertyInLiteral as u8 },
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Flag8 as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderDefineNamedOwnProperty = BytecodeNodeBuilder<
    { Bytecode::DefineNamedOwnProperty as u8 },
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderDefineNamedOwnPropertyInLiteral = BytecodeNodeBuilder<
    { Bytecode::DefineNamedOwnPropertyInLiteral as u8 },
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderFindNonDefaultConstructorOrConstruct = BytecodeNodeBuilder<
    { Bytecode::FindNonDefaultConstructorOrConstruct as u8 },
    { implicit_register_use::NONE },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::RegOutPair as u8 },
>;

pub type BytecodeNodeBuilderForInNext = BytecodeNodeBuilder4<
    { Bytecode::ForInNext as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::RegPair as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderForOfNext = BytecodeNodeBuilder<
    { Bytecode::ForOfNext as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderGetEnumeratedKeyedProperty = BytecodeNodeBuilder4<
    { Bytecode::GetEnumeratedKeyedProperty as u8 },
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderGetIterator = BytecodeNodeBuilder<
    { Bytecode::GetIterator as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderGetNamedProperty = BytecodeNodeBuilder<
    { Bytecode::GetNamedProperty as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderGetNamedPropertyFromSuper = BytecodeNodeBuilder<
    { Bytecode::GetNamedPropertyFromSuper as u8 },
    { implicit_register_use::READ_WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderInvokeIntrinsic = BytecodeNodeBuilder<
    { Bytecode::InvokeIntrinsic as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::IntrinsicId as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
>;

pub type BytecodeNodeBuilderJumpIfForInDone = BytecodeNodeBuilder<
    { Bytecode::JumpIfForInDone as u8 },
    { implicit_register_use::NONE },
    { OperandType::UImm as u8 },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
>;

pub type BytecodeNodeBuilderJumpLoop = BytecodeNodeBuilder<
    { Bytecode::JumpLoop as u8 },
    { implicit_register_use::CLOBBER_ACCUMULATOR },
    { OperandType::UImm as u8 },
    { OperandType::Imm as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderLdaContextSlot = BytecodeNodeBuilder<
    { Bytecode::LdaContextSlot as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaContextSlotNoCell = BytecodeNodeBuilder<
    { Bytecode::LdaContextSlotNoCell as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaImmutableContextSlot = BytecodeNodeBuilder<
    { Bytecode::LdaImmutableContextSlot as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaLookupContextSlot = BytecodeNodeBuilder<
    { Bytecode::LdaLookupContextSlot as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaLookupContextSlotInsideTypeof = BytecodeNodeBuilder<
    { Bytecode::LdaLookupContextSlotInsideTypeof as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaLookupContextSlotNoCell = BytecodeNodeBuilder<
    { Bytecode::LdaLookupContextSlotNoCell as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaLookupContextSlotNoCellInsideTypeof = BytecodeNodeBuilder<
    { Bytecode::LdaLookupContextSlotNoCellInsideTypeof as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaLookupGlobalSlot = BytecodeNodeBuilder<
    { Bytecode::LdaLookupGlobalSlot as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderLdaLookupGlobalSlotInsideTypeof = BytecodeNodeBuilder<
    { Bytecode::LdaLookupGlobalSlotInsideTypeof as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderResumeGenerator = BytecodeNodeBuilder<
    { Bytecode::ResumeGenerator as u8 },
    { implicit_register_use::WRITE_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegOutList as u8 },
    { OperandType::RegCount as u8 },
>;

pub type BytecodeNodeBuilderSetKeyedProperty = BytecodeNodeBuilder<
    { Bytecode::SetKeyedProperty as u8 },
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderSetNamedProperty = BytecodeNodeBuilder<
    { Bytecode::SetNamedProperty as u8 },
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderStaContextSlot = BytecodeNodeBuilder<
    { Bytecode::StaContextSlot as u8 },
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderStaContextSlotNoCell = BytecodeNodeBuilder<
    { Bytecode::StaContextSlotNoCell as u8 },
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::ContextSlot as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderStaInArrayLiteral = BytecodeNodeBuilder<
    { Bytecode::StaInArrayLiteral as u8 },
    { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::Reg as u8 },
    { OperandType::FeedbackSlot as u8 },
>;

pub type BytecodeNodeBuilderSuspendGenerator = BytecodeNodeBuilder4<
    { Bytecode::SuspendGenerator as u8 },
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::Reg as u8 },
    { OperandType::RegList as u8 },
    { OperandType::RegCount as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderSwitchOnGeneratorState = BytecodeNodeBuilder<
    { Bytecode::SwitchOnGeneratorState as u8 },
    { implicit_register_use::NONE },
    { OperandType::Reg as u8 },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::UImm as u8 },
>;

pub type BytecodeNodeBuilderSwitchOnSmiNoFeedback = BytecodeNodeBuilder<
    { Bytecode::SwitchOnSmiNoFeedback as u8 },
    { implicit_register_use::READ_ACCUMULATOR },
    { OperandType::ConstantPoolIndex as u8 },
    { OperandType::UImm as u8 },
    { OperandType::Imm as u8 },
>;

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES0: u8>
    BytecodeNodeBuilder1<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES0>
{
    #[inline(always)]
    pub unsafe fn make<Operands0: Copy, T: Copy>(
        builder: *mut BytecodeArrayBuilder,
        operands: Operands0,
    ) -> BytecodeNode
    where
        T: Convert<Operands0>,
    {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create_with_operand0::<BYTECODE, OPERAND_TYPES0>(
                &raw mut t,
                <T as Convert<Operands0>>::convert(builder, operands),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES0: u8, const OPERAND_TYPES1: u8>
    BytecodeNodeBuilder2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES0, OPERAND_TYPES1>
{
    #[inline(always)]
    pub unsafe fn make<Operands0: Copy, Operands1: Copy, T: Copy, U: Copy>(
        builder: *mut BytecodeArrayBuilder,
        operands: Operands0,
        operands_2: Operands1,
    ) -> BytecodeNode
    where
        T: Convert<Operands0>,
        U: Convert<Operands1>,
    {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create_with_operand0_and_operand1::<BYTECODE, OPERAND_TYPES0, OPERAND_TYPES1>(
                &raw mut t,
                <T as Convert<Operands0>>::convert(builder, operands),
                <U as Convert<Operands1>>::convert(builder, operands_2),
            )
        }
    }
}

impl BytecodeNodeBuilderAddStringConstantInternalize {
    #[inline(always)]
    pub unsafe fn make_register(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<
            { Bytecode::Add_StringConstant_Internalize as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
        >(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(
                &raw mut t,
                builder,
                Bytecode::Add_StringConstant_Internalize,
            );
            BytecodeNode::create_with_operand0_and_operand1_and_operand2::<
                { Bytecode::Add_StringConstant_Internalize as u8 },
                { OperandType::Reg as u8 },
                { OperandType::FeedbackSlot as u8 },
                { OperandType::Flag8 as u8 },
            >(
                &raw mut t,
                OperandHelperReg::convert(builder, operands),
                UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(
                    builder, operands_2,
                ),
                UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                    builder,
                    operands_3 as i32,
                ),
            )
        }
    }
}

impl<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
    const OPERAND_TYPES3: u8,
>
    BytecodeNodeBuilder4<
        BYTECODE,
        IMPLICIT_REGISTER_USE,
        { OperandType::Reg as u8 },
        OPERAND_TYPES1,
        OPERAND_TYPES2,
        OPERAND_TYPES3,
    >
{
    #[inline(always)]
    pub unsafe fn make<Operands1: Copy, Operands2: Copy, T: Copy, U: Copy>(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_2: Operands1,
        operands_3: Operands2,
        operands_4: i32,
    ) -> BytecodeNode
    where
        T: Convert<Operands1>,
        U: Convert<Operands2>,
    {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3::<
                BYTECODE,
                { OperandType::Reg as u8 },
                OPERAND_TYPES1,
                OPERAND_TYPES2,
                OPERAND_TYPES3,
            >(
                &raw mut t,
                OperandHelperReg::convert(builder, operands),
                <T as Convert<Operands1>>::convert(builder, operands_2),
                <U as Convert<Operands2>>::convert(builder, operands_3),
                UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(
                    builder, operands_4,
                ),
            )
        }
    }
}

impl<
    const BYTECODE: u8,
    const IMPLICIT_REGISTER_USE: u8,
    const OPERAND_TYPES0: u8,
    const OPERAND_TYPES1: u8,
    const OPERAND_TYPES2: u8,
> BytecodeNodeBuilder<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES0, OPERAND_TYPES1, OPERAND_TYPES2>
{
    #[inline(always)]
    pub unsafe fn make<Operands0: Copy, Operands1: Copy, Operands2: Copy, T: Copy, U: Copy, V: Copy>(
        builder: *mut BytecodeArrayBuilder,
        operands: Operands0,
        operands_2: Operands1,
        operands_3: Operands2,
    ) -> BytecodeNode
    where
        T: Convert<Operands0>,
        U: Convert<Operands1>,
        V: Convert<Operands2>,
    {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create_with_operand0_and_operand1_and_operand2::<
                BYTECODE,
                OPERAND_TYPES0,
                OPERAND_TYPES1,
                OPERAND_TYPES2,
            >(
                &raw mut t,
                <T as Convert<Operands0>>::convert(builder, operands),
                <U as Convert<Operands1>>::convert(builder, operands_2),
                <V as Convert<Operands2>>::convert(builder, operands_3),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES1: u8, const OPERAND_TYPES2: u8>
    BytecodeNodeBuilderReg<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>
{
    #[inline(always)]
    pub unsafe fn make<Operands1: Copy, T: Copy>(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_2: Operands1,
        operands_3: Operands1,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode
    where
        T: Convert<Operands1>,
    {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3_and_operand4::<
                BYTECODE,
                OPERAND_TYPES1,
                OPERAND_TYPES2,
            >(
                &raw mut t,
                OperandHelperReg::convert(builder, operands),
                <T as Convert<Operands1>>::convert(builder, operands_2),
                <T as Convert<Operands1>>::convert(builder, operands_3),
                OperandHelperReg::convert(builder, operands_4),
                UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(
                    builder, operands_5,
                ),
            )
        }
    }
}

impl BytecodeNodeBuilderCallRuntimeForPair {
    #[inline(always)]
    pub unsafe fn make_register_list(
        builder: *mut BytecodeArrayBuilder,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<
            { Bytecode::CallRuntimeForPair as u8 },
            { implicit_register_use::CLOBBER_ACCUMULATOR },
        >(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::CallRuntimeForPair);
            BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3::<
                { Bytecode::CallRuntimeForPair as u8 },
                { OperandType::RuntimeId as u8 },
                { OperandType::RegList as u8 },
                { OperandType::RegCount as u8 },
                { OperandType::RegOutPair as u8 },
            >(
                &raw mut t,
                UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedShort as u8 }>::convert_i32(
                    builder,
                    operands as i32,
                ),
                OperandHelperRegList::convert(builder, operands_2),
                UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(
                    builder, operands_3,
                ),
                OperandHelperRegOutPair::convert(builder, operands_4),
            )
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8> BytecodeNodeBuilder0<BYTECODE, IMPLICIT_REGISTER_USE> {
    #[inline(always)]
    pub unsafe fn make(builder: *mut BytecodeArrayBuilder) -> BytecodeNode {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create::<BYTECODE>(&raw mut t)
        }
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>
    BytecodeNodeBuilder4<
        BYTECODE,
        IMPLICIT_REGISTER_USE,
        { OperandType::Reg as u8 },
        { OperandType::Reg as u8 },
        { OperandType::Flag8 as u8 },
        { OperandType::FeedbackSlot as u8 },
    >
{
    #[inline(always)]
    pub unsafe fn make_register<T: Copy>(
        builder: *mut BytecodeArrayBuilder,
        operands: Register,
        operands_2: Register,
        operands_3: Flags<T, i32>,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::from_raw(BYTECODE));
            BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3::<
                BYTECODE,
                { OperandType::Reg as u8 },
                { OperandType::Reg as u8 },
                { OperandType::Flag8 as u8 },
                { OperandType::FeedbackSlot as u8 },
            >(
                &raw mut t,
                OperandHelperReg::convert(builder, operands),
                OperandHelperReg::convert(builder, operands_2),
                UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                    builder,
                    operands_3.to_mask_type(),
                ),
                UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(
                    builder, operands_4,
                ),
            )
        }
    }
}

impl
    BytecodeNodeBuilder2<
        { Bytecode::StaLookupSlot as u8 },
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::ConstantPoolIndex as u8 },
        { OperandType::Flag8 as u8 },
    >
{
    #[inline(always)]
    pub unsafe fn make_usize(builder: *mut BytecodeArrayBuilder, operands: usize, operands_2: u8) -> BytecodeNode {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<
            { Bytecode::StaLookupSlot as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
        >(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::StaLookupSlot);
            BytecodeNode::create_with_operand0_and_operand1::<
                { Bytecode::StaLookupSlot as u8 },
                { OperandType::ConstantPoolIndex as u8 },
                { OperandType::Flag8 as u8 },
            >(
                &raw mut t,
                UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert(builder, operands),
                UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                    builder,
                    operands_2 as i32,
                ),
            )
        }
    }
}

impl
    BytecodeNodeBuilder1<
        { Bytecode::TestTypeOf as u8 },
        { implicit_register_use::READ_WRITE_ACCUMULATOR },
        { OperandType::Flag8 as u8 },
    >
{
    #[inline(always)]
    pub unsafe fn make_u8(builder: *mut BytecodeArrayBuilder, operands: u8) -> BytecodeNode {
        BytecodeArrayBuilder::prepare_to_output_bytecode::<
            { Bytecode::TestTypeOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
        >(builder);
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        {
            let mut t = rt::room!(BytecodeSourceInfo);
            BytecodeArrayBuilder::current_source_position(&raw mut t, builder, Bytecode::TestTypeOf);
            BytecodeNode::create_with_operand0::<{ Bytecode::TestTypeOf as u8 }, { OperandType::Flag8 as u8 }>(
                &raw mut t,
                UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                    builder,
                    operands as i32,
                ),
            )
        }
    }
}

pub trait Convert<T>: Sized {
    unsafe fn convert(builder: *mut BytecodeArrayBuilder, value: T) -> u32;
}

impl BytecodeArrayBuilder {
    #[inline(always)]
    pub unsafe fn create_abort_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Abort as u8 },
            { implicit_register_use::NONE },
            { OperandType::AbortReason as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_add_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Add as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_add_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::AddSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_add_string_constant_internalize_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) -> BytecodeNode {
        BytecodeNodeBuilderAddStringConstantInternalize::make_register(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_array_destructure_node(
        this: *mut Self,
        operands: RegisterList,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ArrayDestructure as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::RegOutList as u8 },
            { OperandType::RegCount as u8 },
        >::make::<_, _, OperandHelperRegOutList, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_and_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseAnd as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_and_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseAndSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_not_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::BitwiseNot as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_or_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseOr as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_or_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseOrSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_xor_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseXor as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_xor_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseXorSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_any_receiver_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallAnyReceiver::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_js_runtime_node(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallJSRuntime::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_property0_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallProperty0::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_property1_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallProperty1::make::<_, _, OperandHelperReg, OperandHelperReg>(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_property2_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderReg::<
            { Bytecode::CallProperty2 as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands, operands_2, operands_3, operands_4, operands_5)
    }

    #[inline(always)]
    pub unsafe fn create_call_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallProperty::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_runtime_for_pair_node(
        this: *mut Self,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallRuntimeForPair::make_register_list(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_runtime_node(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallRuntime::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedShort as u8 }>,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver0_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CallUndefinedReceiver0 as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver1_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallUndefinedReceiver1::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver2_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallUndefinedReceiver2::make::<_, _, OperandHelperReg, OperandHelperReg>(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallUndefinedReceiver::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_with_spread_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallWithSpread::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_clone_object_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCloneObject::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_construct_forward_all_args_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ConstructForwardAllArgs as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_construct_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderConstruct::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_construct_with_spread_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderConstructWithSpread::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_create_array_from_iterable_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<
            { Bytecode::CreateArrayFromIterable as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
        >::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_create_array_literal_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCreateArrayLiteral::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_block_context_node(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::CreateBlockContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_create_catch_context_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateCatchContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_create_closure_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCreateClosure::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_empty_array_literal_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::CreateEmptyArrayLiteral as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_create_empty_object_literal_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateEmptyObjectLiteral as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_create_eval_context_node(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateEvalContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::UImm as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_create_function_context_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateFunctionContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::UImm as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_create_function_context_with_cells_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateFunctionContextWithCells as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::UImm as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_create_mapped_arguments_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateMappedArguments as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_create_object_literal_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCreateObjectLiteral::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_regexp_literal_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCreateRegExpLiteral::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedShort as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_rest_parameter_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateRestParameter as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_create_unmapped_arguments_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateUnmappedArguments as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_create_with_context_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateWithContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_debugger_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::Debugger as u8 }, { implicit_register_use::CLOBBER_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_dec_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Dec as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_define_keyed_own_property_in_literal_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyInLiteralFlags,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderDefineKeyedOwnPropertyInLiteral::make_register(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_define_keyed_own_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyFlags,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderDefineKeyedOwnProperty::make_register(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_define_named_own_property_in_literal_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderDefineNamedOwnPropertyInLiteral::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_define_named_own_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderDefineNamedOwnProperty::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_delete_property_sloppy_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::DeletePropertySloppy as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_delete_property_strict_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::DeletePropertyStrict as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_div_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Div as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_div_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::DivSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_exp_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Exp as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_exp_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ExpSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_find_non_default_constructor_or_construct_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
    ) -> BytecodeNode {
        BytecodeNodeBuilderFindNonDefaultConstructorOrConstruct::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperReg,
            OperandHelperRegOutPair,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_for_in_enumerate_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ForInEnumerate as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_for_in_next_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderForInNext::make::<_, _, OperandHelperReg, OperandHelperRegPair>(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_for_in_prepare_node(this: *mut Self, operands: RegisterList, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ForInPrepare as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::RegOutTriple as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperRegOutTriple, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_for_in_step_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ForInStep as u8 },
            { implicit_register_use::NONE },
            { OperandType::RegInOut as u8 },
        >::make::<_, OperandHelperRegInOut>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_for_of_next_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderForOfNext::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_enumerated_keyed_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderGetEnumeratedKeyedProperty::make::<_, _, OperandHelperReg, OperandHelperReg>(
            this, operands, operands_2, operands_3, operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_get_iterator_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderGetIterator::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_keyed_property_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::GetKeyedProperty as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_get_named_property_from_super_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderGetNamedPropertyFromSuper::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_named_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderGetNamedProperty::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_private_field_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderReg::<
            { Bytecode::GetPrivateField as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn create_get_super_constructor_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::GetSuperConstructor as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::RegOut as u8 },
        >::make::<_, OperandHelperRegOut>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_get_template_object_node(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::GetTemplateObject as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_inc_block_counter_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::IncBlockCounter as u8 },
            { implicit_register_use::NONE },
            { OperandType::CoverageSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_inc_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Inc as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_invoke_intrinsic_node(
        this: *mut Self,
        operands: i32,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderInvokeIntrinsic::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_false_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfFalse as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_for_in_done_node(
        this: *mut Self,
        operands: i32,
        operands_2: Register,
        operands_3: Register,
    ) -> BytecodeNode {
        BytecodeNodeBuilderJumpIfForInDone::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            OperandHelperReg,
            OperandHelperReg,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_js_receiver_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfJSReceiver as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_not_null_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfNotNull as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_not_undefined_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfNotUndefined as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_null_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfNull as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_to_boolean_false_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfToBooleanFalse as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_to_boolean_true_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfToBooleanTrue as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_true_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfTrue as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_undefined_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfUndefined as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_undefined_or_null_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfUndefinedOrNull as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_loop_node(
        this: *mut Self,
        operands: i32,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderJumpLoop::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            OperandHelperImm,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_jump_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<{ Bytecode::Jump as u8 }, { implicit_register_use::NONE }, { OperandType::UImm as u8 }>::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_constant_node(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaConstant as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_context_slot_no_cell_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaContextSlotNoCell::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_context_slot_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaContextSlot::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_current_context_slot_no_cell_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaCurrentContextSlotNoCell as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_current_context_slot_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaCurrentContextSlot as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_false_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaFalse as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_lda_global_inside_typeof_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::LdaGlobalInsideTypeof as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_lda_global_node(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::LdaGlobal as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_lda_immutable_context_slot_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaImmutableContextSlot::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_immutable_current_context_slot_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaImmutableCurrentContextSlot as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_inside_typeof_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaLookupContextSlotInsideTypeof::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_no_cell_inside_typeof_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaLookupContextSlotNoCellInsideTypeof::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_no_cell_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaLookupContextSlotNoCell::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaLookupContextSlot::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_global_slot_inside_typeof_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaLookupGlobalSlotInsideTypeof::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_global_slot_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderLdaLookupGlobalSlot::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_slot_inside_typeof_node(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaLookupSlotInsideTypeof as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_slot_node(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaLookupSlot as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_module_variable_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::LdaModuleVariable as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::UImm as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_null_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaNull as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_lda_smi_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaSmi as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
        >::make::<_, OperandHelperImm>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_tdz_hole_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaTdzHole as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_lda_the_hole_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaTheHole as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_lda_true_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaTrue as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_lda_undefined_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaUndefined as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            this,
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_zero_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaZero as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_ldar_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Ldar as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_logical_not_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LogicalNot as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            this,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mod_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Mod as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mod_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ModSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mov_node(this: *mut Self, operands: Register, operands_2: Register) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Mov as u8 },
            { implicit_register_use::NONE },
            { OperandType::Reg as u8 },
            { OperandType::RegOut as u8 },
        >::make::<_, _, OperandHelperReg, OperandHelperRegOut>(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_mul_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Mul as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mul_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::MulSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_negate_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Negate as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_pop_context_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::PopContext as u8 },
            { implicit_register_use::NONE },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_push_context_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::PushContext as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::RegOut as u8 },
        >::make::<_, OperandHelperRegOut>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_re_throw_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ReThrow as u8 }, { implicit_register_use::READ_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_resume_generator_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderResumeGenerator::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperRegOutList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_return_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::Return as u8 }, { implicit_register_use::READ_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_set_keyed_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderSetKeyedProperty::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_set_named_property_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderSetNamedProperty::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_set_pending_message_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::SetPendingMessage as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_set_private_field_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderReg::<
            { Bytecode::SetPrivateField as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2, operands_3, operands_4, operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn create_set_prototype_properties_node(
        this: *mut Self,
        operands: usize,
        operands_2: usize,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::SetPrototypeProperties as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_shift_left_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftLeft as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_left_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftLeftSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_logical_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRightLogical as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_logical_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRightLogicalSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRight as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRightSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_sta_context_slot_no_cell_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderStaContextSlotNoCell::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_sta_context_slot_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderStaContextSlot::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_sta_current_context_slot_no_cell_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::StaCurrentContextSlotNoCell as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_sta_current_context_slot_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::StaCurrentContextSlot as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_sta_global_node(this: *mut Self, operands: usize, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::StaGlobal as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_sta_in_array_literal_node(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderStaInArrayLiteral::make::<
            _,
            _,
            _,
            OperandHelperReg,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_sta_lookup_slot_node(this: *mut Self, operands: usize, operands_2: u8) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::StaLookupSlot as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::Flag8 as u8 },
        >::make_usize(this, operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_sta_module_variable_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::StaModuleVariable as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::UImm as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_sub_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Sub as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_sub_smi_node(this: *mut Self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::SubSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_suspend_generator_node(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderSuspendGenerator::make::<
            _,
            _,
            OperandHelperRegList,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_switch_on_generator_state_node(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderSwitchOnGeneratorState::make::<
            _,
            _,
            _,
            OperandHelperReg,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_switch_on_smi_no_feedback_node(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderSwitchOnSmiNoFeedback::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            OperandHelperImm,
        >(this, operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_test_equal_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_equal_strict_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestEqualStrict as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_greater_than_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestGreaterThan as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_greater_than_or_equal_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestGreaterThanOrEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_in_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestIn as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_instance_of_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestInstanceOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_less_than_node(this: *mut Self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestLessThan as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_less_than_or_equal_node(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestLessThanOrEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            this, operands, operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_null_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::TestNull as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            this,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_reference_equal_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::TestReferenceEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_test_type_of_node(this: *mut Self, operands: u8) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::TestTypeOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Flag8 as u8 },
        >::make_u8(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_test_undefined_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::TestUndefined as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_test_undetectable_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::TestUndetectable as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_throw_if_not_super_constructor_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ThrowIfNotSuperConstructor as u8 },
            { implicit_register_use::NONE },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_throw_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::Throw as u8 }, { implicit_register_use::READ_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_throw_reference_error_if_tdz_hole_node(this: *mut Self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ThrowReferenceErrorIfTdzHole as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_throw_super_already_called_if_not_tdz_hole_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<
            { Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_throw_super_not_called_if_tdz_hole_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<
            { Bytecode::ThrowSuperNotCalledIfTdzHole as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_to_boolean_logical_not_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToBooleanLogicalNot as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(this)
    }

    #[inline(always)]
    pub unsafe fn create_to_boolean_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToBoolean as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            this,
        )
    }

    #[inline(always)]
    pub unsafe fn create_to_name_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToName as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            this,
        )
    }

    #[inline(always)]
    pub unsafe fn create_to_number_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ToNumber as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_to_numeric_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ToNumeric as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_to_object_node(this: *mut Self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ToObject as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::RegOut as u8 },
        >::make::<_, OperandHelperRegOut>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn create_to_string_node(this: *mut Self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToString as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            this,
        )
    }

    #[inline(always)]
    pub unsafe fn create_type_of_node(this: *mut Self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::TypeOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(this, operands)
    }

    #[inline(always)]
    pub unsafe fn output_abort(this: *mut Self, operands: i32) {
        let mut node = Self::create_abort_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_add(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_add_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_add_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_add_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_add_string_constant_internalize(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) {
        let mut node = Self::create_add_string_constant_internalize_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_array_destructure(this: *mut Self, operands: RegisterList, operands_2: i32) {
        let mut node = Self::create_array_destructure_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_and(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_bitwise_and_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_and_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_bitwise_and_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_not(this: *mut Self, operands: i32) {
        let mut node = Self::create_bitwise_not_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_or(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_bitwise_or_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_or_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_bitwise_or_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_xor(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_bitwise_xor_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_xor_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_bitwise_xor_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_any_receiver(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_call_any_receiver_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_js_runtime(this: *mut Self, operands: i32, operands_2: RegisterList, operands_3: i32) {
        let mut node = Self::create_call_js_runtime_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_property0(this: *mut Self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = Self::create_call_property0_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_property1(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = Self::create_call_property1_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_property2(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node = Self::create_call_property2_node(this, operands, operands_2, operands_3, operands_4, operands_5);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_property(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_call_property_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_runtime(this: *mut Self, operands: i32, operands_2: RegisterList, operands_3: i32) {
        let mut node = Self::create_call_runtime_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_runtime_for_pair(
        this: *mut Self,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) {
        let mut node = Self::create_call_runtime_for_pair_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver0(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_call_undefined_receiver0_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver1(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::create_call_undefined_receiver1_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver2(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = Self::create_call_undefined_receiver2_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_call_undefined_receiver_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_call_with_spread(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_call_with_spread_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_clone_object(this: *mut Self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_clone_object_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_construct(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_construct_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_construct_forward_all_args(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_construct_forward_all_args_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_construct_with_spread(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_construct_with_spread_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_array_from_iterable(this: *mut Self) {
        let mut node = Self::create_create_array_from_iterable_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_array_literal(this: *mut Self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_create_array_literal_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_block_context(this: *mut Self, operands: usize) {
        let mut node = Self::create_create_block_context_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_catch_context(this: *mut Self, operands: Register, operands_2: usize) {
        let mut node = Self::create_create_catch_context_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_closure(this: *mut Self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_create_closure_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_empty_array_literal(this: *mut Self, operands: i32) {
        let mut node = Self::create_create_empty_array_literal_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_empty_object_literal(this: *mut Self) {
        let mut node = Self::create_create_empty_object_literal_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_eval_context(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_create_eval_context_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_function_context(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_create_function_context_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_function_context_with_cells(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_create_function_context_with_cells_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_mapped_arguments(this: *mut Self) {
        let mut node = Self::create_create_mapped_arguments_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_object_literal(this: *mut Self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_create_object_literal_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_regexp_literal(this: *mut Self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_create_regexp_literal_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_rest_parameter(this: *mut Self) {
        let mut node = Self::create_create_rest_parameter_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_unmapped_arguments(this: *mut Self) {
        let mut node = Self::create_create_unmapped_arguments_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_create_with_context(this: *mut Self, operands: Register, operands_2: usize) {
        let mut node = Self::create_create_with_context_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_debugger(this: *mut Self) {
        let mut node = Self::create_debugger_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_dec(this: *mut Self, operands: i32) {
        let mut node = Self::create_dec_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_define_keyed_own_property(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyFlags,
        operands_4: i32,
    ) {
        let mut node = Self::create_define_keyed_own_property_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_define_keyed_own_property_in_literal(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyInLiteralFlags,
        operands_4: i32,
    ) {
        let mut node =
            Self::create_define_keyed_own_property_in_literal_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_define_named_own_property(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node = Self::create_define_named_own_property_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_define_named_own_property_in_literal(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node = Self::create_define_named_own_property_in_literal_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_delete_property_sloppy(this: *mut Self, operands: Register) {
        let mut node = Self::create_delete_property_sloppy_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_delete_property_strict(this: *mut Self, operands: Register) {
        let mut node = Self::create_delete_property_strict_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_div(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_div_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_div_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_div_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_exp(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_exp_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_exp_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_exp_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_find_non_default_constructor_or_construct(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
    ) {
        let mut node =
            Self::create_find_non_default_constructor_or_construct_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_for_in_enumerate(this: *mut Self, operands: Register) {
        let mut node = Self::create_for_in_enumerate_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_for_in_next(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) {
        let mut node = Self::create_for_in_next_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_for_in_prepare(this: *mut Self, operands: RegisterList, operands_2: i32) {
        let mut node = Self::create_for_in_prepare_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_for_in_step(this: *mut Self, operands: Register) {
        let mut node = Self::create_for_in_step_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_for_of_next(this: *mut Self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = Self::create_for_of_next_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_enumerated_keyed_property(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node =
            Self::create_get_enumerated_keyed_property_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_iterator(this: *mut Self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_get_iterator_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_keyed_property(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_get_keyed_property_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_named_property(this: *mut Self, operands: Register, operands_2: usize, operands_3: i32) {
        let mut node = Self::create_get_named_property_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_named_property_from_super(
        this: *mut Self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node = Self::create_get_named_property_from_super_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_private_field(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node =
            Self::create_get_private_field_node(this, operands, operands_2, operands_3, operands_4, operands_5);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_super_constructor(this: *mut Self, operands: Register) {
        let mut node = Self::create_get_super_constructor_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_get_template_object(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_get_template_object_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_inc(this: *mut Self, operands: i32) {
        let mut node = Self::create_inc_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_inc_block_counter(this: *mut Self, operands: i32) {
        let mut node = Self::create_inc_block_counter_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_invoke_intrinsic(this: *mut Self, operands: i32, operands_2: RegisterList, operands_3: i32) {
        let mut node = Self::create_invoke_intrinsic_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_jump(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_false(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_false_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_for_in_done(
        this: *mut Self,
        label: *mut BytecodeLabel,
        operands: i32,
        operands_2: Register,
        operands_3: Register,
    ) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_for_in_done_node(this, operands, operands_2, operands_3);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_js_receiver(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_js_receiver_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_not_null(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_not_null_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_not_undefined(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_not_undefined_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_null(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_null_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_to_boolean_false(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_to_boolean_false_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_to_boolean_true(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_to_boolean_true_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_true(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_true_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_undefined(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_undefined_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_undefined_or_null(this: *mut Self, label: *mut BytecodeLabel, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = Self::create_jump_if_undefined_or_null_node(this, operands);
        Self::write_jump(this, &raw mut node, label);
    }

    #[inline(always)]
    pub unsafe fn output_lda_constant(this: *mut Self, operands: usize) {
        let mut node = Self::create_lda_constant_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_context_slot(this: *mut Self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_lda_context_slot_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_context_slot_no_cell(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::create_lda_context_slot_no_cell_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_current_context_slot(this: *mut Self, operands: i32) {
        let mut node = Self::create_lda_current_context_slot_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_current_context_slot_no_cell(this: *mut Self, operands: i32) {
        let mut node = Self::create_lda_current_context_slot_no_cell_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_false(this: *mut Self) {
        let mut node = Self::create_lda_false_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_global(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_lda_global_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_global_inside_typeof(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_lda_global_inside_typeof_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_immutable_context_slot(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::create_lda_immutable_context_slot_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_immutable_current_context_slot(this: *mut Self, operands: i32) {
        let mut node = Self::create_lda_immutable_current_context_slot_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot(this: *mut Self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_lda_lookup_context_slot_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot_inside_typeof(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::create_lda_lookup_context_slot_inside_typeof_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot_no_cell(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::create_lda_lookup_context_slot_no_cell_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot_no_cell_inside_typeof(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node =
            Self::create_lda_lookup_context_slot_no_cell_inside_typeof_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_global_slot(this: *mut Self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_lda_lookup_global_slot_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_global_slot_inside_typeof(
        this: *mut Self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::create_lda_lookup_global_slot_inside_typeof_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_slot(this: *mut Self, operands: usize) {
        let mut node = Self::create_lda_lookup_slot_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_slot_inside_typeof(this: *mut Self, operands: usize) {
        let mut node = Self::create_lda_lookup_slot_inside_typeof_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_module_variable(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_lda_module_variable_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_null(this: *mut Self) {
        let mut node = Self::create_lda_null_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_smi(this: *mut Self, operands: i32) {
        let mut node = Self::create_lda_smi_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_tdz_hole(this: *mut Self) {
        let mut node = Self::create_lda_tdz_hole_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_the_hole(this: *mut Self) {
        let mut node = Self::create_lda_the_hole_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_true(this: *mut Self) {
        let mut node = Self::create_lda_true_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_undefined(this: *mut Self) {
        let mut node = Self::create_lda_undefined_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_lda_zero(this: *mut Self) {
        let mut node = Self::create_lda_zero_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_ldar(this: *mut Self, operands: Register) {
        let mut node = Self::create_ldar_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_logical_not(this: *mut Self) {
        let mut node = Self::create_logical_not_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_mod(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_mod_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_mod_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_mod_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_mov(this: *mut Self, operands: Register, operands_2: Register) {
        let mut node = Self::create_mov_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_mul(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_mul_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_mul_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_mul_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_negate(this: *mut Self, operands: i32) {
        let mut node = Self::create_negate_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_pop_context(this: *mut Self, operands: Register) {
        let mut node = Self::create_pop_context_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_push_context(this: *mut Self, operands: Register) {
        let mut node = Self::create_push_context_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_re_throw(this: *mut Self) {
        let mut node = Self::create_re_throw_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_resume_generator(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
    ) {
        let mut node = Self::create_resume_generator_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_return(this: *mut Self) {
        let mut node = Self::create_return_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_set_keyed_property(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::create_set_keyed_property_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_set_named_property(this: *mut Self, operands: Register, operands_2: usize, operands_3: i32) {
        let mut node = Self::create_set_named_property_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_set_pending_message(this: *mut Self) {
        let mut node = Self::create_set_pending_message_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_set_private_field(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node =
            Self::create_set_private_field_node(this, operands, operands_2, operands_3, operands_4, operands_5);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_set_prototype_properties(this: *mut Self, operands: usize, operands_2: usize) {
        let mut node = Self::create_set_prototype_properties_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_shift_left(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_shift_left_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_shift_left_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_shift_left_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_shift_right(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_shift_right_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_shift_right_logical(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_shift_right_logical_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_shift_right_logical_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_shift_right_logical_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_shift_right_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_shift_right_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_context_slot(this: *mut Self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = Self::create_sta_context_slot_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_context_slot_no_cell(
        this: *mut Self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = Self::create_sta_context_slot_no_cell_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_current_context_slot(this: *mut Self, operands: i32) {
        let mut node = Self::create_sta_current_context_slot_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_current_context_slot_no_cell(this: *mut Self, operands: i32) {
        let mut node = Self::create_sta_current_context_slot_no_cell_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_global(this: *mut Self, operands: usize, operands_2: i32) {
        let mut node = Self::create_sta_global_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_in_array_literal(
        this: *mut Self,
        operands: Register,
        operands_2: Register,
        operands_3: i32,
    ) {
        let mut node = Self::create_sta_in_array_literal_node(this, operands, operands_2, operands_3);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_lookup_slot(this: *mut Self, operands: usize, operands_2: u8) {
        let mut node = Self::create_sta_lookup_slot_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sta_module_variable(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_sta_module_variable_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sub(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_sub_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_sub_smi(this: *mut Self, operands: i32, operands_2: i32) {
        let mut node = Self::create_sub_smi_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_suspend_generator(
        this: *mut Self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = Self::create_suspend_generator_node(this, operands, operands_2, operands_3, operands_4);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_equal(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_equal_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_equal_strict(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_equal_strict_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_greater_than(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_greater_than_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_greater_than_or_equal(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_greater_than_or_equal_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_in(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_in_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_instance_of(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_instance_of_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_less_than(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_less_than_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_less_than_or_equal(this: *mut Self, operands: Register, operands_2: i32) {
        let mut node = Self::create_test_less_than_or_equal_node(this, operands, operands_2);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_null(this: *mut Self) {
        let mut node = Self::create_test_null_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_reference_equal(this: *mut Self, operands: Register) {
        let mut node = Self::create_test_reference_equal_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_type_of(this: *mut Self, operands: u8) {
        let mut node = Self::create_test_type_of_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_undefined(this: *mut Self) {
        let mut node = Self::create_test_undefined_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_test_undetectable(this: *mut Self) {
        let mut node = Self::create_test_undetectable_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_throw(this: *mut Self) {
        let mut node = Self::create_throw_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_throw_if_not_super_constructor(this: *mut Self, operands: Register) {
        let mut node = Self::create_throw_if_not_super_constructor_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_throw_reference_error_if_tdz_hole(this: *mut Self, operands: usize) {
        let mut node = Self::create_throw_reference_error_if_tdz_hole_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_throw_super_already_called_if_not_tdz_hole(this: *mut Self) {
        let mut node = Self::create_throw_super_already_called_if_not_tdz_hole_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_throw_super_not_called_if_tdz_hole(this: *mut Self) {
        let mut node = Self::create_throw_super_not_called_if_tdz_hole_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_boolean(this: *mut Self) {
        let mut node = Self::create_to_boolean_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_boolean_logical_not(this: *mut Self) {
        let mut node = Self::create_to_boolean_logical_not_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_name(this: *mut Self) {
        let mut node = Self::create_to_name_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_number(this: *mut Self, operands: i32) {
        let mut node = Self::create_to_number_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_numeric(this: *mut Self, operands: i32) {
        let mut node = Self::create_to_numeric_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_object(this: *mut Self, operands: Register) {
        let mut node = Self::create_to_object_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_to_string(this: *mut Self) {
        let mut node = Self::create_to_string_node(this);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_type_of(this: *mut Self, operands: i32) {
        let mut node = Self::create_type_of_node(this, operands);
        Self::write(this, &raw mut node);
    }

    #[inline(always)]
    pub unsafe fn output_jump_loop(
        this: *mut Self,
        loop_header: *mut BytecodeLoopHeader,
        loop_depth: i32,
        feedback_slot: i32,
    ) {
        let mut node = Self::create_jump_loop_node(this, 0, loop_depth, feedback_slot);
        Self::write_jump_loop(this, &raw mut node, loop_header);
    }

    #[inline(always)]
    pub unsafe fn output_switch_on_smi_no_feedback(this: *mut Self, jump_table: *mut BytecodeJumpTable) {
        let mut node = Self::create_switch_on_smi_no_feedback_node(
            this,
            BytecodeJumpTable::constant_pool_index(jump_table),
            BytecodeJumpTable::size(jump_table),
            BytecodeJumpTable::case_value_base(jump_table),
        );
        Self::write_switch(this, &raw mut node, jump_table);
    }

    /// Operators (register holds the lhs value, accumulator holds the rhs value).
    /// Type feedback will be recorded in the |feedback_slot|
    pub unsafe fn binary_operation(this: *mut Self, op: TokenValue, reg: Register, feedback_slot: i32) -> *mut Self {
        // feedback is embedded into bytecode array for binary operations
        rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
        match op {
            TokenValue::Add => {
                Self::output_add(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sub => {
                Self::output_sub(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mul => {
                Self::output_mul(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Div => {
                Self::output_div(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mod => {
                Self::output_mod(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Exp => {
                Self::output_exp(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitOr => {
                Self::output_bitwise_or(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitXor => {
                Self::output_bitwise_xor(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitAnd => {
                Self::output_bitwise_and(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shl => {
                Self::output_shift_left(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sar => {
                Self::output_shift_right(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shr => {
                Self::output_shift_right_logical(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            _ => {
                unreachable!();
            }
        }
        this
    }

    pub unsafe fn add_string_constant_internalize(
        this: *mut Self,
        op: TokenValue,
        reg: Register,
        feedback_slot: i32,
        as_variant: AddStringConstantAndInternalizeVariant,
    ) -> *mut Self {
        rt::dcheck!(matches!(op, TokenValue::Add));
        Self::output_add_string_constant_internalize(this, reg, feedback_slot, as_variant as u8);
        this
    }

    /// Same as above, but lhs in the accumulator and rhs in |literal|.
    pub unsafe fn binary_operation_smi_literal(
        this: *mut Self,
        op: TokenValue,
        literal: TaggedSmi,
        feedback_slot: i32,
    ) -> *mut Self {
        rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
        match op {
            TokenValue::Add => {
                Self::output_add_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sub => {
                Self::output_sub_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mul => {
                Self::output_mul_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Div => {
                Self::output_div_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mod => {
                Self::output_mod_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Exp => {
                Self::output_exp_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitOr => {
                Self::output_bitwise_or_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitXor => {
                Self::output_bitwise_xor_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitAnd => {
                Self::output_bitwise_and_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shl => {
                Self::output_shift_left_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sar => {
                Self::output_shift_right_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shr => {
                Self::output_shift_right_logical_smi(this, literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            _ => {
                unreachable!();
            }
        }
        this
    }

    /// Unary and Count Operators (value stored in accumulator).
    /// Type feedback will be recorded in the |feedback_slot|
    pub unsafe fn unary_operation(this: *mut Self, op: TokenValue, feedback_slot: i32) -> *mut Self {
        match op {
            TokenValue::Inc => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_inc(this, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Dec => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_dec(this, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Add => {
                Self::output_to_number(this, feedback_slot);
            }
            TokenValue::Sub => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_negate(this, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitNot => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_bitwise_not(this, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            _ => {
                unreachable!();
            }
        }
        this
    }

    /// Unary Operators.
    pub unsafe fn logical_not(this: *mut Self, mode: ToBooleanMode) -> *mut Self {
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            Self::output_logical_not(this);
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            Self::output_to_boolean_logical_not(this);
        }
        this
    }

    pub unsafe fn type_of(this: *mut Self, feedback_slot: i32) -> *mut Self {
        Self::output_type_of(this, feedback_slot);
        this
    }

    /// Expects a heap object in the accumulator. Returns its super constructor in
    /// the register |out| if it passes the IsConstructor test. Otherwise, it
    /// throws a type_error exception.
    pub unsafe fn get_super_constructor(this: *mut Self, out: Register) -> *mut Self {
        Self::output_get_super_constructor(this, out);
        this
    }

    pub unsafe fn find_non_default_constructor_or_construct(
        this: *mut Self,
        this_function: Register,
        new_target: Register,
        output: RegisterList,
    ) -> *mut Self {
        Self::output_find_non_default_constructor_or_construct(this, this_function, new_target, output);
        this
    }

    /// Tests.
    pub unsafe fn compare_operation(this: *mut Self, op: TokenValue, reg: Register, feedback_slot: i32) -> *mut Self {
        match op {
            TokenValue::Eq => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_test_equal(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::EqStrict => {
                // feedback is embedded into bytecode array for strict equal
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_test_equal_strict(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::LessThan => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_test_less_than(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::GreaterThan => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_test_greater_than(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::LessThanEq => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_test_less_than_or_equal(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::GreaterThanEq => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                Self::output_test_greater_than_or_equal(this, reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::InstanceOf => {
                Self::output_test_instance_of(this, reg, feedback_slot);
            }
            TokenValue::In => {
                Self::output_test_in(this, reg, feedback_slot);
            }
            _ => {
                unreachable!();
            }
        }
        this
    }

    pub unsafe fn compare_reference(this: *mut Self, reg: Register) -> *mut Self {
        Self::output_test_reference_equal(this, reg);
        this
    }

    pub unsafe fn compare_undetectable(this: *mut Self) -> *mut Self {
        Self::output_test_undetectable(this);
        this
    }

    pub unsafe fn compare_undefined(this: *mut Self) -> *mut Self {
        Self::output_test_undefined(this);
        this
    }

    pub unsafe fn compare_null(this: *mut Self) -> *mut Self {
        Self::output_test_null(this);
        this
    }

    pub unsafe fn compare_nil(this: *mut Self, op: TokenValue, nil: NilValue) -> *mut Self {
        if matches!(op, TokenValue::Eq) {
            Self::compare_undetectable(this)
        } else if matches!(nil, NilValue::UndefinedValue) {
            Self::compare_undefined(this)
        } else {
            Self::compare_null(this)
        }
    }

    pub unsafe fn compare_type_of(this: *mut Self, literal_flag: LiteralFlag) -> *mut Self {
        rt::dcheck!(!matches!(literal_flag, LiteralFlag::Other));
        Self::output_test_type_of(this, TestTypeOfFlags::encode(literal_flag));
        this
    }

    /// Constant loads to accumulator.
    pub unsafe fn load_constant_pool_entry(this: *mut Self, entry: usize) -> *mut Self {
        Self::output_lda_constant(this, entry);
        this
    }

    pub unsafe fn load_literal(this: *mut Self, smi: TaggedSmi) -> *mut Self {
        let raw_smi = smi.value();
        if raw_smi == 0 {
            Self::output_lda_zero(this);
        } else {
            Self::output_lda_smi(this, raw_smi);
        }
        this
    }

    pub unsafe fn load_literal_f64(this: *mut Self, value: f64) -> *mut Self {
        // If we can encode the value as a Smi, we should.
        let mut smi: i32 = 0;
        if double_to_smi_integer(value, &raw mut smi) {
            Self::load_literal(this, Smi::from_int(smi));
        } else {
            let entry = Self::get_constant_pool_entry_f64(this, value);
            Self::output_lda_constant(this, entry);
        }
        this
    }

    pub unsafe fn load_literal_ast_raw_string(this: *mut Self, raw_string: *const AstRawString) -> *mut Self {
        let entry = Self::get_constant_pool_entry(this, raw_string);
        Self::output_lda_constant(this, entry);
        this
    }

    pub unsafe fn load_literal_ast_cons_string(this: *mut Self, cons_string: *const AstConsString) -> *mut Self {
        let entry = Self::get_constant_pool_entry_ast_cons_string(this, cons_string);
        Self::output_lda_constant(this, entry);
        this
    }

    pub unsafe fn load_literal_scope(this: *mut Self, scope: *const Scope) -> *mut Self {
        let entry = Self::get_constant_pool_entry_scope(this, scope);
        Self::output_lda_constant(this, entry);
        this
    }

    pub unsafe fn load_literal_ast_bigint(this: *mut Self, bigint: AstBigInt) -> *mut Self {
        let entry = Self::get_constant_pool_entry_ast_bigint(this, bigint);
        Self::output_lda_constant(this, entry);
        this
    }

    pub unsafe fn load_undefined(this: *mut Self) -> *mut Self {
        Self::output_lda_undefined(this);
        this
    }

    pub unsafe fn load_null(this: *mut Self) -> *mut Self {
        Self::output_lda_null(this);
        this
    }

    pub unsafe fn load_the_hole(this: *mut Self) -> *mut Self {
        Self::output_lda_the_hole(this);
        this
    }

    pub unsafe fn load_tdz_hole(this: *mut Self) -> *mut Self {
        Self::output_lda_tdz_hole(this);
        this
    }

    pub unsafe fn load_true(this: *mut Self) -> *mut Self {
        Self::output_lda_true(this);
        this
    }

    pub unsafe fn load_false(this: *mut Self) -> *mut Self {
        Self::output_lda_false(this);
        this
    }

    pub unsafe fn load_boolean(this: *mut Self, value: bool) -> *mut Self {
        if value { Self::load_true(this) } else { Self::load_false(this) }
    }

    /// Register-accumulator transfers.
    pub unsafe fn load_accumulator_with_register(this: *mut Self, reg: Register) -> *mut Self {
        if !(*this).register_optimizer.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t = rt::room!(BytecodeSourceInfo);
                Self::current_source_position(&raw mut t, this, Bytecode::Ldar);
                Self::set_deferred_source_info(this, &raw mut t);
            }
            BytecodeRegisterOptimizer::do_ldar((*this).register_optimizer, reg);
        } else {
            Self::output_ldar(this, reg);
        }
        this
    }

    pub unsafe fn store_accumulator_in_register(this: *mut Self, reg: Register) -> *mut Self {
        if !(*this).register_optimizer.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t = rt::room!(BytecodeSourceInfo);
                Self::current_source_position(&raw mut t, this, Bytecode::Star);
                Self::set_deferred_source_info(this, &raw mut t);
            }
            BytecodeRegisterOptimizer::do_star((*this).register_optimizer, reg);
        } else {
            Self::output_star_raw(this, reg);
        }
        this
    }

    /// Register-register transfer.
    pub unsafe fn move_register(this: *mut Self, from: Register, to: Register) -> *mut Self {
        rt::dcheck!(from.ne(to));
        if !(*this).register_optimizer.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t = rt::room!(BytecodeSourceInfo);
                Self::current_source_position(&raw mut t, this, Bytecode::Mov);
                Self::set_deferred_source_info(this, &raw mut t);
            }
            BytecodeRegisterOptimizer::do_mov((*this).register_optimizer, from, to);
        } else {
            Self::output_mov(this, from, to);
        }
        this
    }

    /// Merges the boilerplate definition at index_obj into the prototype of the
    /// function object in accumulator
    pub unsafe fn set_prototype_properties(this: *mut Self, index_obj: usize, slot: usize) -> *mut Self {
        Self::output_set_prototype_properties(this, index_obj, slot);
        this
    }

    /// Global loads to the accumulator and stores from the accumulator.
    pub unsafe fn load_global(
        this: *mut Self,
        name: *const AstRawString,
        feedback_slot: i32,
        typeof_mode: TypeofMode,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        // Ensure that typeof mode is in sync with the IC slot kind.
        // DCHECK_EQ(GetTypeofModeFromSlotKind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     typeof_mode);
        match typeof_mode {
            TypeofMode::Inside => {
                Self::output_lda_global_inside_typeof(this, name_index, feedback_slot);
            }
            TypeofMode::NotInside => {
                Self::output_lda_global(this, name_index, feedback_slot);
            }
        }
        this
    }

    pub unsafe fn store_global(this: *mut Self, name: *const AstRawString, feedback_slot: i32) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        Self::output_sta_global(this, name_index, feedback_slot);
        this
    }

    /// Load the object at |variable| at |depth| in the context chain starting
    /// with |context| into the accumulator.
    pub unsafe fn load_context_slot(
        this: *mut Self,
        context: Register,
        variable: *mut Variable,
        depth: i32,
    ) -> *mut Self {
        let slot_index = Variable::index(variable);
        if matches!(Variable::maybe_assigned(variable), MaybeAssignedFlag::NotAssigned) {
            if context.is_current_context() && depth == 0 {
                Self::output_lda_immutable_current_context_slot(this, slot_index);
            } else {
                Self::output_lda_immutable_context_slot(this, context, slot_index, depth);
            }
        } else if Scope::has_context_cells(Variable::scope(variable)) {
            rt::dcheck!(!matches!(Variable::mode(variable), VariableMode::Const));
            if context.is_current_context() && depth == 0 {
                Self::output_lda_current_context_slot(this, slot_index);
            } else {
                Self::output_lda_context_slot(this, context, slot_index, depth);
            }
        } else if context.is_current_context() && depth == 0 {
            Self::output_lda_current_context_slot_no_cell(this, slot_index);
        } else {
            Self::output_lda_context_slot_no_cell(this, context, slot_index, depth);
        }
        this
    }

    /// Stores the object in the accumulator into |variable| at |depth| in the
    /// context chain starting with |context|.
    pub unsafe fn store_context_slot(
        this: *mut Self,
        context: Register,
        variable: *mut Variable,
        depth: i32,
    ) -> *mut Self {
        let slot_index = Variable::index(variable);
        if !matches!(Variable::maybe_assigned(variable), MaybeAssignedFlag::NotAssigned)
            && Scope::has_context_cells(Variable::scope(variable))
        {
            rt::dcheck!(!matches!(Variable::mode(variable), VariableMode::Const));
            if context.is_current_context() && depth == 0 {
                Self::output_sta_current_context_slot(this, slot_index);
            } else {
                Self::output_sta_context_slot(this, context, slot_index, depth);
            }
        } else if context.is_current_context() && depth == 0 {
            Self::output_sta_current_context_slot_no_cell(this, slot_index);
        } else {
            Self::output_sta_context_slot_no_cell(this, context, slot_index, depth);
        }
        this
    }

    /// Lookup the variable with |name|.
    pub unsafe fn load_lookup_slot(this: *mut Self, name: *const AstRawString, typeof_mode: TypeofMode) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        match typeof_mode {
            TypeofMode::Inside => {
                Self::output_lda_lookup_slot_inside_typeof(this, name_index);
            }
            TypeofMode::NotInside => {
                Self::output_lda_lookup_slot(this, name_index);
            }
        }
        this
    }

    /// Lookup the variable with |name|, which is known to be at |slot_index| at
    /// |depth| in the context chain if not shadowed by a context extension
    /// somewhere in that context chain.
    pub unsafe fn load_lookup_context_slot(
        this: *mut Self,
        name: *const AstRawString,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
        slot_index: i32,
        depth: i32,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        match typeof_mode {
            TypeofMode::Inside => {
                if matches!(context_mode, ContextMode::HasContextCells) {
                    Self::output_lda_lookup_context_slot_inside_typeof(this, name_index, slot_index, depth);
                } else {
                    Self::output_lda_lookup_context_slot_no_cell_inside_typeof(this, name_index, slot_index, depth);
                }
            }
            TypeofMode::NotInside => {
                if matches!(context_mode, ContextMode::HasContextCells) {
                    Self::output_lda_lookup_context_slot(this, name_index, slot_index, depth);
                } else {
                    Self::output_lda_lookup_context_slot_no_cell(this, name_index, slot_index, depth);
                }
            }
        }
        this
    }

    /// Lookup the variable with |name|, which has its feedback in |feedback_slot|
    /// and is known to be global if not shadowed by a context extension somewhere
    /// up to |depth| in that context chain.
    pub unsafe fn load_lookup_global_slot(
        this: *mut Self,
        name: *const AstRawString,
        typeof_mode: TypeofMode,
        feedback_slot: i32,
        depth: i32,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        match typeof_mode {
            TypeofMode::Inside => {
                Self::output_lda_lookup_global_slot_inside_typeof(this, name_index, feedback_slot, depth);
            }
            TypeofMode::NotInside => {
                Self::output_lda_lookup_global_slot(this, name_index, feedback_slot, depth);
            }
        }
        this
    }

    /// Store value in the accumulator into the variable with |name|.
    pub unsafe fn store_lookup_slot(
        this: *mut Self,
        name: *const AstRawString,
        language_mode: LanguageMode,
        lookup_hoisting_mode: LookupHoistingMode,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        let flags = StoreLookupSlotFlags::encode(language_mode, lookup_hoisting_mode);
        Self::output_sta_lookup_slot(this, name_index, flags);
        this
    }

    /// Named load property.
    pub unsafe fn load_named_property(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        Self::output_get_named_property(this, object, name_index, feedback_slot);
        this
    }

    pub unsafe fn load_named_property_from_super(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        Self::output_get_named_property_from_super(this, object, name_index, feedback_slot);
        this
    }

    /// Keyed load property. The key should be in the accumulator.
    pub unsafe fn load_keyed_property(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        Self::output_get_keyed_property(this, object, feedback_slot);
        this
    }

    pub unsafe fn load_enumerated_keyed_property(
        this: *mut Self,
        object: Register,
        enum_index: Register,
        cache_type: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_get_enumerated_keyed_property(this, object, enum_index, cache_type, feedback_slot);
        this
    }

    pub unsafe fn get_private_field(
        this: *mut Self,
        context: Register,
        slot_index: i32,
        depth: i32,
        object: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_get_private_field(this, context, slot_index, depth, object, feedback_slot);
        this
    }

    pub unsafe fn set_private_field(
        this: *mut Self,
        context: Register,
        slot_index: i32,
        depth: i32,
        object: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_set_private_field(this, context, slot_index, depth, object, feedback_slot);
        this
    }

    /// Named load property of the @@iterator symbol.
    pub unsafe fn load_iterator_property(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::iterator_symbol_constant_pool_entry(this);
        Self::output_get_named_property(this, object, name_index, feedback_slot);
        this
    }

    /// Load and call property of the @@iterator symbol
    pub unsafe fn get_iterator(
        this: *mut Self,
        object: Register,
        load_feedback_slot: i32,
        call_feedback_slot: i32,
    ) -> *mut Self {
        Self::output_get_iterator(this, object, load_feedback_slot, call_feedback_slot);
        this
    }

    pub unsafe fn array_destructure(this: *mut Self, outputs: RegisterList, count: i32) -> *mut Self {
        Self::output_array_destructure(this, outputs, count);
        this
    }

    pub unsafe fn for_of_next(this: *mut Self, object: Register, next: Register, call_slot: i32) -> *mut Self {
        Self::output_for_of_next(this, object, next, call_slot);
        this
    }

    /// Named load property of the @@asyncIterator symbol.
    pub unsafe fn load_async_iterator_property(this: *mut Self, object: Register, feedback_slot: i32) -> *mut Self {
        let name_index = Self::async_iterator_symbol_constant_pool_entry(this);
        Self::output_get_named_property(this, object, name_index, feedback_slot);
        this
    }

    /// Store properties. Flag for needs_set_function_name() should
    /// be in the accumulator.
    pub unsafe fn define_keyed_own_property_in_literal(
        this: *mut Self,
        object: Register,
        name: Register,
        flags: DefineKeyedOwnPropertyInLiteralFlags,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_define_keyed_own_property_in_literal(this, object, name, flags, feedback_slot);
        this
    }

    /// Set a property named by a constant from the constant pool,
    /// trigger the setters and set traps if necessary. The value to be
    /// set should be in the accumulator.
    pub unsafe fn set_named_property(
        this: *mut Self,
        object: Register,
        name_index: usize,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        // Ensure that language mode is in sync with the IC slot kind.
        //
        //     DCHECK_EQ(get_language_mode_from_slot_kind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     language_mode);
        Self::output_set_named_property(this, object, name_index, feedback_slot);
        this
    }

    /// Set a property named by a property name, trigger the setters and
    /// set traps if necessary. The value to be set should be in the
    /// accumulator.
    pub unsafe fn set_named_property_ast_raw_string(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        Self::set_named_property(this, object, name_index, feedback_slot, language_mode)
    }

    /// Define an own property named by a constant from the constant pool,
    /// trigger the defineProperty traps if necessary. The value to be
    /// defined should be in the accumulator.
    pub unsafe fn define_named_own_property(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        // Ensure that the store operation is in sync with the IC slot kind.
        // DCHECK_EQ(FeedbackSlotKind::DefineNamedOwn,
        //     feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot)));
        Self::output_define_named_own_property(this, object, name_index, feedback_slot);
        this
    }

    /// Like define_named_own_property, but may only be used for the initializing
    /// store of a property of an object literal created from a boilerplate: the
    /// property exists in the object's map and still holds the uninitialized
    /// value.
    pub unsafe fn define_named_own_property_in_literal(
        this: *mut Self,
        object: Register,
        name: *const AstRawString,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::get_constant_pool_entry(this, name);
        // Ensure that the store operation is in sync with the IC slot kind.
        // DCHECK_EQ(FeedbackSlotKind::DefineNamedOwn,
        //     feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot)));
        Self::output_define_named_own_property_in_literal(this, object, name_index, feedback_slot);
        this
    }

    /// Set a property keyed by a value in a register, trigger the setters and
    /// set traps if necessary. The value to be set should be in the
    /// accumulator.
    pub unsafe fn set_keyed_property(
        this: *mut Self,
        object: Register,
        key: Register,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> *mut Self {
        // Ensure that language mode is in sync with the IC slot kind.
        //
        //     DCHECK_EQ(get_language_mode_from_slot_kind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     language_mode);
        Self::output_set_keyed_property(this, object, key, feedback_slot);
        this
    }

    /// Define an own property keyed by a value in a register, trigger the
    /// defineProperty traps if necessary. The value to be defined should be
    /// in the accumulator.
    pub unsafe fn define_keyed_own_property(
        this: *mut Self,
        object: Register,
        key: Register,
        flags: DefineKeyedOwnPropertyFlags,
        feedback_slot: i32,
    ) -> *mut Self {
        // Ensure that the IC uses a strict language mode, as this is the only
        // supported mode for this use case.
        //
        //     DCHECK_EQ(get_language_mode_from_slot_kind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     LanguageMode::Strict);
        Self::output_define_keyed_own_property(this, object, key, flags, feedback_slot);
        this
    }

    /// Store an own element in an array literal. The value to be stored should be
    /// in the accumulator.
    pub unsafe fn store_in_array_literal(
        this: *mut Self,
        array: Register,
        index: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_sta_in_array_literal(this, array, index, feedback_slot);
        this
    }

    /// Store the class fields property. The initializer to be stored should
    /// be in the accumulator.
    pub unsafe fn store_class_fields_initializer(
        this: *mut Self,
        constructor: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::class_fields_symbol_constant_pool_entry(this);
        Self::set_named_property(this, constructor, name_index, feedback_slot, LanguageMode::Strict)
    }

    /// Load class fields property.
    pub unsafe fn load_class_fields_initializer(
        this: *mut Self,
        constructor: Register,
        feedback_slot: i32,
    ) -> *mut Self {
        let name_index = Self::class_fields_symbol_constant_pool_entry(this);
        Self::output_get_named_property(this, constructor, name_index, feedback_slot);
        this
    }

    /// Create a new closure for a SharedFunctionInfo which will be inserted at
    /// constant pool index |shared_function_info_entry|.
    pub unsafe fn create_closure(
        this: *mut Self,
        shared_function_info_entry: usize,
        slot: i32,
        flags: i32,
    ) -> *mut Self {
        Self::output_create_closure(this, shared_function_info_entry, slot, flags);
        this
    }

    /// Create a new local context for a |scope|.
    pub unsafe fn create_block_context(this: *mut Self, scope: *const Scope) -> *mut Self {
        let entry = Self::get_constant_pool_entry_scope(this, scope);
        Self::output_create_block_context(this, entry);
        this
    }

    /// Create a new context for a catch block with |exception| and |scope|.
    pub unsafe fn create_catch_context(this: *mut Self, exception: Register, scope: *const Scope) -> *mut Self {
        let scope_index = Self::get_constant_pool_entry_scope(this, scope);
        Self::output_create_catch_context(this, exception, scope_index);
        this
    }

    /// Create a new context with the given |scope| and size |slots|.
    pub unsafe fn create_function_context(this: *mut Self, scope: *const Scope, slots: i32) -> *mut Self {
        let scope_index = Self::get_constant_pool_entry_scope(this, scope);
        if Scope::has_context_cells(scope) {
            Self::output_create_function_context_with_cells(this, scope_index, slots);
        } else {
            Self::output_create_function_context(this, scope_index, slots);
        }
        this
    }

    /// Create a new eval context with the given |scope| and size |slots|.
    pub unsafe fn create_eval_context(this: *mut Self, scope: *const Scope, slots: i32) -> *mut Self {
        let scope_index = Self::get_constant_pool_entry_scope(this, scope);
        Self::output_create_eval_context(this, scope_index, slots);
        this
    }

    /// Creates a new context with the given |scope| for a with-statement
    /// with the |object| in a register.
    pub unsafe fn create_with_context(this: *mut Self, object: Register, scope: *const Scope) -> *mut Self {
        let scope_index = Self::get_constant_pool_entry_scope(this, scope);
        Self::output_create_with_context(this, object, scope_index);
        this
    }

    /// Create a new arguments object in the accumulator.
    pub unsafe fn create_arguments(this: *mut Self, type_: CreateArgumentsType) -> *mut Self {
        match type_ {
            CreateArgumentsType::MappedArguments => {
                Self::output_create_mapped_arguments(this);
            }
            CreateArgumentsType::UnmappedArguments => {
                Self::output_create_unmapped_arguments(this);
            }
            CreateArgumentsType::RestParameter => {
                Self::output_create_rest_parameter(this);
            }
        }
        this
    }

    /// Literals creation.  Constant elements should be in the accumulator.
    pub unsafe fn create_regexp_literal(
        this: *mut Self,
        pattern: *const AstRawString,
        literal_index: i32,
        flags: i32,
    ) -> *mut Self {
        let pattern_entry = Self::get_constant_pool_entry(this, pattern);
        Self::output_create_regexp_literal(this, pattern_entry, literal_index, flags);
        this
    }

    pub unsafe fn create_empty_array_literal(this: *mut Self, literal_index: i32) -> *mut Self {
        Self::output_create_empty_array_literal(this, literal_index);
        this
    }

    pub unsafe fn create_array_literal(
        this: *mut Self,
        constant_elements_entry: usize,
        literal_index: i32,
        flags: i32,
    ) -> *mut Self {
        Self::output_create_array_literal(this, constant_elements_entry, literal_index, flags);
        this
    }

    pub unsafe fn create_array_from_iterable(this: *mut Self) -> *mut Self {
        Self::output_create_array_from_iterable(this);
        this
    }

    pub unsafe fn create_object_literal(
        this: *mut Self,
        constant_properties_entry: usize,
        literal_index: i32,
        flags: i32,
    ) -> *mut Self {
        Self::output_create_object_literal(this, constant_properties_entry, literal_index, flags);
        this
    }

    pub unsafe fn create_empty_object_literal(this: *mut Self) -> *mut Self {
        Self::output_create_empty_object_literal(this);
        this
    }

    pub unsafe fn clone_object(this: *mut Self, source: Register, flags: i32, feedback_slot: i32) -> *mut Self {
        Self::output_clone_object(this, source, flags, feedback_slot);
        this
    }

    /// Gets or creates the template for a TemplateObjectDescription which will
    /// be inserted at constant pool index |template_object_description_entry|.
    pub unsafe fn get_template_object(
        this: *mut Self,
        template_object_description_entry: usize,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_get_template_object(this, template_object_description_entry, feedback_slot);
        this
    }

    /// Push the context in accumulator as the new context, and store in register
    /// |context|.
    pub unsafe fn push_context(this: *mut Self, context: Register) -> *mut Self {
        Self::output_push_context(this, context);
        this
    }

    /// Pop the current context and replace with |context|.
    pub unsafe fn pop_context(this: *mut Self, context: Register) -> *mut Self {
        Self::output_pop_context(this, context);
        this
    }

    /// Converts accumulator and stores result in register |out|.
    pub unsafe fn to_object(this: *mut Self, out: Register) -> *mut Self {
        Self::output_to_object(this, out);
        this
    }

    /// Converts accumulator and stores result back in accumulator.
    pub unsafe fn to_name(this: *mut Self) -> *mut Self {
        Self::output_to_name(this);
        this
    }

    pub unsafe fn to_string(this: *mut Self) -> *mut Self {
        Self::output_to_string(this);
        this
    }

    pub unsafe fn to_boolean(this: *mut Self, mode: ToBooleanMode) -> *mut Self {
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            // No-op, the accumulator is already a boolean and ToBoolean both reads and
            // writes the accumulator.
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            Self::output_to_boolean(this);
        }
        this
    }

    pub unsafe fn to_number(this: *mut Self, feedback_slot: i32) -> *mut Self {
        Self::output_to_number(this, feedback_slot);
        this
    }

    pub unsafe fn to_numeric(this: *mut Self, feedback_slot: i32) -> *mut Self {
        Self::output_to_numeric(this, feedback_slot);
        this
    }

    /// Flow Control.
    pub unsafe fn bind(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // Don't generate code for a label which hasn't had a corresponding forward
        // jump generated already. For backwards jumps, use bind_loop_header.
        if !(*label).has_referrer_jump() {
            return this;
        }
        // Flush the register optimizer when binding a label to ensure all
        // expected registers are valid when jumping to this label.
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::flush((*this).register_optimizer);
            BytecodeRegisterOptimizer::reset_type_hint_for_accumulator((*this).register_optimizer);
        }
        BytecodeArrayWriter::bind_label(&raw mut (*this).bytecode_array_writer, label);
        this
    }

    pub unsafe fn bind_bytecode_loop_header(this: *mut Self, loop_header: *mut BytecodeLoopHeader) -> *mut Self {
        // Flush the register optimizer when starting a loop to ensure all expected
        // registers are valid when jumping to the loop header.
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::flush((*this).register_optimizer);
            BytecodeRegisterOptimizer::reset_type_hint_for_accumulator((*this).register_optimizer);
        }
        BytecodeArrayWriter::bind_loop_header(&raw mut (*this).bytecode_array_writer, loop_header);
        this
    }

    pub unsafe fn bind_bytecode_jump_table(
        this: *mut Self,
        jump_table: *mut BytecodeJumpTable,
        case_value: i32,
    ) -> *mut Self {
        // Flush the register optimizer when binding a jump table entry to ensure
        // all expected registers are valid when jumping to this location.
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::flush((*this).register_optimizer);
            BytecodeRegisterOptimizer::reset_type_hint_for_accumulator((*this).register_optimizer);
        }
        BytecodeArrayWriter::bind_jump_table_entry(&raw mut (*this).bytecode_array_writer, jump_table, case_value);
        this
    }

    /// Exception handling.
    pub unsafe fn mark_handler(this: *mut Self, handler_id: i32, catch_prediction: CatchPrediction) -> *mut Self {
        // The handler starts a new basic block, and any reasonable try block won't
        // let control fall through into it.
        rt::dcheck!(
            (*this).register_optimizer.is_null()
                || BytecodeRegisterOptimizer::ensure_all_registers_are_flushed((*this).register_optimizer)
        );
        rt::dcheck!(
            (*this).register_optimizer.is_null()
                || BytecodeRegisterOptimizer::is_accumulator_reset((*this).register_optimizer)
        );
        BytecodeArrayWriter::bind_handler_target(
            &raw mut (*this).bytecode_array_writer,
            Self::handler_table_builder(this),
            handler_id,
        );
        HandlerTableBuilder::set_prediction(Self::handler_table_builder(this), handler_id, catch_prediction);
        this
    }

    pub unsafe fn mark_try_begin(this: *mut Self, handler_id: i32, context: Register) -> *mut Self {
        // Flush registers to make sure everything visible to the handler is
        // materialized.
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::flush((*this).register_optimizer);
        }
        BytecodeArrayWriter::bind_try_region_start(
            &raw mut (*this).bytecode_array_writer,
            Self::handler_table_builder(this),
            handler_id,
        );
        HandlerTableBuilder::set_context_register(Self::handler_table_builder(this), handler_id, context);
        this
    }

    pub unsafe fn mark_try_end(this: *mut Self, handler_id: i32) -> *mut Self {
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::reset_type_hint_for_accumulator((*this).register_optimizer);
        }
        BytecodeArrayWriter::bind_try_region_end(
            &raw mut (*this).bytecode_array_writer,
            Self::handler_table_builder(this),
            handler_id,
        );
        this
    }

    pub unsafe fn drop_handler_entry(this: *mut Self, handler_id: i32) -> *mut Self {
        HandlerTableBuilder::drop_handler_entry(Self::handler_table_builder(this), handler_id);
        this
    }

    pub unsafe fn jump(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump(this, label, 0);
        this
    }

    pub unsafe fn jump_if_true(this: *mut Self, mode: ToBooleanMode, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            Self::output_jump_if_true(this, label, 0);
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            Self::output_jump_if_to_boolean_true(this, label, 0);
        }
        this
    }

    pub unsafe fn jump_if_false(this: *mut Self, mode: ToBooleanMode, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            Self::output_jump_if_false(this, label, 0);
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            Self::output_jump_if_to_boolean_false(this, label, 0);
        }
        this
    }

    pub unsafe fn jump_if_null(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_null(this, label, 0);
        this
    }

    pub unsafe fn jump_if_not_null(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_not_null(this, label, 0);
        this
    }

    pub unsafe fn jump_if_undefined(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_undefined(this, label, 0);
        this
    }

    pub unsafe fn jump_if_undefined_or_null(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_undefined_or_null(this, label, 0);
        this
    }

    pub unsafe fn jump_if_not_undefined(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_not_undefined(this, label, 0);
        this
    }

    pub unsafe fn jump_if_nil(this: *mut Self, label: *mut BytecodeLabel, op: TokenValue, nil: NilValue) -> *mut Self {
        if matches!(op, TokenValue::Eq) {
            // TODO(rmcilroy): Implement jump_if_undetectable.
            Self::jump_if_true(Self::compare_undetectable(this), ToBooleanMode::AlreadyBoolean, label)
        } else if matches!(nil, NilValue::UndefinedValue) {
            Self::jump_if_undefined(this, label)
        } else {
            Self::jump_if_null(this, label)
        }
    }

    pub unsafe fn jump_if_not_nil(
        this: *mut Self,
        label: *mut BytecodeLabel,
        op: TokenValue,
        nil: NilValue,
    ) -> *mut Self {
        if matches!(op, TokenValue::Eq) {
            // TODO(rmcilroy): Implement jump_if_undetectable.
            Self::jump_if_false(Self::compare_undetectable(this), ToBooleanMode::AlreadyBoolean, label)
        } else if matches!(nil, NilValue::UndefinedValue) {
            Self::jump_if_not_undefined(this, label)
        } else {
            Self::jump_if_not_null(this, label)
        }
    }

    pub unsafe fn jump_if_js_receiver(this: *mut Self, label: *mut BytecodeLabel) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_js_receiver(this, label, 0);
        this
    }

    pub unsafe fn jump_if_for_in_done(
        this: *mut Self,
        label: *mut BytecodeLabel,
        index: Register,
        cache_length: Register,
    ) -> *mut Self {
        // DCHECK(!label->is_bound());
        Self::output_jump_if_for_in_done(this, label, 0, index, cache_length);
        this
    }

    pub unsafe fn jump_loop(
        this: *mut Self,
        loop_header: *mut BytecodeLoopHeader,
        loop_depth: i32,
        position: i32,
        feedback_slot: i32,
    ) -> *mut Self {
        if position != NO_SOURCE_POSITION {
            // We need to attach a non-breakable source position to JumpLoop for its
            // implicit stack check, so we simply add it as expression position. There
            // can be a prior statement position from constructs like:
            //
            //    do var x;  while (false);
            //
            // A Nop could be inserted for empty statements, but since no code
            // is associated with these positions, instead we force the jump loop's
            // expression position which eliminates the empty statement's position.
            BytecodeSourceInfo::force_expression_position(&raw mut (*this).latest_source_info, position);
        }
        Self::output_jump_loop(this, loop_header, loop_depth, feedback_slot);
        this
    }

    pub unsafe fn switch_on_smi_no_feedback(this: *mut Self, jump_table: *mut BytecodeJumpTable) -> *mut Self {
        Self::output_switch_on_smi_no_feedback(this, jump_table);
        this
    }

    /// Sets the pending message to the value in the accumulator, and returns the
    /// previous pending message in the accumulator.
    pub unsafe fn set_pending_message(this: *mut Self) -> *mut Self {
        Self::output_set_pending_message(this);
        this
    }

    pub unsafe fn throw(this: *mut Self) -> *mut Self {
        Self::output_throw(this);
        this
    }

    pub unsafe fn re_throw(this: *mut Self) -> *mut Self {
        Self::output_re_throw(this);
        this
    }

    pub unsafe fn abort(this: *mut Self, reason: AbortReason) -> *mut Self {
        rt::dcheck!((reason as u8) < AbortReason::LastErrorMessage as u8);
        rt::dcheck!(reason as u8 >= AbortReason::NoReason as u8);
        Self::output_abort(this, reason as i32);
        this
    }

    pub unsafe fn return_(this: *mut Self) -> *mut Self {
        Self::output_return(this);
        this
    }

    pub unsafe fn throw_reference_error_if_tdz_hole(this: *mut Self, name: *const AstRawString) -> *mut Self {
        let entry = Self::get_constant_pool_entry(this, name);
        Self::output_throw_reference_error_if_tdz_hole(this, entry);
        this
    }

    pub unsafe fn throw_super_not_called_if_tdz_hole(this: *mut Self) -> *mut Self {
        Self::output_throw_super_not_called_if_tdz_hole(this);
        this
    }

    pub unsafe fn throw_super_already_called_if_not_tdz_hole(this: *mut Self) -> *mut Self {
        Self::output_throw_super_already_called_if_not_tdz_hole(this);
        this
    }

    pub unsafe fn throw_if_not_super_constructor(this: *mut Self, constructor: Register) -> *mut Self {
        Self::output_throw_if_not_super_constructor(this, constructor);
        this
    }

    /// Debugger.
    pub unsafe fn debugger(this: *mut Self) -> *mut Self {
        Self::output_debugger(this);
        this
    }

    /// Increment the block counter at the given slot (block code coverage).
    pub unsafe fn inc_block_counter(this: *mut Self, coverage_array_slot: i32) -> *mut Self {
        Self::output_inc_block_counter(this, coverage_array_slot);
        this
    }

    /// Complex flow control.
    pub unsafe fn for_in_enumerate(this: *mut Self, receiver: Register) -> *mut Self {
        Self::output_for_in_enumerate(this, receiver);
        this
    }

    pub unsafe fn for_in_prepare(this: *mut Self, cache_info_triple: RegisterList, feedback_slot: i32) -> *mut Self {
        rt::dcheck!(3 == cache_info_triple.register_count());
        Self::output_for_in_prepare(this, cache_info_triple, feedback_slot);
        this
    }

    pub unsafe fn for_in_next(
        this: *mut Self,
        receiver: Register,
        index: Register,
        cache_type_array_pair: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        rt::dcheck!(2 == cache_type_array_pair.register_count());
        Self::output_for_in_next(this, receiver, index, cache_type_array_pair, feedback_slot);
        this
    }

    pub unsafe fn for_in_step(this: *mut Self, index: Register) -> *mut Self {
        Self::output_for_in_step(this, index);
        this
    }

    /// Store from the accumulator into a module variable. |depth| is the depth of
    /// the current context relative to the module context.
    pub unsafe fn store_module_variable(this: *mut Self, cell_index: i32, depth: i32) -> *mut Self {
        Self::output_sta_module_variable(this, cell_index, depth);
        this
    }

    /// Load from a module variable into the accumulator. |depth| is the depth of
    /// the current context relative to the module context.
    pub unsafe fn load_module_variable(this: *mut Self, cell_index: i32, depth: i32) -> *mut Self {
        Self::output_lda_module_variable(this, cell_index, depth);
        this
    }

    /// Generators.
    pub unsafe fn suspend_generator(
        this: *mut Self,
        generator: Register,
        registers: RegisterList,
        suspend_id: i32,
    ) -> *mut Self {
        Self::output_suspend_generator(this, generator, registers, registers.register_count(), suspend_id);
        this
    }

    pub unsafe fn switch_on_generator_state(
        this: *mut Self,
        generator: Register,
        jump_table: *mut BytecodeJumpTable,
    ) -> *mut Self {
        rt::dcheck!(BytecodeJumpTable::case_value_base(jump_table) == 0);
        let mut node = Self::create_switch_on_generator_state_node(
            this,
            generator,
            BytecodeJumpTable::constant_pool_index(jump_table),
            BytecodeJumpTable::size(jump_table),
        );
        Self::write_switch(this, &raw mut node, jump_table);
        this
    }

    pub unsafe fn resume_generator(this: *mut Self, generator: Register, registers: RegisterList) -> *mut Self {
        Self::output_resume_generator(this, generator, registers, registers.register_count());
        this
    }

    /// Call a JS function which is known to be a property of a JS object. The
    /// JSFunction or Callable to be called should be in |callable|. The arguments
    /// should be in |args|, with the receiver in |args[0]|. Type feedback is
    /// recorded in the |feedback_slot| in the type feedback vector.
    pub unsafe fn call_property(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        if args.register_count() == 1 {
            Self::output_call_property0(this, callable, args.index(0), feedback_slot);
        } else if args.register_count() == 2 {
            Self::output_call_property1(this, callable, args.index(0), args.index(1), feedback_slot);
        } else if args.register_count() == 3 {
            Self::output_call_property2(this, callable, args.index(0), args.index(1), args.index(2), feedback_slot);
        } else {
            Self::output_call_property(this, callable, args, args.register_count(), feedback_slot);
        }
        this
    }

    /// Call a JS function with an known undefined receiver. The JSFunction or
    /// Callable to be called should be in |callable|. The arguments should be in
    /// |args|, with no receiver as it is implicitly set to undefined. Type
    /// feedback is recorded in the |feedback_slot| in the type feedback vector.
    pub unsafe fn call_undefined_receiver(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        if args.register_count() == 0 {
            Self::output_call_undefined_receiver0(this, callable, feedback_slot);
        } else if args.register_count() == 1 {
            Self::output_call_undefined_receiver1(this, callable, args.index(0), feedback_slot);
        } else if args.register_count() == 2 {
            Self::output_call_undefined_receiver2(this, callable, args.index(0), args.index(1), feedback_slot);
        } else {
            Self::output_call_undefined_receiver(this, callable, args, args.register_count(), feedback_slot);
        }
        this
    }

    /// Call a JS function with an any receiver, possibly (but not necessarily)
    /// undefined. The JSFunction or Callable to be called should be in |callable|.
    /// The arguments should be in |args|, with the receiver in |args[0]|. Type
    /// feedback is recorded in the |feedback_slot| in the type feedback vector.
    pub unsafe fn call_any_receiver(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_call_any_receiver(this, callable, args, args.register_count(), feedback_slot);
        this
    }

    /// Call a JS function. The JSFunction or Callable to be called should be in
    /// |callable|, the receiver in |args[0]| and the arguments in |args[1]|
    /// onwards. The final argument must be a spread.
    pub unsafe fn call_with_spread(
        this: *mut Self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> *mut Self {
        Self::output_call_with_spread(this, callable, args, args.register_count(), feedback_slot);
        this
    }

    /// Call the Construct operator. The accumulator holds the |new_target|.
    /// The |constructor| is in a register and arguments are in |args|.
    pub unsafe fn construct(
        this: *mut Self,
        constructor: Register,
        args: RegisterList,
        feedback_slot_id: i32,
    ) -> *mut Self {
        Self::output_construct(this, constructor, args, args.register_count(), feedback_slot_id);
        this
    }

    /// Call the Construct operator for use with a spread. The accumulator holds
    /// the |new_target|. The |constructor| is in a register and arguments are in
    /// |args|. The final argument must be a spread.
    pub unsafe fn construct_with_spread(
        this: *mut Self,
        constructor: Register,
        args: RegisterList,
        feedback_slot_id: i32,
    ) -> *mut Self {
        Self::output_construct_with_spread(this, constructor, args, args.register_count(), feedback_slot_id);
        this
    }

    /// Call the Construct operator, forwarding all arguments passed to the current
    /// interpreted frame, including the receiver. The accumulator holds the
    /// |new_target|. The |constructor| is in a register.
    pub unsafe fn construct_forward_all_args(
        this: *mut Self,
        constructor: Register,
        feedback_slot_id: i32,
    ) -> *mut Self {
        Self::output_construct_forward_all_args(this, constructor, feedback_slot_id);
        this
    }

    /// Call the runtime function with |function_id| and arguments |args|.
    pub unsafe fn call_runtime_with_args(this: *mut Self, function_id: FunctionId, args: RegisterList) -> *mut Self {
        rt::dcheck!(1 == (*Runtime::function_for_id(function_id)).result_size);
        rt::dcheck!(Bytecodes::size_for_unsigned_operand(function_id as u32) as u8 <= OperandSize::Short as u8);
        Self::update_max_arguments(this, args.register_count());
        if IntrinsicsHelper::is_supported(function_id) {
            let intrinsic_id = IntrinsicsHelper::from_runtime_id(function_id);
            Self::output_invoke_intrinsic(this, intrinsic_id as i32, args, args.register_count());
        } else {
            Self::output_call_runtime(this, function_id as i32, args, args.register_count());
        }
        this
    }

    /// Call the runtime function with |function_id| with single argument |arg|.
    pub unsafe fn call_runtime_with_arg(this: *mut Self, function_id: FunctionId, arg: Register) -> *mut Self {
        Self::call_runtime_with_args(this, function_id, RegisterList::with_register(arg))
    }

    /// Call the runtime function with |function_id| with no arguments.
    pub unsafe fn call_runtime(this: *mut Self, function_id: FunctionId) -> *mut Self {
        Self::call_runtime_with_args(this, function_id, RegisterList::new())
    }

    /// Call the runtime function with |function_id| and arguments |args|, that
    /// returns a pair of values. The return values will be returned in
    /// |return_pair|.
    pub unsafe fn call_runtime_for_pair(
        this: *mut Self,
        function_id: FunctionId,
        args: RegisterList,
        return_pair: RegisterList,
    ) -> *mut Self {
        rt::dcheck!(2 == (*Runtime::function_for_id(function_id)).result_size);
        rt::dcheck!(Bytecodes::size_for_unsigned_operand(function_id as u32) as u8 <= OperandSize::Short as u8);
        rt::dcheck!(2 == return_pair.register_count());
        Self::update_max_arguments(this, args.register_count());
        Self::output_call_runtime_for_pair(this, function_id as u16, args, args.register_count(), return_pair);
        this
    }

    /// Call the runtime function with |function_id| with single argument |arg|
    /// that returns a pair of values. The return values will be returned in
    /// |return_pair|.
    pub unsafe fn call_runtime_for_pair_register(
        this: *mut Self,
        function_id: FunctionId,
        arg: Register,
        return_pair: RegisterList,
    ) -> *mut Self {
        Self::call_runtime_for_pair(this, function_id, RegisterList::with_register(arg), return_pair)
    }

    /// Call the JS runtime function with |context_index| and arguments |args|,
    /// with no receiver as it is implicitly set to undefined.
    pub unsafe fn call_js_runtime(this: *mut Self, context_index: i32, args: RegisterList) -> *mut Self {
        Self::update_max_arguments(this, args.register_count());
        Self::output_call_js_runtime(this, context_index, args, args.register_count());
        this
    }

    /// Deletes property from an object. This expects that accumulator contains
    /// the key to be deleted and the register contains a reference to the object.
    pub unsafe fn delete(this: *mut Self, object: Register, language_mode: LanguageMode) -> *mut Self {
        if matches!(language_mode, LanguageMode::Sloppy) {
            Self::output_delete_property_sloppy(this, object);
        } else {
            rt::dcheck!(matches!(language_mode, LanguageMode::Strict));
            Self::output_delete_property_strict(this, object);
        }
        this
    }

    /// Gets a constant pool entry.
    pub unsafe fn get_constant_pool_entry(this: *mut Self, raw_string: *const AstRawString) -> usize {
        ConstantArrayBuilder::insert_ast_raw_string(Self::constant_array_builder(this), raw_string)
    }

    pub unsafe fn get_constant_pool_entry_ast_cons_string(this: *mut Self, cons_string: *const AstConsString) -> usize {
        ConstantArrayBuilder::insert_ast_cons_string(Self::constant_array_builder(this), cons_string)
    }

    pub unsafe fn get_constant_pool_entry_ast_bigint(this: *mut Self, bigint: AstBigInt) -> usize {
        ConstantArrayBuilder::insert_ast_bigint(Self::constant_array_builder(this), bigint)
    }

    pub unsafe fn get_constant_pool_entry_scope(this: *mut Self, scope: *const Scope) -> usize {
        ConstantArrayBuilder::insert_scope(Self::constant_array_builder(this), scope)
    }

    pub unsafe fn get_constant_pool_entry_f64(this: *mut Self, number: f64) -> usize {
        ConstantArrayBuilder::insert_f64(Self::constant_array_builder(this), number)
    }

    pub unsafe fn async_iterator_symbol_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_async_iterator_symbol(Self::constant_array_builder(this))
    }

    pub unsafe fn class_fields_symbol_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_class_fields_symbol(Self::constant_array_builder(this))
    }

    pub unsafe fn empty_array_boilerplate_description_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_empty_array_boilerplate_description(Self::constant_array_builder(this))
    }

    pub unsafe fn empty_fixed_array_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_empty_fixed_array(Self::constant_array_builder(this))
    }

    pub unsafe fn empty_object_boilerplate_description_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_empty_object_boilerplate_description(Self::constant_array_builder(this))
    }

    pub unsafe fn interpreter_trampoline_symbol_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_interpreter_trampoline_symbol(Self::constant_array_builder(this))
    }

    pub unsafe fn iterator_symbol_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_iterator_symbol(Self::constant_array_builder(this))
    }

    pub unsafe fn nan_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_nan(Self::constant_array_builder(this))
    }

    /// Allocates a new jump table of given |size| and |case_value_base| in the
    /// constant pool.
    pub unsafe fn allocate_jump_table(this: *mut Self, size: i32, case_value_base: i32) -> *mut BytecodeJumpTable {
        rt::dcheck!(size > 0);
        rt::dcheck!(!Self::remainder_of_block_is_dead(this));
        let constant_pool_index =
            ConstantArrayBuilder::insert_jump_table(Self::constant_array_builder(this), size as usize);
        Zone::make(
            Self::zone(this),
            BytecodeJumpTable::new(constant_pool_index, size, case_value_base, Self::zone(this)),
        )
    }

    pub unsafe fn trim_jump_table(this: *mut Self, jump_table: *mut BytecodeJumpTable, size: i32) {
        if size == BytecodeJumpTable::size(jump_table) {
            return;
        }
        BytecodeArrayWriter::patch_jump_table_size(&raw mut (*this).bytecode_array_writer, jump_table, size);
    }

    /// Allocates a slot in the constant pool which can later be set.
    pub unsafe fn allocate_deferred_constant_pool_entry(this: *mut Self) -> usize {
        ConstantArrayBuilder::insert_deferred(Self::constant_array_builder(this))
    }

    /// Sets the deferred value into an allocated constant pool entry.
    pub unsafe fn set_deferred_constant_pool_entry(this: *mut Self, entry: usize, object: Handle<Object>) {
        ConstantArrayBuilder::set_deferred_at(Self::constant_array_builder(this), entry, object);
    }

    pub unsafe fn register_is_valid(this: *const Self, reg: Register) -> bool {
        if !reg.is_valid() {
            return false;
        }
        if reg.is_current_context() || reg.is_function_closure() {
            true
        } else if reg.is_parameter() {
            let parameter_index = reg.to_parameter_index();
            parameter_index >= 0 && parameter_index < Self::parameter_count(this) as i32
        } else if reg.index() < Self::fixed_register_count(this) {
            true
        } else {
            BytecodeRegisterAllocator::register_is_live(Self::register_allocator(this), reg)
        }
    }

    pub unsafe fn register_list_is_valid(this: *const Self, reg_list: RegisterList) -> bool {
        if reg_list.register_count() == 0 {
            reg_list.first_register().eq(Register::new(0))
        } else {
            let first_reg_index = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                if !Self::register_is_valid(this, Register::new(first_reg_index.wrapping_add(i))) {
                    return false;
                }
            }
            true
        }
    }

    /// Returns the raw operand value for the given register or register list.
    pub unsafe fn get_input_register_operand(this: *mut Self, mut reg: Register) -> u32 {
        rt::dcheck!(Self::register_is_valid(this, reg));
        if !(*this).register_optimizer.is_null() {
            reg = BytecodeRegisterOptimizer::get_input_register((*this).register_optimizer, reg);
        }
        reg.to_operand() as u32
    }

    pub unsafe fn get_output_register_operand(this: *mut Self, reg: Register) -> u32 {
        rt::dcheck!(Self::register_is_valid(this, reg));
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::prepare_output_register((*this).register_optimizer, reg);
        }
        reg.to_operand() as u32
    }

    pub unsafe fn get_input_output_register_operand(this: *mut Self, reg: Register) -> u32 {
        rt::dcheck!(Self::register_is_valid(this, reg));
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::prepare_output_register((*this).register_optimizer, reg);
            rt::dcheck!(reg.eq(BytecodeRegisterOptimizer::get_input_register((*this).register_optimizer, reg)));
        }
        reg.to_operand() as u32
    }

    pub unsafe fn get_input_register_list_operand(this: *mut Self, mut reg_list: RegisterList) -> u32 {
        rt::dcheck!(Self::register_list_is_valid(this, reg_list));
        if !(*this).register_optimizer.is_null() {
            reg_list = BytecodeRegisterOptimizer::get_input_register_list((*this).register_optimizer, reg_list);
        }
        reg_list.first_register().to_operand() as u32
    }

    pub unsafe fn get_output_register_list_operand(this: *mut Self, reg_list: RegisterList) -> u32 {
        rt::dcheck!(Self::register_list_is_valid(this, reg_list));
        if !(*this).register_optimizer.is_null() {
            BytecodeRegisterOptimizer::prepare_output_register_list((*this).register_optimizer, reg_list);
        }
        reg_list.first_register().to_operand() as u32
    }

    pub unsafe fn emit_function_start_source_position(this: *mut Self, position: i32) {
        BytecodeArrayWriter::set_function_entry_source_position(&raw mut (*this).bytecode_array_writer, position);
        // Force an expression position to make sure we have one. If the next bytecode
        // overwrites it, it’s fine since it would mean we have a source position
        // anyway.
        BytecodeSourceInfo::force_expression_position(&raw mut (*this).latest_source_info, position);
    }
}

pub unsafe fn print_to_boolean_mode(os: *mut ostream, mode: *const ToBooleanMode) -> *mut ostream {
    match *mode {
        ToBooleanMode::AlreadyBoolean => print_str(os, c"AlreadyBoolean".as_ptr()),
        ToBooleanMode::ConvertToBoolean => print_str(os, c"ConvertToBoolean".as_ptr()),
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
    let all = set(all, Bytecode::Ldar, Bytecode::LdaImmutableCurrentContextSlot, LOADS);
    let all = set(all, Bytecode::FIRST_SHORT_STAR, Bytecode::LAST_SHORT_STAR, 0);
    let all = set(all, Bytecode::Star, Bytecode::PopContext, 0);
    let all = set(all, Bytecode::TestReferenceEqual, Bytecode::TestTypeOf, 0);
    let all = set(all, Bytecode::JumpLoop, Bytecode::JumpIfForInDone, 0);
    let all = set(all, Bytecode::SwitchOnSmiNoFeedback, Bytecode::SwitchOnSmiNoFeedback, 0);
    let all = set(all, Bytecode::SwitchOnGeneratorState, Bytecode::SwitchOnGeneratorState, 0);
    let all = set(all, Bytecode::Return, Bytecode::Return, LEAVES);
    let all = set(all, Bytecode::Jump, Bytecode::Jump, LEAVES);
    let all = set(all, Bytecode::JumpConstant, Bytecode::JumpConstant, LEAVES);
    let all = set(all, Bytecode::JumpLoop, Bytecode::JumpLoop, LEAVES | ACTS);
    let all = set(all, Bytecode::Throw, Bytecode::Throw, LEAVES | ACTS);
    let all = set(all, Bytecode::ReThrow, Bytecode::ReThrow, LEAVES | ACTS);
    let all = set(all, Bytecode::Abort, Bytecode::Abort, LEAVES | ACTS);
    set(all, Bytecode::SuspendGenerator, Bytecode::SuspendGenerator, LEAVES | ACTS)
};

const fn set(mut all: [u8; 256], first: Bytecode, last: Bytecode, what: u8) -> [u8; 256] {
    let mut at = first as usize;
    while at <= last as usize {
        all[at] = what;
        at += 1;
    }
    all
}
