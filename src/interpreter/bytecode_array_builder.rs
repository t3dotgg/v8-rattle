// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-builder.cc, src/interpreter/bytecode-array-builder.h

use std::ptr;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::ostream::{ostream, print_str};
use crate::src::ast::ast::{Expression, Statement};
use crate::src::ast::ast_value_factory::{AstBigInt, AstConsString, AstRawString};
use crate::src::ast::scopes::Scope;
use crate::src::ast::variables::Variable;
use crate::src::base::flags::{DefineKeyedOwnPropertyFlags, DefineKeyedOwnPropertyInLiteralFlags, Flags};
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::checked_cast;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::handler_table::CatchPrediction;
use crate::src::codegen::source_position_table::{RecordingMode, SourcePositionTableBuilder};
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, ContextMode, CreateArgumentsType, LanguageMode, LookupHoistingMode,
    MaybeAssignedFlag, NO_SOURCE_POSITION, TypeofMode, UNINITIALIZED_EMBEDDED_FEEDBACK,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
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
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::interpreter::interpreter_intrinsics::IntrinsicsHelper;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::parsing::token::TokenValue;
use crate::src::runtime::runtime::FunctionId;
use crate::src::zone::zone::{Zone, ZoneObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::FEEDBACK_IS_EMBEDDED, src::common::globals::VariableMode,
    src::common::globals::kJSArgcReceiverSlots, src::interpreter::bytecode_operands::OperandSize,
    src::runtime::runtime::Runtime,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayBuilder {
    pub zone: Ptr<Zone>,
    pub feedback_vector_spec: Ptr<FeedbackVectorSpec>,
    pub bytecode_generated: bool,
    pub constant_array_builder: ConstantArrayBuilder,
    pub handler_table_builder: HandlerTableBuilder,
    pub parameter_count: u16,
    pub max_arguments: u16,
    pub local_register_count: i32,
    pub register_allocator: BytecodeRegisterAllocator,
    pub bytecode_array_writer: BytecodeArrayWriter,
    pub register_optimizer: Ptr<BytecodeRegisterOptimizer>,
    pub latest_source_info: BytecodeSourceInfo,
    pub deferred_source_info: BytecodeSourceInfo,
    pub potentially_throwing_bytecode_count: i32,
}

impl BytecodeArrayBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.constant_array_builder.destroy(); }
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
    pub unsafe fn parameter_count(&self) -> u16 { self.parameter_count }

    #[inline]
    pub unsafe fn max_arguments(&self) -> u16 { self.max_arguments }

    #[inline]
    pub unsafe fn update_max_arguments(&self, max_arguments: i32) {
        let _cmp = max_arguments <= Code::MAX_ARGUMENTS;
        rt::check!(_cmp, v8_fatal, c"max_arguments <= Code::kMaxArguments");
        self.m().max_arguments = self.max_arguments.max(max_arguments as u16);
    }

    /// Get the number of locals required for bytecode array.
    #[inline]
    // DCHECK_GE(local_register_count, 0);
    pub unsafe fn locals_count(&self) -> i32 { self.local_register_count }

    #[inline]
    pub unsafe fn potentially_throwing_bytecode_count(&self) -> i32 { self.potentially_throwing_bytecode_count }

    /// Returns the number of fixed (non-temporary) registers.
    #[inline]
    pub unsafe fn fixed_register_count(&self) -> i32 { self.locals_count() }

    /// Returns the number of fixed and temporary registers.
    #[inline]
    // DCHECK_LE(fixed_register_count(), register_allocator()->maximum_register_count());
    pub unsafe fn total_register_count(&self) -> i32 { self.register_allocator().maximum_register_count() }

    /// Creates a new handler table entry and returns a {hander_id} identifying the
    /// entry, so that it can be referenced by above exception handling support.
    #[inline]
    pub unsafe fn new_handler_entry(&self) -> i32 { self.handler_table_builder().new_handler_entry() }

    #[inline]
    pub unsafe fn get_register_optimizer(&self) -> Ptr<BytecodeRegisterOptimizer> { self.register_optimizer }

    #[inline]
    pub unsafe fn set_statement_position(&self, stmt: Ptr<Statement>, is_breakable: bool) {
        self.set_statement_position_i32(stmt.position(), is_breakable);
    }

    #[inline]
    pub unsafe fn maybe_pop_source_position(&self, scope_start: i32) -> optional_3<BytecodeSourceInfo> {
        if !self.latest_source_info.is_valid() || self.latest_source_info.source_position() < scope_start {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let mut source_info = self.latest_source_info;
        self.latest_source_info.set_invalid();
        optional_3::from_value_4(source_info.p())
    }

    #[inline]
    pub unsafe fn push_source_position(&self, source_info: Ptr<BytecodeSourceInfo>) {
        rt::dcheck!(!self.latest_source_info.is_valid());
        self.m().latest_source_info = *source_info;
    }

    #[inline]
    pub unsafe fn set_statement_position_i32(&self, position: i32, is_breakable: bool) {
        if position == NO_SOURCE_POSITION {
            return;
        }
        self.latest_source_info.make_statement_position(position, is_breakable);
    }

    #[inline]
    pub unsafe fn set_expression_position(&self, expr: Ptr<Expression>) {
        self.set_expression_position_i32(expr.position());
    }

    #[inline]
    pub unsafe fn set_expression_position_i32(&self, position: i32) {
        if position == NO_SOURCE_POSITION {
            return;
        }
        if !self.latest_source_info.is_statement() {
            // Ensure the current expression position is overwritten with the
            // latest value.
            self.latest_source_info.make_expression_position(position);
        }
    }

    #[inline]
    pub unsafe fn set_expression_as_statement_position(&self, mut expr: Ptr<Expression>, is_breakable: bool) {
        // A binary comma expression is positioned at its right operand, which the
        // parser uses as the end of the preceding arrow function parameter's
        // initializer. As a statement, it starts at its leftmost operand instead,
        // which can also be nested in the first operand of an n-ary one.
        loop {
            if expr.is_binary_operation() && matches!(expr.as_binary_operation().op(), TokenValue::Comma) {
                expr = expr.as_binary_operation().left();
            } else if expr.is_nary_operation() && matches!(expr.as_nary_operation().op(), TokenValue::Comma) {
                expr = expr.as_nary_operation().first();
            } else {
                break;
            }
        }
        self.set_statement_position_i32(expr.position(), is_breakable);
    }

    #[inline]
    pub unsafe fn remainder_of_block_is_dead(&self) -> bool { self.bytecode_array_writer.remainder_of_block_is_dead() }

    #[inline]
    pub unsafe fn current_bytecode_size(&self) -> usize { self.bytecode_array_writer.current_bytecode_size() }

    /// Accessors
    #[inline]
    pub unsafe fn register_allocator_mut(&self) -> Ptr<BytecodeRegisterAllocator> { self.register_allocator.p() }

    #[inline]
    pub unsafe fn register_allocator(&self) -> Ptr<BytecodeRegisterAllocator> { self.register_allocator.p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn constant_array_builder(&self) -> Ptr<ConstantArrayBuilder> { self.constant_array_builder.p() }

    #[inline]
    pub unsafe fn handler_table_builder(&self) -> Ptr<HandlerTableBuilder> { self.handler_table_builder.p() }
}

impl rt::Destroy for BytecodeArrayBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayBuilder) { BytecodeArrayBuilder::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowTrackingScope {
    pub builder: Ptr<BytecodeArrayBuilder>,
    pub start_count: i32,
}

impl ThrowTrackingScope {
    #[inline]
    pub unsafe fn new(builder: Ptr<BytecodeArrayBuilder>) -> Self {
        Self { builder, start_count: builder.potentially_throwing_bytecode_count() }
    }

    #[inline]
    pub unsafe fn has_emitted_throwing_bytecode(self) -> bool {
        self.builder.potentially_throwing_bytecode_count() > self.start_count
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTransferWriter {
    pub base: BytecodeRegisterOptimizerBytecodeWriter,
    pub builder: Ptr<BytecodeArrayBuilder>,
}

rt::derives!(RegisterTransferWriter, base: BytecodeRegisterOptimizerBytecodeWriter);

impl RegisterTransferWriter {
    #[inline]
    pub unsafe fn new(builder: Ptr<BytecodeArrayBuilder>) -> Self {
        let mut this = Self { base: BytecodeRegisterOptimizerBytecodeWriter::new(), builder };
        this.vptr = Ptr::new(rt::table!(REGISTER_TRANSFER_WRITER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeRegisterOptimizerBytecodeWriter::destroy(self); }

    #[inline]
    pub unsafe fn emit_ldar(&self, input: Register) { self.builder.output_ldar_raw(input); }

    #[inline]
    pub unsafe fn emit_star(&self, output: Register) { self.builder.output_star_raw(output); }

    #[inline]
    pub unsafe fn emit_mov(&self, input: Register, output: Register) { self.builder.output_mov_raw(input, output); }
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<RegisterTransferWriter>());
            },
            emit_ldar: |p0, p1| unsafe { (*p0).emit_ldar(rt::same_bytes(p1)) },
            emit_star: |p0, p1| unsafe { (*p0).emit_star(rt::same_bytes(p1)) },
            emit_mov: |p0, p1, p2| unsafe { (*p0).emit_mov(rt::same_bytes(p1), rt::same_bytes(p2)) },
        },
    },));

impl BytecodeArrayBuilder {
    pub unsafe fn construct_with_zone(
        &self,
        zone: Ptr<Zone>,
        parameter_count: i32,
        locals_count: i32,
        feedback_vector_spec: Ptr<FeedbackVectorSpec>,
        source_position_mode: RecordingMode,
    ) {
        self.m().zone = zone;
        self.m().feedback_vector_spec = feedback_vector_spec;
        self.m().bytecode_generated = false;
        self.constant_array_builder.construct(zone);
        self.handler_table_builder.construct(zone);
        self.m().parameter_count = checked_cast(parameter_count);
        self.m().max_arguments = 0;
        self.m().local_register_count = locals_count;
        self.m().register_allocator = BytecodeRegisterAllocator::new(self.fixed_register_count());
        self.bytecode_array_writer.construct(zone, self.constant_array_builder.p(), source_position_mode);
        self.m().register_optimizer = Ptr::null();
        self.m().latest_source_info = BytecodeSourceInfo::new();
        self.m().deferred_source_info = BytecodeSourceInfo::new();
        self.m().potentially_throwing_bytecode_count = 0;
        rt::dcheck!(self.parameter_count as i32 >= kJSArgcReceiverSlots);
        rt::dcheck!(self.parameter_count <= u16::MAX);
        rt::dcheck!(self.local_register_count >= 0);
        if V8_FLAGS.ignition_reo.to_value() {
            self.m().register_optimizer = zone.make_bytecode_register_optimizer(
                zone,
                self.register_allocator.p(),
                self.fixed_register_count(),
                parameter_count,
                zone.make(RegisterTransferWriter::new(self.p())).cast(),
            );
        }
    }

    pub unsafe fn parameter(&self, parameter_index: i32) -> Register {
        rt::dcheck!(parameter_index >= 0);
        // The parameter indices are shifted by 1 (receiver is the
        // first entry).
        Register::from_parameter_index(parameter_index.wrapping_add(1))
    }

    pub unsafe fn receiver(&self) -> Register { Register::from_parameter_index(0) }

    // DCHECK_LT(index, locals_count());
    pub unsafe fn local(&self, index: i32) -> Register { Register::new(index) }

    pub unsafe fn to_bytecode_array<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>) -> Handle_2<BytecodeArray>
    where
        HandlerTableBuilder: ToHandlerTable<IsolateT>,
        BytecodeArrayWriter: ToBytecodeArray<IsolateT>,
    {
        // DCHECK(remainder_of_block_is_dead());
        // DCHECK(!bytecode_generated);
        self.m().bytecode_generated = true;
        let mut register_count = self.total_register_count();
        if !self.register_optimizer.is_null() {
            self.register_optimizer.flush();
            register_count = self.register_optimizer.maxiumum_register_index().wrapping_add(1);
        }
        let handler_table =
            <HandlerTableBuilder as ToHandlerTable<IsolateT>>::to_handler_table(&self.handler_table_builder(), isolate);
        <BytecodeArrayWriter as ToBytecodeArray<IsolateT>>::to_bytecode_array(
            &self.bytecode_array_writer,
            isolate,
            register_count,
            self.parameter_count(),
            self.max_arguments(),
            handler_table,
        )
    }

    // DCHECK(remainder_of_block_is_dead());
    pub unsafe fn to_source_position_table<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
    ) -> DirectHandle<TrustedByteArray>
    where
        BytecodeArrayWriter: ToSourcePositionTable<IsolateT>,
    {
        <BytecodeArrayWriter as ToSourcePositionTable<IsolateT>>::to_source_position_table(
            &self.bytecode_array_writer,
            isolate,
        )
    }

    pub unsafe fn prepare_to_output_bytecode<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8>(&self) {
        if !self.register_optimizer.is_null() {
            self.register_optimizer.prepare_for_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        }
    }
}

pub trait ToBytecodeArray<IsolateT>: Sized {
    unsafe fn to_bytecode_array(
        &self,
        isolate: Ptr<IsolateT>,
        register_count: i32,
        parameter_count: u16,
        max_arguments: u16,
        handler_table: DirectHandle<TrustedByteArray>,
    ) -> Handle_2<BytecodeArray>;
}

pub trait ToHandlerTable<IsolateT>: Sized {
    unsafe fn to_handler_table(&self, isolate: Ptr<IsolateT>) -> DirectHandle<TrustedByteArray>;
}

pub trait ToSourcePositionTable<IsolateT>: Sized {
    unsafe fn to_source_position_table(&self, isolate: Ptr<IsolateT>) -> DirectHandle<TrustedByteArray>;
}

impl BytecodeArrayBuilder {
    /// Returns the current source position for the given |bytecode|.
    #[inline(always)]
    pub unsafe fn current_source_position(&self, ret: Ptr<BytecodeSourceInfo>, bytecode: Bytecode) {
        *ret.m() = BytecodeSourceInfo::new();
        if self.latest_source_info.is_valid() {
            // Statement positions need to be emitted immediately.  Expression
            // positions can be pushed back until a bytecode is found that can
            // throw (if expression position filtering is turned on). We only
            // invalidate the existing source position information if it is used.
            if self.latest_source_info.is_statement()
                || !V8_FLAGS.ignition_filter_expression_positions.to_value()
                || !Bytecodes::is_without_external_side_effects(bytecode)
                || Bytecodes::is_jump_if_to_boolean(bytecode)
            {
                *ret.m() = self.latest_source_info;
                self.latest_source_info.set_invalid();
            }
        }
    }

    /// Sets a deferred source info which should be emitted before any future
    /// source info (either attached to a following bytecode or as a nop).
    pub unsafe fn set_deferred_source_info(&self, source_info: Ptr<BytecodeSourceInfo>) {
        if !source_info.is_valid() {
            return;
        }
        self.m().deferred_source_info = *source_info;
    }

    /// Either attach deferred source info to node, or emit it as a nop bytecode
    /// if node already have valid source info.
    pub unsafe fn attach_or_emit_deferred_source_info(&self, node: Ptr<BytecodeNode>) {
        if !self.deferred_source_info.is_valid() {
            return;
        }
        if !node.source_info().is_valid() {
            node.set_source_info(Ptr::to(&mut { self.deferred_source_info }));
        } else if self.deferred_source_info.is_statement() && node.source_info().is_expression() {
            let source_position = *node.source_info();
            source_position.make_statement_position(source_position.source_position(), true);
            node.set_source_info(Ptr::to(&mut { source_position }));
        }
        self.deferred_source_info.set_invalid();
    }

    pub unsafe fn attach_or_emit_deferred_source_info_raw(p0: *mut Self, p1: *mut BytecodeNode) {
        (*p0).attach_or_emit_deferred_source_info(Ptr::new(p1))
    }

    /// All bytecodes but jumps and switches come through here. What C++ does in eight functions, in their order.
    #[inline(never)]
    pub unsafe fn write(this: *mut Self, node: *mut BytecodeNode) {
        let bytecode = (*node).bytecode;
        #[cfg(DEBUG)]
        compare_with_cpp(bytecode);
        let facts = FACTS[bytecode as usize];
        if (*this).deferred_source_info.position_type != BytecodeSourceInfoPositionType::None {
            Self::attach_or_emit_deferred_source_info_raw(this, node);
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
        if has_position && !SourcePositionTableBuilder::omit_raw(&raw const (*writer).source_position_table_builder) {
            BytecodeArrayWriter::update_source_position_table_raw(writer, node);
        }
        BytecodeArrayWriter::emit_bytecode(writer, node);
    }

    pub unsafe fn write_jump(&self, node: Ptr<BytecodeNode>, label: Ptr<BytecodeLabel>) {
        self.attach_or_emit_deferred_source_info(node);
        rt::dcheck!(Bytecodes::is_without_external_side_effects(node.bytecode()));
        self.bytecode_array_writer.write_jump(node, label);
    }

    pub unsafe fn write_jump_loop(&self, node: Ptr<BytecodeNode>, loop_header: Ptr<BytecodeLoopHeader>) {
        self.attach_or_emit_deferred_source_info(node);
        // JumpLoop can throw due to interrupt checks (stack overflow, termination).
        self.m().potentially_throwing_bytecode_count = self.potentially_throwing_bytecode_count.wrapping_add(1);
        self.bytecode_array_writer.write_jump_loop(node, loop_header);
    }

    pub unsafe fn write_switch(&self, node: Ptr<BytecodeNode>, jump_table: Ptr<BytecodeJumpTable>) {
        self.attach_or_emit_deferred_source_info(node);
        rt::dcheck!(Bytecodes::is_without_external_side_effects(node.bytecode()));
        self.bytecode_array_writer.write_switch(node, jump_table);
    }

    /// Outputs raw register transfer bytecodes without going through the register
    /// optimizer.
    pub unsafe fn output_ldar_raw(&self, reg: Register) {
        let operand = reg.to_operand() as u32;
        let mut node = BytecodeNode::ldar(Ptr::to(&mut BytecodeSourceInfo::new()), operand);
        Self::write(self.p().raw(), node.p().raw());
    }

    pub unsafe fn output_star_raw(&self, reg: Register) {
        let operand = reg.to_operand() as u32;
        let short_code = reg.try_to_short_star();
        let mut node: BytecodeNode = if short_code.to_bool() {
            BytecodeNode::new(*short_code.deref_mut(), Ptr::to(&mut BytecodeSourceInfo::new()))
        } else {
            BytecodeNode::star(Ptr::to(&mut BytecodeSourceInfo::new()), operand)
        };
        Self::write(self.p().raw(), node.p().raw());
    }

    pub unsafe fn output_mov_raw(&self, src: Register, dest: Register) {
        let operand0 = src.to_operand() as u32;
        let operand1 = dest.to_operand() as u32;
        let mut node = BytecodeNode::mov(Ptr::to(&mut BytecodeSourceInfo::new()), operand0, operand1);
        Self::write(self.p().raw(), node.p().raw());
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
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, value: usize) -> u32 { value as u32 }

    #[inline(always)]
    // DCHECK_GE(value, 0);
    pub unsafe fn convert_i32(builder: Ptr<BytecodeArrayBuilder>, value: i32) -> u32 {
        Self::convert(builder, value as usize)
    }
}

impl<const TYPE_INFO: u8> Convert<usize> for UnsignedOperandHelper<TYPE_INFO> {
    #[inline(always)]
    unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, value: usize) -> u32 {
        UnsignedOperandHelper::<TYPE_INFO>::convert(builder, value)
    }
}

impl<const TYPE_INFO: u8> Convert<i32> for UnsignedOperandHelper<TYPE_INFO> {
    #[inline(always)]
    unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, value: i32) -> u32 {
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
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, value: i32) -> u32 { value as u32 }
}

rt::forward!(OperandHelperImm as Convert<i32>: convert(builder: Ptr<BytecodeArrayBuilder>, value: i32) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperReg {
    pub _empty: u8,
}

impl OperandHelperReg {
    #[inline(always)]
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg: Register) -> u32 {
        builder.get_input_register_operand(reg)
    }
}

rt::forward!(OperandHelperReg as Convert<Register>: convert(builder: Ptr<BytecodeArrayBuilder>, reg: Register) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegList {
    pub _empty: u8,
}

impl OperandHelperRegList {
    #[inline(always)]
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 {
        builder.get_input_register_list_operand(reg_list)
    }
}

rt::forward!(OperandHelperRegList as Convert<RegisterList>: convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegPair {
    pub _empty: u8,
}

impl OperandHelperRegPair {
    #[inline(always)]
    // DCHECK_EQ(reg_list.register_count(), 2);
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 {
        builder.get_input_register_list_operand(reg_list)
    }
}

rt::forward!(OperandHelperRegPair as Convert<RegisterList>: convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOut {
    pub _empty: u8,
}

impl OperandHelperRegOut {
    #[inline(always)]
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg: Register) -> u32 {
        builder.get_output_register_operand(reg)
    }
}

rt::forward!(OperandHelperRegOut as Convert<Register>: convert(builder: Ptr<BytecodeArrayBuilder>, reg: Register) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOutList {
    pub _empty: u8,
}

impl OperandHelperRegOutList {
    #[inline(always)]
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 {
        builder.get_output_register_list_operand(reg_list)
    }
}

rt::forward!(OperandHelperRegOutList as Convert<RegisterList>: convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOutPair {
    pub _empty: u8,
}

impl OperandHelperRegOutPair {
    #[inline(always)]
    // DCHECK_EQ(2, reg_list.register_count());
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 {
        builder.get_output_register_list_operand(reg_list)
    }
}

rt::forward!(OperandHelperRegOutPair as Convert<RegisterList>: convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegOutTriple {
    pub _empty: u8,
}

impl OperandHelperRegOutTriple {
    #[inline(always)]
    // DCHECK_EQ(3, reg_list.register_count());
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 {
        builder.get_output_register_list_operand(reg_list)
    }
}

rt::forward!(OperandHelperRegOutTriple as Convert<RegisterList>: convert(builder: Ptr<BytecodeArrayBuilder>, reg_list: RegisterList) -> u32 = Self::convert);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandHelperRegInOut {
    pub _empty: u8,
}

impl OperandHelperRegInOut {
    #[inline(always)]
    pub unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, reg: Register) -> u32 {
        builder.get_input_output_register_operand(reg)
    }
}

rt::forward!(OperandHelperRegInOut as Convert<Register>: convert(builder: Ptr<BytecodeArrayBuilder>, reg: Register) -> u32 = Self::convert);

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
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Operands0,
    ) -> BytecodeNode
    where
        T: Convert<Operands0>,
    {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create_with_operand0::<BYTECODE, OPERAND_TYPES0>(
            t.p(),
            <T as Convert<Operands0>>::convert(builder, operands),
        )
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES0: u8, const OPERAND_TYPES1: u8>
    BytecodeNodeBuilder2<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES0, OPERAND_TYPES1>
{
    #[inline(always)]
    pub unsafe fn make<Operands0: Copy, Operands1: Copy, T: Copy, U: Copy>(
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Operands0,
        operands_2: Operands1,
    ) -> BytecodeNode
    where
        T: Convert<Operands0>,
        U: Convert<Operands1>,
    {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create_with_operand0_and_operand1::<BYTECODE, OPERAND_TYPES0, OPERAND_TYPES1>(
            t.p(),
            <T as Convert<Operands0>>::convert(builder, operands),
            <U as Convert<Operands1>>::convert(builder, operands_2),
        )
    }
}

impl BytecodeNodeBuilderAddStringConstantInternalize {
    #[inline(always)]
    pub unsafe fn make_register(
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) -> BytecodeNode {
        builder.prepare_to_output_bytecode::<{ Bytecode::Add_StringConstant_Internalize as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::Add_StringConstant_Internalize));
        BytecodeNode::create_with_operand0_and_operand1_and_operand2::<
            { Bytecode::Add_StringConstant_Internalize as u8 },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
            { OperandType::Flag8 as u8 },
        >(
            t.p(),
            OperandHelperReg::convert(builder, operands),
            UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(builder, operands_2),
            UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                builder,
                operands_3 as i32,
            ),
        )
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
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Register,
        operands_2: Operands1,
        operands_3: Operands2,
        operands_4: i32,
    ) -> BytecodeNode
    where
        T: Convert<Operands1>,
        U: Convert<Operands2>,
    {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3::<
            BYTECODE,
            { OperandType::Reg as u8 },
            OPERAND_TYPES1,
            OPERAND_TYPES2,
            OPERAND_TYPES3,
        >(
            t.p(),
            OperandHelperReg::convert(builder, operands),
            <T as Convert<Operands1>>::convert(builder, operands_2),
            <U as Convert<Operands2>>::convert(builder, operands_3),
            UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(builder, operands_4),
        )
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
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Operands0,
        operands_2: Operands1,
        operands_3: Operands2,
    ) -> BytecodeNode
    where
        T: Convert<Operands0>,
        U: Convert<Operands1>,
        V: Convert<Operands2>,
    {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create_with_operand0_and_operand1_and_operand2::<
            BYTECODE,
            OPERAND_TYPES0,
            OPERAND_TYPES1,
            OPERAND_TYPES2,
        >(
            t.p(),
            <T as Convert<Operands0>>::convert(builder, operands),
            <U as Convert<Operands1>>::convert(builder, operands_2),
            <V as Convert<Operands2>>::convert(builder, operands_3),
        )
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8, const OPERAND_TYPES1: u8, const OPERAND_TYPES2: u8>
    BytecodeNodeBuilderReg<BYTECODE, IMPLICIT_REGISTER_USE, OPERAND_TYPES1, OPERAND_TYPES2>
{
    #[inline(always)]
    pub unsafe fn make<Operands1: Copy, T: Copy>(
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Register,
        operands_2: Operands1,
        operands_3: Operands1,
        operands_4: Register,
        operands_5: i32,
    ) -> BytecodeNode
    where
        T: Convert<Operands1>,
    {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3_and_operand4::<
            BYTECODE,
            OPERAND_TYPES1,
            OPERAND_TYPES2,
        >(
            t.p(),
            OperandHelperReg::convert(builder, operands),
            <T as Convert<Operands1>>::convert(builder, operands_2),
            <T as Convert<Operands1>>::convert(builder, operands_3),
            OperandHelperReg::convert(builder, operands_4),
            UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(builder, operands_5),
        )
    }
}

impl BytecodeNodeBuilderCallRuntimeForPair {
    #[inline(always)]
    pub unsafe fn make_register_list(
        builder: Ptr<BytecodeArrayBuilder>,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) -> BytecodeNode {
        builder.prepare_to_output_bytecode::<{ Bytecode::CallRuntimeForPair as u8 }, { implicit_register_use::CLOBBER_ACCUMULATOR }>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::CallRuntimeForPair));
        BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3::<
            { Bytecode::CallRuntimeForPair as u8 },
            { OperandType::RuntimeId as u8 },
            { OperandType::RegList as u8 },
            { OperandType::RegCount as u8 },
            { OperandType::RegOutPair as u8 },
        >(
            t.p(),
            UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedShort as u8 }>::convert_i32(
                builder,
                operands as i32,
            ),
            OperandHelperRegList::convert(builder, operands_2),
            UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(builder, operands_3),
            OperandHelperRegOutPair::convert(builder, operands_4),
        )
    }
}

impl<const BYTECODE: u8, const IMPLICIT_REGISTER_USE: u8> BytecodeNodeBuilder0<BYTECODE, IMPLICIT_REGISTER_USE> {
    #[inline(always)]
    pub unsafe fn make(builder: Ptr<BytecodeArrayBuilder>) -> BytecodeNode {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create::<BYTECODE>(t.p())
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
        builder: Ptr<BytecodeArrayBuilder>,
        operands: Register,
        operands_2: Register,
        operands_3: Flags<T, i32>,
        operands_4: i32,
    ) -> BytecodeNode {
        builder.prepare_to_output_bytecode::<BYTECODE, IMPLICIT_REGISTER_USE>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::from_raw(BYTECODE)));
        BytecodeNode::create_with_operand0_and_operand1_and_operand2_and_operand3::<
            BYTECODE,
            { OperandType::Reg as u8 },
            { OperandType::Reg as u8 },
            { OperandType::Flag8 as u8 },
            { OperandType::FeedbackSlot as u8 },
        >(
            t.p(),
            OperandHelperReg::convert(builder, operands),
            OperandHelperReg::convert(builder, operands_2),
            UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                builder,
                operands_3.to_mask_type(),
            ),
            UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert_i32(builder, operands_4),
        )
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
    pub unsafe fn make_usize(builder: Ptr<BytecodeArrayBuilder>, operands: usize, operands_2: u8) -> BytecodeNode {
        builder.prepare_to_output_bytecode::<{ Bytecode::StaLookupSlot as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::StaLookupSlot));
        BytecodeNode::create_with_operand0_and_operand1::<
            { Bytecode::StaLookupSlot as u8 },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::Flag8 as u8 },
        >(
            t.p(),
            UnsignedOperandHelper::<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>::convert(builder, operands),
            UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                builder,
                operands_2 as i32,
            ),
        )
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
    pub unsafe fn make_u8(builder: Ptr<BytecodeArrayBuilder>, operands: u8) -> BytecodeNode {
        builder.prepare_to_output_bytecode::<{ Bytecode::TestTypeOf as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>();
        // The "OperandHelper<operand_types>::Convert(builder, operands)..." will
        // expand both the OperandType... and Operands... parameter packs e.g. for:
        //   BytecodeNodeBuilder<OperandType::Reg, OperandType::Imm>::Make<
        //       Register, int>(..., Register reg, int immediate)
        // the code will expand into:
        //    OperandHelper<OperandType::Reg>::Convert(builder, reg),
        //    OperandHelper<OperandType::Imm>::Convert(builder, immediate),
        rt::local!(BytecodeSourceInfo, mut t = builder.current_source_position(Bytecode::TestTypeOf));
        BytecodeNode::create_with_operand0::<{ Bytecode::TestTypeOf as u8 }, { OperandType::Flag8 as u8 }>(
            t.p(),
            UnsignedOperandHelper::<{ OperandTypeInfo::FixedUnsignedByte as u8 }>::convert_i32(
                builder,
                operands as i32,
            ),
        )
    }
}

pub trait Convert<T>: Sized {
    unsafe fn convert(builder: Ptr<BytecodeArrayBuilder>, value: T) -> u32;
}

impl BytecodeArrayBuilder {
    #[inline(always)]
    pub unsafe fn create_abort_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Abort as u8 },
            { implicit_register_use::NONE },
            { OperandType::AbortReason as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_add_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Add as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_add_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::AddSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_add_string_constant_internalize_node(
        &self,
        operands: Register,
        operands_2: i32,
        operands_3: u8,
    ) -> BytecodeNode {
        BytecodeNodeBuilderAddStringConstantInternalize::make_register(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_array_destructure_node(&self, operands: RegisterList, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ArrayDestructure as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::RegOutList as u8 },
            { OperandType::RegCount as u8 },
        >::make::<_, _, OperandHelperRegOutList, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_and_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseAnd as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_and_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseAndSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_not_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::BitwiseNot as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_or_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseOr as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_or_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseOrSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_xor_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseXor as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_bitwise_xor_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::BitwiseXorSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_any_receiver_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_js_runtime_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_property0_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_property1_node(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallProperty1::make::<_, _, OperandHelperReg, OperandHelperReg>(
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_property2_node(
        &self,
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
        >::make::<_, OperandHelperReg>(self.p(), operands, operands_2, operands_3, operands_4, operands_5)
    }

    #[inline(always)]
    pub unsafe fn create_call_property_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_runtime_for_pair_node(
        &self,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallRuntimeForPair::make_register_list(
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_runtime_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver0_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CallUndefinedReceiver0 as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver1_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver2_node(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderCallUndefinedReceiver2::make::<_, _, OperandHelperReg, OperandHelperReg>(
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_call_undefined_receiver_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_call_with_spread_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_clone_object_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_construct_forward_all_args_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ConstructForwardAllArgs as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_construct_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_construct_with_spread_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_create_array_from_iterable_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<
            { Bytecode::CreateArrayFromIterable as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
        >::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_create_array_literal_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_block_context_node(&self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::CreateBlockContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_create_catch_context_node(&self, operands: Register, operands_2: usize) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateCatchContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_create_closure_node(&self, operands: usize, operands_2: i32, operands_3: i32) -> BytecodeNode {
        BytecodeNodeBuilderCreateClosure::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>,
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_empty_array_literal_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::CreateEmptyArrayLiteral as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_create_empty_object_literal_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateEmptyObjectLiteral as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_create_eval_context_node(&self, operands: usize, operands_2: i32) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_create_function_context_node(&self, operands: usize, operands_2: i32) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_create_function_context_with_cells_node(
        &self,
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_create_mapped_arguments_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateMappedArguments as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_create_object_literal_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_regexp_literal_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_create_rest_parameter_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateRestParameter as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_create_unmapped_arguments_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::CreateUnmappedArguments as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_create_with_context_node(&self, operands: Register, operands_2: usize) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::CreateWithContext as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_debugger_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::Debugger as u8 }, { implicit_register_use::CLOBBER_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_dec_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Dec as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_define_keyed_own_property_in_literal_node(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyInLiteralFlags,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderDefineKeyedOwnPropertyInLiteral::make_register(
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_define_keyed_own_property_node(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyFlags,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderDefineKeyedOwnProperty::make_register(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_define_named_own_property_in_literal_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_define_named_own_property_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_delete_property_sloppy_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::DeletePropertySloppy as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_delete_property_strict_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::DeletePropertyStrict as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_div_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Div as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_div_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::DivSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_exp_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Exp as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_exp_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ExpSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_find_non_default_constructor_or_construct_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_for_in_enumerate_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ForInEnumerate as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_for_in_next_node(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderForInNext::make::<_, _, OperandHelperReg, OperandHelperRegPair>(
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_for_in_prepare_node(&self, operands: RegisterList, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ForInPrepare as u8 },
            { implicit_register_use::READ_AND_CLOBBER_ACCUMULATOR },
            { OperandType::RegOutTriple as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperRegOutTriple, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_for_in_step_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ForInStep as u8 },
            { implicit_register_use::NONE },
            { OperandType::RegInOut as u8 },
        >::make::<_, OperandHelperRegInOut>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_for_of_next_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_enumerated_keyed_property_node(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) -> BytecodeNode {
        BytecodeNodeBuilderGetEnumeratedKeyedProperty::make::<_, _, OperandHelperReg, OperandHelperReg>(
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
        )
    }

    #[inline(always)]
    pub unsafe fn create_get_iterator_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_keyed_property_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::GetKeyedProperty as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_get_named_property_from_super_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_named_property_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_get_private_field_node(
        &self,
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
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
            operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn create_get_super_constructor_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::GetSuperConstructor as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::RegOut as u8 },
        >::make::<_, OperandHelperRegOut>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_get_template_object_node(&self, operands: usize, operands_2: i32) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_inc_block_counter_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::IncBlockCounter as u8 },
            { implicit_register_use::NONE },
            { OperandType::CoverageSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_inc_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Inc as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_invoke_intrinsic_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_false_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfFalse as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_for_in_done_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_js_receiver_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfJSReceiver as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_not_null_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfNotNull as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_not_undefined_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfNotUndefined as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_null_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfNull as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_to_boolean_false_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfToBooleanFalse as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_to_boolean_true_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfToBooleanTrue as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_true_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfTrue as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_undefined_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfUndefined as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_if_undefined_or_null_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::JumpIfUndefinedOrNull as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::UImm as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_jump_loop_node(&self, operands: i32, operands_2: i32, operands_3: i32) -> BytecodeNode {
        BytecodeNodeBuilderJumpLoop::make::<
            _,
            _,
            _,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
            OperandHelperImm,
            UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>,
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_jump_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<{ Bytecode::Jump as u8 }, { implicit_register_use::NONE }, { OperandType::UImm as u8 }>::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_constant_node(&self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaConstant as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_context_slot_no_cell_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_context_slot_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_current_context_slot_no_cell_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaCurrentContextSlotNoCell as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_current_context_slot_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaCurrentContextSlot as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_false_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaFalse as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_global_inside_typeof_node(&self, operands: usize, operands_2: i32) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_lda_global_node(&self, operands: usize, operands_2: i32) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_lda_immutable_context_slot_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_immutable_current_context_slot_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaImmutableCurrentContextSlot as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_inside_typeof_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_no_cell_inside_typeof_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_no_cell_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_context_slot_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_global_slot_inside_typeof_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_global_slot_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_slot_inside_typeof_node(&self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaLookupSlotInsideTypeof as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_lookup_slot_node(&self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaLookupSlot as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_module_variable_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::LdaModuleVariable as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::UImm as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_null_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaNull as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_smi_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::LdaSmi as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
        >::make::<_, OperandHelperImm>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_lda_tdz_hole_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaTdzHole as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_the_hole_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaTheHole as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_true_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaTrue as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_undefined_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaUndefined as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_lda_zero_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LdaZero as u8 }, { implicit_register_use::WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_ldar_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Ldar as u8 },
            { implicit_register_use::WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_logical_not_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::LogicalNot as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_mod_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Mod as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mod_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ModSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mov_node(&self, operands: Register, operands_2: Register) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Mov as u8 },
            { implicit_register_use::NONE },
            { OperandType::Reg as u8 },
            { OperandType::RegOut as u8 },
        >::make::<_, _, OperandHelperReg, OperandHelperRegOut>(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_mul_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Mul as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_mul_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::MulSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_negate_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::Negate as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_pop_context_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::PopContext as u8 },
            { implicit_register_use::NONE },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_push_context_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::PushContext as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::RegOut as u8 },
        >::make::<_, OperandHelperRegOut>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_re_throw_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ReThrow as u8 }, { implicit_register_use::READ_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_resume_generator_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_return_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::Return as u8 }, { implicit_register_use::READ_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_set_keyed_property_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_set_named_property_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_set_pending_message_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::SetPendingMessage as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_set_private_field_node(
        &self,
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
            self.p(),
            operands,
            operands_2,
            operands_3,
            operands_4,
            operands_5,
        )
    }

    #[inline(always)]
    pub unsafe fn create_set_prototype_properties_node(&self, operands: usize, operands_2: usize) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_shift_left_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftLeft as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_left_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftLeftSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_logical_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRightLogical as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_logical_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRightLogicalSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRight as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_shift_right_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::ShiftRightSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_sta_context_slot_no_cell_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_sta_context_slot_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_sta_current_context_slot_no_cell_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::StaCurrentContextSlotNoCell as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_sta_current_context_slot_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::StaCurrentContextSlot as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::ContextSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_sta_global_node(&self, operands: usize, operands_2: i32) -> BytecodeNode {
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
        >(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_sta_in_array_literal_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_sta_lookup_slot_node(&self, operands: usize, operands_2: u8) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::StaLookupSlot as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
            { OperandType::Flag8 as u8 },
        >::make_usize(self.p(), operands, operands_2)
    }

    #[inline(always)]
    pub unsafe fn create_sta_module_variable_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::StaModuleVariable as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::UImm as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_sub_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::Sub as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_sub_smi_node(&self, operands: i32, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::SubSmi as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Imm as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperImm, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_suspend_generator_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3, operands_4)
    }

    #[inline(always)]
    pub unsafe fn create_switch_on_generator_state_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_switch_on_smi_no_feedback_node(
        &self,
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
        >(self.p(), operands, operands_2, operands_3)
    }

    #[inline(always)]
    pub unsafe fn create_test_equal_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_equal_strict_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestEqualStrict as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_greater_than_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestGreaterThan as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_greater_than_or_equal_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestGreaterThanOrEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_in_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestIn as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_instance_of_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestInstanceOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_less_than_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestLessThan as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_less_than_or_equal_node(&self, operands: Register, operands_2: i32) -> BytecodeNode {
        BytecodeNodeBuilder2::<
            { Bytecode::TestLessThanOrEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
            { OperandType::EmbeddedFeedback as u8 },
        >::make::<_, _, OperandHelperReg, UnsignedOperandHelper<{ OperandTypeInfo::FixedUnsignedByte as u8 }>>(
            self.p(),
            operands,
            operands_2,
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_null_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::TestNull as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_test_reference_equal_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::TestReferenceEqual as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_test_type_of_node(&self, operands: u8) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::TestTypeOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::Flag8 as u8 },
        >::make_u8(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_test_undefined_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::TestUndefined as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_test_undetectable_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::TestUndetectable as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_throw_if_not_super_constructor_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ThrowIfNotSuperConstructor as u8 },
            { implicit_register_use::NONE },
            { OperandType::Reg as u8 },
        >::make::<_, OperandHelperReg>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_throw_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::Throw as u8 }, { implicit_register_use::READ_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_throw_reference_error_if_tdz_hole_node(&self, operands: usize) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ThrowReferenceErrorIfTdzHole as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::ConstantPoolIndex as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_throw_super_already_called_if_not_tdz_hole_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<
            { Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_throw_super_not_called_if_tdz_hole_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<
            { Bytecode::ThrowSuperNotCalledIfTdzHole as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
        >::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_to_boolean_logical_not_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToBooleanLogicalNot as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(self.p())
    }

    #[inline(always)]
    pub unsafe fn create_to_boolean_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToBoolean as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_to_name_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToName as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_to_number_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ToNumber as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_to_numeric_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ToNumeric as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_to_object_node(&self, operands: Register) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::ToObject as u8 },
            { implicit_register_use::READ_ACCUMULATOR },
            { OperandType::RegOut as u8 },
        >::make::<_, OperandHelperRegOut>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn create_to_string_node(&self) -> BytecodeNode {
        BytecodeNodeBuilder0::<{ Bytecode::ToString as u8 }, { implicit_register_use::READ_WRITE_ACCUMULATOR }>::make(
            self.p(),
        )
    }

    #[inline(always)]
    pub unsafe fn create_type_of_node(&self, operands: i32) -> BytecodeNode {
        BytecodeNodeBuilder1::<
            { Bytecode::TypeOf as u8 },
            { implicit_register_use::READ_WRITE_ACCUMULATOR },
            { OperandType::FeedbackSlot as u8 },
        >::make::<_, UnsignedOperandHelper<{ OperandTypeInfo::ScalableUnsignedByte as u8 }>>(self.p(), operands)
    }

    #[inline(always)]
    pub unsafe fn output_abort(&self, operands: i32) {
        let mut node = self.create_abort_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_add(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_add_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_add_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_add_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_add_string_constant_internalize(&self, operands: Register, operands_2: i32, operands_3: u8) {
        let mut node = self.create_add_string_constant_internalize_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_array_destructure(&self, operands: RegisterList, operands_2: i32) {
        let mut node = self.create_array_destructure_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_and(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_bitwise_and_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_and_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_bitwise_and_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_not(&self, operands: i32) {
        let mut node = self.create_bitwise_not_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_or(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_bitwise_or_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_or_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_bitwise_or_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_xor(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_bitwise_xor_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_bitwise_xor_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_bitwise_xor_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_any_receiver(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_call_any_receiver_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_js_runtime(&self, operands: i32, operands_2: RegisterList, operands_3: i32) {
        let mut node = self.create_call_js_runtime_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_property0(&self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = self.create_call_property0_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_property1(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = self.create_call_property1_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_property2(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node = self.create_call_property2_node(operands, operands_2, operands_3, operands_4, operands_5);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_property(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_call_property_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_runtime(&self, operands: i32, operands_2: RegisterList, operands_3: i32) {
        let mut node = self.create_call_runtime_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_runtime_for_pair(
        &self,
        operands: u16,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: RegisterList,
    ) {
        let mut node = self.create_call_runtime_for_pair_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver0(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_call_undefined_receiver0_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver1(&self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = self.create_call_undefined_receiver1_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver2(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = self.create_call_undefined_receiver2_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_undefined_receiver(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_call_undefined_receiver_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_call_with_spread(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_call_with_spread_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_clone_object(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_clone_object_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_construct(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_construct_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_construct_forward_all_args(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_construct_forward_all_args_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_construct_with_spread(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_construct_with_spread_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_array_from_iterable(&self) {
        let mut node = self.create_create_array_from_iterable_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_array_literal(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_create_array_literal_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_block_context(&self, operands: usize) {
        let mut node = self.create_create_block_context_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_catch_context(&self, operands: Register, operands_2: usize) {
        let mut node = self.create_create_catch_context_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_closure(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_create_closure_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_empty_array_literal(&self, operands: i32) {
        let mut node = self.create_create_empty_array_literal_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_empty_object_literal(&self) {
        let mut node = self.create_create_empty_object_literal_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_eval_context(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_create_eval_context_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_function_context(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_create_function_context_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_function_context_with_cells(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_create_function_context_with_cells_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_mapped_arguments(&self) {
        let mut node = self.create_create_mapped_arguments_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_object_literal(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_create_object_literal_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_regexp_literal(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_create_regexp_literal_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_rest_parameter(&self) {
        let mut node = self.create_create_rest_parameter_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_unmapped_arguments(&self) {
        let mut node = self.create_create_unmapped_arguments_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_create_with_context(&self, operands: Register, operands_2: usize) {
        let mut node = self.create_create_with_context_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_debugger(&self) {
        let mut node = self.create_debugger_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_dec(&self, operands: i32) {
        let mut node = self.create_dec_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_define_keyed_own_property(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyFlags,
        operands_4: i32,
    ) {
        let mut node = self.create_define_keyed_own_property_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_define_keyed_own_property_in_literal(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: DefineKeyedOwnPropertyInLiteralFlags,
        operands_4: i32,
    ) {
        let mut node =
            self.create_define_keyed_own_property_in_literal_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_define_named_own_property(&self, operands: Register, operands_2: usize, operands_3: i32) {
        let mut node = self.create_define_named_own_property_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_define_named_own_property_in_literal(
        &self,
        operands: Register,
        operands_2: usize,
        operands_3: i32,
    ) {
        let mut node = self.create_define_named_own_property_in_literal_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_delete_property_sloppy(&self, operands: Register) {
        let mut node = self.create_delete_property_sloppy_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_delete_property_strict(&self, operands: Register) {
        let mut node = self.create_delete_property_strict_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_div(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_div_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_div_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_div_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_exp(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_exp_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_exp_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_exp_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_find_non_default_constructor_or_construct(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
    ) {
        let mut node = self.create_find_non_default_constructor_or_construct_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_for_in_enumerate(&self, operands: Register) {
        let mut node = self.create_for_in_enumerate_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_for_in_next(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: RegisterList,
        operands_4: i32,
    ) {
        let mut node = self.create_for_in_next_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_for_in_prepare(&self, operands: RegisterList, operands_2: i32) {
        let mut node = self.create_for_in_prepare_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_for_in_step(&self, operands: Register) {
        let mut node = self.create_for_in_step_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_for_of_next(&self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = self.create_for_of_next_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_enumerated_keyed_property(
        &self,
        operands: Register,
        operands_2: Register,
        operands_3: Register,
        operands_4: i32,
    ) {
        let mut node = self.create_get_enumerated_keyed_property_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_iterator(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_get_iterator_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_keyed_property(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_get_keyed_property_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_named_property(&self, operands: Register, operands_2: usize, operands_3: i32) {
        let mut node = self.create_get_named_property_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_named_property_from_super(&self, operands: Register, operands_2: usize, operands_3: i32) {
        let mut node = self.create_get_named_property_from_super_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_private_field(
        &self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node = self.create_get_private_field_node(operands, operands_2, operands_3, operands_4, operands_5);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_super_constructor(&self, operands: Register) {
        let mut node = self.create_get_super_constructor_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_get_template_object(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_get_template_object_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_inc(&self, operands: i32) {
        let mut node = self.create_inc_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_inc_block_counter(&self, operands: i32) {
        let mut node = self.create_inc_block_counter_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_invoke_intrinsic(&self, operands: i32, operands_2: RegisterList, operands_3: i32) {
        let mut node = self.create_invoke_intrinsic_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_jump(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_false(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_false_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_for_in_done(
        &self,
        label: Ptr<BytecodeLabel>,
        operands: i32,
        operands_2: Register,
        operands_3: Register,
    ) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_for_in_done_node(operands, operands_2, operands_3);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_js_receiver(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_js_receiver_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_not_null(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_not_null_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_not_undefined(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_not_undefined_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_null(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_null_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_to_boolean_false(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_to_boolean_false_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_to_boolean_true(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_to_boolean_true_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_true(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_true_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_undefined(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_undefined_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_jump_if_undefined_or_null(&self, label: Ptr<BytecodeLabel>, operands: i32) {
        // DCHECK(Bytecodes::is_forward_jump(Bytecode::k##name));
        let mut node = self.create_jump_if_undefined_or_null_node(operands);
        self.write_jump(node.p(), label);
    }

    #[inline(always)]
    pub unsafe fn output_lda_constant(&self, operands: usize) {
        let mut node = self.create_lda_constant_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_context_slot(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_lda_context_slot_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_context_slot_no_cell(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_lda_context_slot_no_cell_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_current_context_slot(&self, operands: i32) {
        let mut node = self.create_lda_current_context_slot_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_current_context_slot_no_cell(&self, operands: i32) {
        let mut node = self.create_lda_current_context_slot_no_cell_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_false(&self) {
        let mut node = self.create_lda_false_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_global(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_lda_global_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_global_inside_typeof(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_lda_global_inside_typeof_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_immutable_context_slot(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_lda_immutable_context_slot_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_immutable_current_context_slot(&self, operands: i32) {
        let mut node = self.create_lda_immutable_current_context_slot_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_lda_lookup_context_slot_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot_inside_typeof(
        &self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = self.create_lda_lookup_context_slot_inside_typeof_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot_no_cell(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_lda_lookup_context_slot_no_cell_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_context_slot_no_cell_inside_typeof(
        &self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = self.create_lda_lookup_context_slot_no_cell_inside_typeof_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_global_slot(&self, operands: usize, operands_2: i32, operands_3: i32) {
        let mut node = self.create_lda_lookup_global_slot_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_global_slot_inside_typeof(
        &self,
        operands: usize,
        operands_2: i32,
        operands_3: i32,
    ) {
        let mut node = self.create_lda_lookup_global_slot_inside_typeof_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_slot(&self, operands: usize) {
        let mut node = self.create_lda_lookup_slot_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_lookup_slot_inside_typeof(&self, operands: usize) {
        let mut node = self.create_lda_lookup_slot_inside_typeof_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_module_variable(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_lda_module_variable_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_null(&self) {
        let mut node = self.create_lda_null_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_smi(&self, operands: i32) {
        let mut node = self.create_lda_smi_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_tdz_hole(&self) {
        let mut node = self.create_lda_tdz_hole_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_the_hole(&self) {
        let mut node = self.create_lda_the_hole_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_true(&self) {
        let mut node = self.create_lda_true_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_undefined(&self) {
        let mut node = self.create_lda_undefined_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_lda_zero(&self) {
        let mut node = self.create_lda_zero_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_ldar(&self, operands: Register) {
        let mut node = self.create_ldar_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_logical_not(&self) {
        let mut node = self.create_logical_not_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_mod(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_mod_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_mod_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_mod_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_mov(&self, operands: Register, operands_2: Register) {
        let mut node = self.create_mov_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_mul(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_mul_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_mul_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_mul_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_negate(&self, operands: i32) {
        let mut node = self.create_negate_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_pop_context(&self, operands: Register) {
        let mut node = self.create_pop_context_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_push_context(&self, operands: Register) {
        let mut node = self.create_push_context_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_re_throw(&self) {
        let mut node = self.create_re_throw_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_resume_generator(&self, operands: Register, operands_2: RegisterList, operands_3: i32) {
        let mut node = self.create_resume_generator_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_return(&self) {
        let mut node = self.create_return_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_set_keyed_property(&self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = self.create_set_keyed_property_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_set_named_property(&self, operands: Register, operands_2: usize, operands_3: i32) {
        let mut node = self.create_set_named_property_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_set_pending_message(&self) {
        let mut node = self.create_set_pending_message_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_set_private_field(
        &self,
        operands: Register,
        operands_2: i32,
        operands_3: i32,
        operands_4: Register,
        operands_5: i32,
    ) {
        let mut node = self.create_set_private_field_node(operands, operands_2, operands_3, operands_4, operands_5);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_set_prototype_properties(&self, operands: usize, operands_2: usize) {
        let mut node = self.create_set_prototype_properties_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_shift_left(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_shift_left_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_shift_left_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_shift_left_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_shift_right(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_shift_right_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_shift_right_logical(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_shift_right_logical_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_shift_right_logical_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_shift_right_logical_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_shift_right_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_shift_right_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_context_slot(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_sta_context_slot_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_context_slot_no_cell(&self, operands: Register, operands_2: i32, operands_3: i32) {
        let mut node = self.create_sta_context_slot_no_cell_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_current_context_slot(&self, operands: i32) {
        let mut node = self.create_sta_current_context_slot_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_current_context_slot_no_cell(&self, operands: i32) {
        let mut node = self.create_sta_current_context_slot_no_cell_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_global(&self, operands: usize, operands_2: i32) {
        let mut node = self.create_sta_global_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_in_array_literal(&self, operands: Register, operands_2: Register, operands_3: i32) {
        let mut node = self.create_sta_in_array_literal_node(operands, operands_2, operands_3);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_lookup_slot(&self, operands: usize, operands_2: u8) {
        let mut node = self.create_sta_lookup_slot_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sta_module_variable(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_sta_module_variable_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sub(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_sub_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_sub_smi(&self, operands: i32, operands_2: i32) {
        let mut node = self.create_sub_smi_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_suspend_generator(
        &self,
        operands: Register,
        operands_2: RegisterList,
        operands_3: i32,
        operands_4: i32,
    ) {
        let mut node = self.create_suspend_generator_node(operands, operands_2, operands_3, operands_4);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_equal(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_equal_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_equal_strict(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_equal_strict_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_greater_than(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_greater_than_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_greater_than_or_equal(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_greater_than_or_equal_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_in(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_in_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_instance_of(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_instance_of_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_less_than(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_less_than_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_less_than_or_equal(&self, operands: Register, operands_2: i32) {
        let mut node = self.create_test_less_than_or_equal_node(operands, operands_2);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_null(&self) {
        let mut node = self.create_test_null_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_reference_equal(&self, operands: Register) {
        let mut node = self.create_test_reference_equal_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_type_of(&self, operands: u8) {
        let mut node = self.create_test_type_of_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_undefined(&self) {
        let mut node = self.create_test_undefined_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_test_undetectable(&self) {
        let mut node = self.create_test_undetectable_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_throw(&self) {
        let mut node = self.create_throw_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_throw_if_not_super_constructor(&self, operands: Register) {
        let mut node = self.create_throw_if_not_super_constructor_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_throw_reference_error_if_tdz_hole(&self, operands: usize) {
        let mut node = self.create_throw_reference_error_if_tdz_hole_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_throw_super_already_called_if_not_tdz_hole(&self) {
        let mut node = self.create_throw_super_already_called_if_not_tdz_hole_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_throw_super_not_called_if_tdz_hole(&self) {
        let mut node = self.create_throw_super_not_called_if_tdz_hole_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_boolean(&self) {
        let mut node = self.create_to_boolean_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_boolean_logical_not(&self) {
        let mut node = self.create_to_boolean_logical_not_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_name(&self) {
        let mut node = self.create_to_name_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_number(&self, operands: i32) {
        let mut node = self.create_to_number_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_numeric(&self, operands: i32) {
        let mut node = self.create_to_numeric_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_object(&self, operands: Register) {
        let mut node = self.create_to_object_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_to_string(&self) {
        let mut node = self.create_to_string_node();
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_type_of(&self, operands: i32) {
        let mut node = self.create_type_of_node(operands);
        Self::write(self.p().raw(), node.p().raw());
    }

    #[inline(always)]
    pub unsafe fn output_jump_loop(&self, loop_header: Ptr<BytecodeLoopHeader>, loop_depth: i32, feedback_slot: i32) {
        let mut node = self.create_jump_loop_node(0, loop_depth, feedback_slot);
        self.write_jump_loop(node.p(), loop_header);
    }

    #[inline(always)]
    pub unsafe fn output_switch_on_smi_no_feedback(&self, jump_table: Ptr<BytecodeJumpTable>) {
        let mut node = self.create_switch_on_smi_no_feedback_node(
            jump_table.constant_pool_index(),
            jump_table.size(),
            jump_table.case_value_base(),
        );
        self.write_switch(node.p(), jump_table);
    }

    /// Operators (register holds the lhs value, accumulator holds the rhs value).
    /// Type feedback will be recorded in the |feedback_slot|
    pub unsafe fn binary_operation(&self, op: TokenValue, reg: Register, feedback_slot: i32) -> Ptr<Self> {
        // feedback is embedded into bytecode array for binary operations
        rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
        match op {
            TokenValue::Add => {
                self.output_add(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sub => {
                self.output_sub(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mul => {
                self.output_mul(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Div => {
                self.output_div(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mod => {
                self.output_mod(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Exp => {
                self.output_exp(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitOr => {
                self.output_bitwise_or(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitXor => {
                self.output_bitwise_xor(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitAnd => {
                self.output_bitwise_and(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shl => {
                self.output_shift_left(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sar => {
                self.output_shift_right(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shr => {
                self.output_shift_right_logical(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            _ => {
                unreachable!();
            }
        }
        self.p()
    }

    pub unsafe fn add_string_constant_internalize(
        &self,
        op: TokenValue,
        reg: Register,
        feedback_slot: i32,
        as_variant: AddStringConstantAndInternalizeVariant,
    ) -> Ptr<Self> {
        rt::dcheck!(matches!(op, TokenValue::Add));
        self.output_add_string_constant_internalize(reg, feedback_slot, as_variant as u8);
        self.p()
    }

    /// Same as above, but lhs in the accumulator and rhs in |literal|.
    pub unsafe fn binary_operation_smi_literal(
        &self,
        op: TokenValue,
        literal: TaggedSmi,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
        match op {
            TokenValue::Add => {
                self.output_add_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sub => {
                self.output_sub_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mul => {
                self.output_mul_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Div => {
                self.output_div_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Mod => {
                self.output_mod_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Exp => {
                self.output_exp_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitOr => {
                self.output_bitwise_or_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitXor => {
                self.output_bitwise_xor_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitAnd => {
                self.output_bitwise_and_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shl => {
                self.output_shift_left_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Sar => {
                self.output_shift_right_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Shr => {
                self.output_shift_right_logical_smi(literal.value(), UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            _ => {
                unreachable!();
            }
        }
        self.p()
    }

    /// Unary and Count Operators (value stored in accumulator).
    /// Type feedback will be recorded in the |feedback_slot|
    pub unsafe fn unary_operation(&self, op: TokenValue, feedback_slot: i32) -> Ptr<Self> {
        match op {
            TokenValue::Inc => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_inc(UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Dec => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_dec(UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::Add => {
                self.output_to_number(feedback_slot);
            }
            TokenValue::Sub => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_negate(UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::BitNot => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_bitwise_not(UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            _ => {
                unreachable!();
            }
        }
        self.p()
    }

    /// Unary Operators.
    pub unsafe fn logical_not(&self, mode: ToBooleanMode) -> Ptr<Self> {
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            self.output_logical_not();
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            self.output_to_boolean_logical_not();
        }
        self.p()
    }

    pub unsafe fn type_of(&self, feedback_slot: i32) -> Ptr<Self> {
        self.output_type_of(feedback_slot);
        self.p()
    }

    /// Expects a heap object in the accumulator. Returns its super constructor in
    /// the register |out| if it passes the IsConstructor test. Otherwise, it
    /// throws a type_error exception.
    pub unsafe fn get_super_constructor(&self, out: Register) -> Ptr<Self> {
        self.output_get_super_constructor(out);
        self.p()
    }

    pub unsafe fn find_non_default_constructor_or_construct(
        &self,
        this_function: Register,
        new_target: Register,
        output: RegisterList,
    ) -> Ptr<Self> {
        self.output_find_non_default_constructor_or_construct(this_function, new_target, output);
        self.p()
    }

    /// Tests.
    pub unsafe fn compare_operation(&self, op: TokenValue, reg: Register, feedback_slot: i32) -> Ptr<Self> {
        match op {
            TokenValue::Eq => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_test_equal(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::EqStrict => {
                // feedback is embedded into bytecode array for strict equal
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_test_equal_strict(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::LessThan => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_test_less_than(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::GreaterThan => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_test_greater_than(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::LessThanEq => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_test_less_than_or_equal(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::GreaterThanEq => {
                rt::dcheck!(feedback_slot == FEEDBACK_IS_EMBEDDED);
                self.output_test_greater_than_or_equal(reg, UNINITIALIZED_EMBEDDED_FEEDBACK);
            }
            TokenValue::InstanceOf => {
                self.output_test_instance_of(reg, feedback_slot);
            }
            TokenValue::In => {
                self.output_test_in(reg, feedback_slot);
            }
            _ => {
                unreachable!();
            }
        }
        self.p()
    }

    pub unsafe fn compare_reference(&self, reg: Register) -> Ptr<Self> {
        self.output_test_reference_equal(reg);
        self.p()
    }

    pub unsafe fn compare_undetectable(&self) -> Ptr<Self> {
        self.output_test_undetectable();
        self.p()
    }

    pub unsafe fn compare_undefined(&self) -> Ptr<Self> {
        self.output_test_undefined();
        self.p()
    }

    pub unsafe fn compare_null(&self) -> Ptr<Self> {
        self.output_test_null();
        self.p()
    }

    pub unsafe fn compare_nil(&self, op: TokenValue, nil: NilValue) -> Ptr<Self> {
        if matches!(op, TokenValue::Eq) {
            self.compare_undetectable()
        } else if matches!(nil, NilValue::UndefinedValue) {
            self.compare_undefined()
        } else {
            self.compare_null()
        }
    }

    pub unsafe fn compare_type_of(&self, literal_flag: LiteralFlag) -> Ptr<Self> {
        rt::dcheck!(!matches!(literal_flag, LiteralFlag::Other));
        self.output_test_type_of(TestTypeOfFlags::encode(literal_flag));
        self.p()
    }

    /// Constant loads to accumulator.
    pub unsafe fn load_constant_pool_entry(&self, entry: usize) -> Ptr<Self> {
        self.output_lda_constant(entry);
        self.p()
    }

    pub unsafe fn load_literal(&self, smi: TaggedSmi) -> Ptr<Self> {
        let raw_smi = smi.value();
        if raw_smi == 0 {
            self.output_lda_zero();
        } else {
            self.output_lda_smi(raw_smi);
        }
        self.p()
    }

    pub unsafe fn load_literal_f64(&self, value: f64) -> Ptr<Self> {
        // If we can encode the value as a Smi, we should.
        let mut smi: i32 = 0;
        if double_to_smi_integer(value, smi.p()) {
            self.load_literal(Smi::from_int(smi));
        } else {
            let entry = self.get_constant_pool_entry_f64(value);
            self.output_lda_constant(entry);
        }
        self.p()
    }

    pub unsafe fn load_literal_ast_raw_string(&self, raw_string: Ptr<AstRawString>) -> Ptr<Self> {
        let entry = self.get_constant_pool_entry(raw_string);
        self.output_lda_constant(entry);
        self.p()
    }

    pub unsafe fn load_literal_ast_cons_string(&self, cons_string: Ptr<AstConsString>) -> Ptr<Self> {
        let entry = self.get_constant_pool_entry_ast_cons_string(cons_string);
        self.output_lda_constant(entry);
        self.p()
    }

    pub unsafe fn load_literal_scope(&self, scope: Ptr<Scope>) -> Ptr<Self> {
        let entry = self.get_constant_pool_entry_scope(scope);
        self.output_lda_constant(entry);
        self.p()
    }

    pub unsafe fn load_literal_ast_bigint(&self, bigint: AstBigInt) -> Ptr<Self> {
        let entry = self.get_constant_pool_entry_ast_bigint(bigint);
        self.output_lda_constant(entry);
        self.p()
    }

    pub unsafe fn load_undefined(&self) -> Ptr<Self> {
        self.output_lda_undefined();
        self.p()
    }

    pub unsafe fn load_null(&self) -> Ptr<Self> {
        self.output_lda_null();
        self.p()
    }

    pub unsafe fn load_the_hole(&self) -> Ptr<Self> {
        self.output_lda_the_hole();
        self.p()
    }

    pub unsafe fn load_tdz_hole(&self) -> Ptr<Self> {
        self.output_lda_tdz_hole();
        self.p()
    }

    pub unsafe fn load_true(&self) -> Ptr<Self> {
        self.output_lda_true();
        self.p()
    }

    pub unsafe fn load_false(&self) -> Ptr<Self> {
        self.output_lda_false();
        self.p()
    }

    pub unsafe fn load_boolean(&self, value: bool) -> Ptr<Self> {
        if value { self.load_true() } else { self.load_false() }
    }

    /// Register-accumulator transfers.
    pub unsafe fn load_accumulator_with_register(&self, reg: Register) -> Ptr<Self> {
        if !self.register_optimizer.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t = rt::room!(BytecodeSourceInfo);
                self.set_deferred_source_info({
                    self.current_source_position(t.p(), Bytecode::Ldar);
                    t.p()
                });
            }
            self.register_optimizer.do_ldar(reg);
        } else {
            self.output_ldar(reg);
        }
        self.p()
    }

    pub unsafe fn store_accumulator_in_register(&self, reg: Register) -> Ptr<Self> {
        if !self.register_optimizer.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t = rt::room!(BytecodeSourceInfo);
                self.set_deferred_source_info({
                    self.current_source_position(t.p(), Bytecode::Star);
                    t.p()
                });
            }
            self.register_optimizer.do_star(reg);
        } else {
            self.output_star_raw(reg);
        }
        self.p()
    }

    /// Register-register transfer.
    pub unsafe fn move_register(&self, from: Register, to: Register) -> Ptr<Self> {
        rt::dcheck!(from.ne(to));
        if !self.register_optimizer.is_null() {
            // Defer source info so that if we elide the bytecode transfer, we attach
            // the source info to a subsequent bytecode if it exists.
            {
                let mut t = rt::room!(BytecodeSourceInfo);
                self.set_deferred_source_info({
                    self.current_source_position(t.p(), Bytecode::Mov);
                    t.p()
                });
            }
            self.register_optimizer.do_mov(from, to);
        } else {
            self.output_mov(from, to);
        }
        self.p()
    }

    /// Merges the boilerplate definition at index_obj into the prototype of the
    /// function object in accumulator
    pub unsafe fn set_prototype_properties(&self, index_obj: usize, slot: usize) -> Ptr<Self> {
        self.output_set_prototype_properties(index_obj, slot);
        self.p()
    }

    /// Global loads to the accumulator and stores from the accumulator.
    pub unsafe fn load_global(
        &self,
        name: Ptr<AstRawString>,
        feedback_slot: i32,
        typeof_mode: TypeofMode,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        // Ensure that typeof mode is in sync with the IC slot kind.
        // DCHECK_EQ(GetTypeofModeFromSlotKind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     typeof_mode);
        match typeof_mode {
            TypeofMode::Inside => {
                self.output_lda_global_inside_typeof(name_index, feedback_slot);
            }
            TypeofMode::NotInside => {
                self.output_lda_global(name_index, feedback_slot);
            }
        }
        self.p()
    }

    pub unsafe fn store_global(&self, name: Ptr<AstRawString>, feedback_slot: i32) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        self.output_sta_global(name_index, feedback_slot);
        self.p()
    }

    /// Load the object at |variable| at |depth| in the context chain starting
    /// with |context| into the accumulator.
    pub unsafe fn load_context_slot(&self, context: Register, variable: Ptr<Variable>, depth: i32) -> Ptr<Self> {
        let slot_index = variable.index();
        if matches!(variable.maybe_assigned(), MaybeAssignedFlag::NotAssigned) {
            if context.is_current_context() && depth == 0 {
                self.output_lda_immutable_current_context_slot(slot_index);
            } else {
                self.output_lda_immutable_context_slot(context, slot_index, depth);
            }
        } else if variable.scope().has_context_cells() {
            rt::dcheck!(!matches!(variable.mode(), VariableMode::Const));
            if context.is_current_context() && depth == 0 {
                self.output_lda_current_context_slot(slot_index);
            } else {
                self.output_lda_context_slot(context, slot_index, depth);
            }
        } else if context.is_current_context() && depth == 0 {
            self.output_lda_current_context_slot_no_cell(slot_index);
        } else {
            self.output_lda_context_slot_no_cell(context, slot_index, depth);
        }
        self.p()
    }

    /// Stores the object in the accumulator into |variable| at |depth| in the
    /// context chain starting with |context|.
    pub unsafe fn store_context_slot(&self, context: Register, variable: Ptr<Variable>, depth: i32) -> Ptr<Self> {
        let slot_index = variable.index();
        if !matches!(variable.maybe_assigned(), MaybeAssignedFlag::NotAssigned) && variable.scope().has_context_cells()
        {
            rt::dcheck!(!matches!(variable.mode(), VariableMode::Const));
            if context.is_current_context() && depth == 0 {
                self.output_sta_current_context_slot(slot_index);
            } else {
                self.output_sta_context_slot(context, slot_index, depth);
            }
        } else if context.is_current_context() && depth == 0 {
            self.output_sta_current_context_slot_no_cell(slot_index);
        } else {
            self.output_sta_context_slot_no_cell(context, slot_index, depth);
        }
        self.p()
    }

    /// Lookup the variable with |name|.
    pub unsafe fn load_lookup_slot(&self, name: Ptr<AstRawString>, typeof_mode: TypeofMode) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        match typeof_mode {
            TypeofMode::Inside => {
                self.output_lda_lookup_slot_inside_typeof(name_index);
            }
            TypeofMode::NotInside => {
                self.output_lda_lookup_slot(name_index);
            }
        }
        self.p()
    }

    /// Lookup the variable with |name|, which is known to be at |slot_index| at
    /// |depth| in the context chain if not shadowed by a context extension
    /// somewhere in that context chain.
    pub unsafe fn load_lookup_context_slot(
        &self,
        name: Ptr<AstRawString>,
        typeof_mode: TypeofMode,
        context_mode: ContextMode,
        slot_index: i32,
        depth: i32,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        match typeof_mode {
            TypeofMode::Inside => {
                if matches!(context_mode, ContextMode::HasContextCells) {
                    self.output_lda_lookup_context_slot_inside_typeof(name_index, slot_index, depth);
                } else {
                    self.output_lda_lookup_context_slot_no_cell_inside_typeof(name_index, slot_index, depth);
                }
            }
            TypeofMode::NotInside => {
                if matches!(context_mode, ContextMode::HasContextCells) {
                    self.output_lda_lookup_context_slot(name_index, slot_index, depth);
                } else {
                    self.output_lda_lookup_context_slot_no_cell(name_index, slot_index, depth);
                }
            }
        }
        self.p()
    }

    /// Lookup the variable with |name|, which has its feedback in |feedback_slot|
    /// and is known to be global if not shadowed by a context extension somewhere
    /// up to |depth| in that context chain.
    pub unsafe fn load_lookup_global_slot(
        &self,
        name: Ptr<AstRawString>,
        typeof_mode: TypeofMode,
        feedback_slot: i32,
        depth: i32,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        match typeof_mode {
            TypeofMode::Inside => {
                self.output_lda_lookup_global_slot_inside_typeof(name_index, feedback_slot, depth);
            }
            TypeofMode::NotInside => {
                self.output_lda_lookup_global_slot(name_index, feedback_slot, depth);
            }
        }
        self.p()
    }

    /// Store value in the accumulator into the variable with |name|.
    pub unsafe fn store_lookup_slot(
        &self,
        name: Ptr<AstRawString>,
        language_mode: LanguageMode,
        lookup_hoisting_mode: LookupHoistingMode,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        let flags = StoreLookupSlotFlags::encode(language_mode, lookup_hoisting_mode);
        self.output_sta_lookup_slot(name_index, flags);
        self.p()
    }

    /// Named load property.
    pub unsafe fn load_named_property(
        &self,
        object: Register,
        name: Ptr<AstRawString>,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        self.output_get_named_property(object, name_index, feedback_slot);
        self.p()
    }

    pub unsafe fn load_named_property_from_super(
        &self,
        object: Register,
        name: Ptr<AstRawString>,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        self.output_get_named_property_from_super(object, name_index, feedback_slot);
        self.p()
    }

    /// Keyed load property. The key should be in the accumulator.
    pub unsafe fn load_keyed_property(&self, object: Register, feedback_slot: i32) -> Ptr<Self> {
        self.output_get_keyed_property(object, feedback_slot);
        self.p()
    }

    pub unsafe fn load_enumerated_keyed_property(
        &self,
        object: Register,
        enum_index: Register,
        cache_type: Register,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        self.output_get_enumerated_keyed_property(object, enum_index, cache_type, feedback_slot);
        self.p()
    }

    pub unsafe fn get_private_field(
        &self,
        context: Register,
        slot_index: i32,
        depth: i32,
        object: Register,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        self.output_get_private_field(context, slot_index, depth, object, feedback_slot);
        self.p()
    }

    pub unsafe fn set_private_field(
        &self,
        context: Register,
        slot_index: i32,
        depth: i32,
        object: Register,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        self.output_set_private_field(context, slot_index, depth, object, feedback_slot);
        self.p()
    }

    /// Named load property of the @@iterator symbol.
    pub unsafe fn load_iterator_property(&self, object: Register, feedback_slot: i32) -> Ptr<Self> {
        let name_index = self.iterator_symbol_constant_pool_entry();
        self.output_get_named_property(object, name_index, feedback_slot);
        self.p()
    }

    /// Load and call property of the @@iterator symbol
    pub unsafe fn get_iterator(&self, object: Register, load_feedback_slot: i32, call_feedback_slot: i32) -> Ptr<Self> {
        self.output_get_iterator(object, load_feedback_slot, call_feedback_slot);
        self.p()
    }

    pub unsafe fn array_destructure(&self, outputs: RegisterList, count: i32) -> Ptr<Self> {
        self.output_array_destructure(outputs, count);
        self.p()
    }

    pub unsafe fn for_of_next(&self, object: Register, next: Register, call_slot: i32) -> Ptr<Self> {
        self.output_for_of_next(object, next, call_slot);
        self.p()
    }

    /// Named load property of the @@asyncIterator symbol.
    pub unsafe fn load_async_iterator_property(&self, object: Register, feedback_slot: i32) -> Ptr<Self> {
        let name_index = self.async_iterator_symbol_constant_pool_entry();
        self.output_get_named_property(object, name_index, feedback_slot);
        self.p()
    }

    /// Store properties. Flag for needs_set_function_name() should
    /// be in the accumulator.
    pub unsafe fn define_keyed_own_property_in_literal(
        &self,
        object: Register,
        name: Register,
        flags: DefineKeyedOwnPropertyInLiteralFlags,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        self.output_define_keyed_own_property_in_literal(object, name, flags, feedback_slot);
        self.p()
    }

    /// Set a property named by a constant from the constant pool,
    /// trigger the setters and set traps if necessary. The value to be
    /// set should be in the accumulator.
    pub unsafe fn set_named_property(
        &self,
        object: Register,
        name_index: usize,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> Ptr<Self> {
        // Ensure that language mode is in sync with the IC slot kind.
        //
        //     DCHECK_EQ(get_language_mode_from_slot_kind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     language_mode);
        self.output_set_named_property(object, name_index, feedback_slot);
        self.p()
    }

    /// Set a property named by a property name, trigger the setters and
    /// set traps if necessary. The value to be set should be in the
    /// accumulator.
    pub unsafe fn set_named_property_ast_raw_string(
        &self,
        object: Register,
        name: Ptr<AstRawString>,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        self.set_named_property(object, name_index, feedback_slot, language_mode)
    }

    /// Define an own property named by a constant from the constant pool,
    /// trigger the defineProperty traps if necessary. The value to be
    /// defined should be in the accumulator.
    pub unsafe fn define_named_own_property(
        &self,
        object: Register,
        name: Ptr<AstRawString>,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        // Ensure that the store operation is in sync with the IC slot kind.
        // DCHECK_EQ(FeedbackSlotKind::DefineNamedOwn,
        //     feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot)));
        self.output_define_named_own_property(object, name_index, feedback_slot);
        self.p()
    }

    /// Like define_named_own_property, but may only be used for the initializing
    /// store of a property of an object literal created from a boilerplate: the
    /// property exists in the object's map and still holds the uninitialized
    /// value.
    pub unsafe fn define_named_own_property_in_literal(
        &self,
        object: Register,
        name: Ptr<AstRawString>,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        let name_index = self.get_constant_pool_entry(name);
        // Ensure that the store operation is in sync with the IC slot kind.
        // DCHECK_EQ(FeedbackSlotKind::DefineNamedOwn,
        //     feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot)));
        self.output_define_named_own_property_in_literal(object, name_index, feedback_slot);
        self.p()
    }

    /// Set a property keyed by a value in a register, trigger the setters and
    /// set traps if necessary. The value to be set should be in the
    /// accumulator.
    pub unsafe fn set_keyed_property(
        &self,
        object: Register,
        key: Register,
        feedback_slot: i32,
        language_mode: LanguageMode,
    ) -> Ptr<Self> {
        // Ensure that language mode is in sync with the IC slot kind.
        //
        //     DCHECK_EQ(get_language_mode_from_slot_kind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     language_mode);
        self.output_set_keyed_property(object, key, feedback_slot);
        self.p()
    }

    /// Define an own property keyed by a value in a register, trigger the
    /// defineProperty traps if necessary. The value to be defined should be
    /// in the accumulator.
    pub unsafe fn define_keyed_own_property(
        &self,
        object: Register,
        key: Register,
        flags: DefineKeyedOwnPropertyFlags,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        // Ensure that the IC uses a strict language mode, as this is the only
        // supported mode for this use case.
        //
        //     DCHECK_EQ(get_language_mode_from_slot_kind(feedback_vector_spec()->get_kind(FeedbackVector::ToSlot(feedback_slot))),
        //     LanguageMode::Strict);
        self.output_define_keyed_own_property(object, key, flags, feedback_slot);
        self.p()
    }

    /// Store an own element in an array literal. The value to be stored should be
    /// in the accumulator.
    pub unsafe fn store_in_array_literal(&self, array: Register, index: Register, feedback_slot: i32) -> Ptr<Self> {
        self.output_sta_in_array_literal(array, index, feedback_slot);
        self.p()
    }

    /// Store the class fields property. The initializer to be stored should
    /// be in the accumulator.
    pub unsafe fn store_class_fields_initializer(&self, constructor: Register, feedback_slot: i32) -> Ptr<Self> {
        let name_index = self.class_fields_symbol_constant_pool_entry();
        self.set_named_property(constructor, name_index, feedback_slot, LanguageMode::Strict)
    }

    /// Load class fields property.
    pub unsafe fn load_class_fields_initializer(&self, constructor: Register, feedback_slot: i32) -> Ptr<Self> {
        let name_index = self.class_fields_symbol_constant_pool_entry();
        self.output_get_named_property(constructor, name_index, feedback_slot);
        self.p()
    }

    /// Create a new closure for a SharedFunctionInfo which will be inserted at
    /// constant pool index |shared_function_info_entry|.
    pub unsafe fn create_closure(&self, shared_function_info_entry: usize, slot: i32, flags: i32) -> Ptr<Self> {
        self.output_create_closure(shared_function_info_entry, slot, flags);
        self.p()
    }

    /// Create a new local context for a |scope|.
    pub unsafe fn create_block_context(&self, scope: Ptr<Scope>) -> Ptr<Self> {
        let entry = self.get_constant_pool_entry_scope(scope);
        self.output_create_block_context(entry);
        self.p()
    }

    /// Create a new context for a catch block with |exception| and |scope|.
    pub unsafe fn create_catch_context(&self, exception: Register, scope: Ptr<Scope>) -> Ptr<Self> {
        let scope_index = self.get_constant_pool_entry_scope(scope);
        self.output_create_catch_context(exception, scope_index);
        self.p()
    }

    /// Create a new context with the given |scope| and size |slots|.
    pub unsafe fn create_function_context(&self, scope: Ptr<Scope>, slots: i32) -> Ptr<Self> {
        let scope_index = self.get_constant_pool_entry_scope(scope);
        if scope.has_context_cells() {
            self.output_create_function_context_with_cells(scope_index, slots);
        } else {
            self.output_create_function_context(scope_index, slots);
        }
        self.p()
    }

    /// Create a new eval context with the given |scope| and size |slots|.
    pub unsafe fn create_eval_context(&self, scope: Ptr<Scope>, slots: i32) -> Ptr<Self> {
        let scope_index = self.get_constant_pool_entry_scope(scope);
        self.output_create_eval_context(scope_index, slots);
        self.p()
    }

    /// Creates a new context with the given |scope| for a with-statement
    /// with the |object| in a register.
    pub unsafe fn create_with_context(&self, object: Register, scope: Ptr<Scope>) -> Ptr<Self> {
        let scope_index = self.get_constant_pool_entry_scope(scope);
        self.output_create_with_context(object, scope_index);
        self.p()
    }

    /// Create a new arguments object in the accumulator.
    pub unsafe fn create_arguments(&self, type_: CreateArgumentsType) -> Ptr<Self> {
        match type_ {
            CreateArgumentsType::MappedArguments => {
                self.output_create_mapped_arguments();
            }
            CreateArgumentsType::UnmappedArguments => {
                self.output_create_unmapped_arguments();
            }
            CreateArgumentsType::RestParameter => {
                self.output_create_rest_parameter();
            }
        }
        self.p()
    }

    /// Literals creation.  Constant elements should be in the accumulator.
    pub unsafe fn create_regexp_literal(
        &self,
        pattern: Ptr<AstRawString>,
        literal_index: i32,
        flags: i32,
    ) -> Ptr<Self> {
        let pattern_entry = self.get_constant_pool_entry(pattern);
        self.output_create_regexp_literal(pattern_entry, literal_index, flags);
        self.p()
    }

    pub unsafe fn create_empty_array_literal(&self, literal_index: i32) -> Ptr<Self> {
        self.output_create_empty_array_literal(literal_index);
        self.p()
    }

    pub unsafe fn create_array_literal(
        &self,
        constant_elements_entry: usize,
        literal_index: i32,
        flags: i32,
    ) -> Ptr<Self> {
        self.output_create_array_literal(constant_elements_entry, literal_index, flags);
        self.p()
    }

    pub unsafe fn create_array_from_iterable(&self) -> Ptr<Self> {
        self.output_create_array_from_iterable();
        self.p()
    }

    pub unsafe fn create_object_literal(
        &self,
        constant_properties_entry: usize,
        literal_index: i32,
        flags: i32,
    ) -> Ptr<Self> {
        self.output_create_object_literal(constant_properties_entry, literal_index, flags);
        self.p()
    }

    pub unsafe fn create_empty_object_literal(&self) -> Ptr<Self> {
        self.output_create_empty_object_literal();
        self.p()
    }

    pub unsafe fn clone_object(&self, source: Register, flags: i32, feedback_slot: i32) -> Ptr<Self> {
        self.output_clone_object(source, flags, feedback_slot);
        self.p()
    }

    /// Gets or creates the template for a TemplateObjectDescription which will
    /// be inserted at constant pool index |template_object_description_entry|.
    pub unsafe fn get_template_object(
        &self,
        template_object_description_entry: usize,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        self.output_get_template_object(template_object_description_entry, feedback_slot);
        self.p()
    }

    /// Push the context in accumulator as the new context, and store in register
    /// |context|.
    pub unsafe fn push_context(&self, context: Register) -> Ptr<Self> {
        self.output_push_context(context);
        self.p()
    }

    /// Pop the current context and replace with |context|.
    pub unsafe fn pop_context(&self, context: Register) -> Ptr<Self> {
        self.output_pop_context(context);
        self.p()
    }

    /// Converts accumulator and stores result in register |out|.
    pub unsafe fn to_object(&self, out: Register) -> Ptr<Self> {
        self.output_to_object(out);
        self.p()
    }

    /// Converts accumulator and stores result back in accumulator.
    pub unsafe fn to_name(&self) -> Ptr<Self> {
        self.output_to_name();
        self.p()
    }

    pub unsafe fn to_string(&self) -> Ptr<Self> {
        self.output_to_string();
        self.p()
    }

    pub unsafe fn to_boolean(&self, mode: ToBooleanMode) -> Ptr<Self> {
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            // No-op, the accumulator is already a boolean and ToBoolean both reads and
            // writes the accumulator.
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            self.output_to_boolean();
        }
        self.p()
    }

    pub unsafe fn to_number(&self, feedback_slot: i32) -> Ptr<Self> {
        self.output_to_number(feedback_slot);
        self.p()
    }

    pub unsafe fn to_numeric(&self, feedback_slot: i32) -> Ptr<Self> {
        self.output_to_numeric(feedback_slot);
        self.p()
    }

    /// Flow Control.
    pub unsafe fn bind(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // Don't generate code for a label which hasn't had a corresponding forward
        // jump generated already. For backwards jumps, use bind_loop_header.
        if !label.has_referrer_jump() {
            return self.p();
        }
        // Flush the register optimizer when binding a label to ensure all
        // expected registers are valid when jumping to this label.
        if !self.register_optimizer.is_null() {
            self.register_optimizer.flush();
            self.register_optimizer.reset_type_hint_for_accumulator();
        }
        self.bytecode_array_writer.bind_label(label);
        self.p()
    }

    pub unsafe fn bind_bytecode_loop_header(&self, loop_header: Ptr<BytecodeLoopHeader>) -> Ptr<Self> {
        // Flush the register optimizer when starting a loop to ensure all expected
        // registers are valid when jumping to the loop header.
        if !self.register_optimizer.is_null() {
            self.register_optimizer.flush();
            self.register_optimizer.reset_type_hint_for_accumulator();
        }
        self.bytecode_array_writer.bind_loop_header(loop_header);
        self.p()
    }

    pub unsafe fn bind_bytecode_jump_table(&self, jump_table: Ptr<BytecodeJumpTable>, case_value: i32) -> Ptr<Self> {
        // Flush the register optimizer when binding a jump table entry to ensure
        // all expected registers are valid when jumping to this location.
        if !self.register_optimizer.is_null() {
            self.register_optimizer.flush();
            self.register_optimizer.reset_type_hint_for_accumulator();
        }
        self.bytecode_array_writer.bind_jump_table_entry(jump_table, case_value);
        self.p()
    }

    /// Exception handling.
    pub unsafe fn mark_handler(&self, handler_id: i32, catch_prediction: CatchPrediction) -> Ptr<Self> {
        // The handler starts a new basic block, and any reasonable try block won't
        // let control fall through into it.
        rt::dcheck!(self.register_optimizer.is_null() || self.register_optimizer.ensure_all_registers_are_flushed());
        rt::dcheck!(self.register_optimizer.is_null() || self.register_optimizer.is_accumulator_reset());
        self.bytecode_array_writer.bind_handler_target(self.handler_table_builder(), handler_id);
        self.handler_table_builder().set_prediction(handler_id, catch_prediction);
        self.p()
    }

    pub unsafe fn mark_try_begin(&self, handler_id: i32, context: Register) -> Ptr<Self> {
        // Flush registers to make sure everything visible to the handler is
        // materialized.
        if !self.register_optimizer.is_null() {
            self.register_optimizer.flush();
        }
        self.bytecode_array_writer.bind_try_region_start(self.handler_table_builder(), handler_id);
        self.handler_table_builder().set_context_register(handler_id, context);
        self.p()
    }

    pub unsafe fn mark_try_end(&self, handler_id: i32) -> Ptr<Self> {
        if !self.register_optimizer.is_null() {
            self.register_optimizer.reset_type_hint_for_accumulator();
        }
        self.bytecode_array_writer.bind_try_region_end(self.handler_table_builder(), handler_id);
        self.p()
    }

    pub unsafe fn drop_handler_entry(&self, handler_id: i32) -> Ptr<Self> {
        self.handler_table_builder().drop_handler_entry(handler_id);
        self.p()
    }

    pub unsafe fn jump(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_true(&self, mode: ToBooleanMode, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            self.output_jump_if_true(label, 0);
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            self.output_jump_if_to_boolean_true(label, 0);
        }
        self.p()
    }

    pub unsafe fn jump_if_false(&self, mode: ToBooleanMode, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        if matches!(mode, ToBooleanMode::AlreadyBoolean) {
            self.output_jump_if_false(label, 0);
        } else {
            rt::dcheck!(matches!(mode, ToBooleanMode::ConvertToBoolean));
            self.output_jump_if_to_boolean_false(label, 0);
        }
        self.p()
    }

    pub unsafe fn jump_if_null(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_null(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_not_null(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_not_null(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_undefined(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_undefined(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_undefined_or_null(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_undefined_or_null(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_not_undefined(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_not_undefined(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_nil(&self, label: Ptr<BytecodeLabel>, op: TokenValue, nil: NilValue) -> Ptr<Self> {
        if matches!(op, TokenValue::Eq) {
            // TODO(rmcilroy): Implement jump_if_undetectable.
            self.compare_undetectable().jump_if_true(ToBooleanMode::AlreadyBoolean, label)
        } else if matches!(nil, NilValue::UndefinedValue) {
            self.jump_if_undefined(label)
        } else {
            self.jump_if_null(label)
        }
    }

    pub unsafe fn jump_if_not_nil(&self, label: Ptr<BytecodeLabel>, op: TokenValue, nil: NilValue) -> Ptr<Self> {
        if matches!(op, TokenValue::Eq) {
            // TODO(rmcilroy): Implement jump_if_undetectable.
            self.compare_undetectable().jump_if_false(ToBooleanMode::AlreadyBoolean, label)
        } else if matches!(nil, NilValue::UndefinedValue) {
            self.jump_if_not_undefined(label)
        } else {
            self.jump_if_not_null(label)
        }
    }

    pub unsafe fn jump_if_js_receiver(&self, label: Ptr<BytecodeLabel>) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_js_receiver(label, 0);
        self.p()
    }

    pub unsafe fn jump_if_for_in_done(
        &self,
        label: Ptr<BytecodeLabel>,
        index: Register,
        cache_length: Register,
    ) -> Ptr<Self> {
        // DCHECK(!label->is_bound());
        self.output_jump_if_for_in_done(label, 0, index, cache_length);
        self.p()
    }

    pub unsafe fn jump_loop(
        &self,
        loop_header: Ptr<BytecodeLoopHeader>,
        loop_depth: i32,
        position: i32,
        feedback_slot: i32,
    ) -> Ptr<Self> {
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
            self.latest_source_info.force_expression_position(position);
        }
        self.output_jump_loop(loop_header, loop_depth, feedback_slot);
        self.p()
    }

    pub unsafe fn switch_on_smi_no_feedback(&self, jump_table: Ptr<BytecodeJumpTable>) -> Ptr<Self> {
        self.output_switch_on_smi_no_feedback(jump_table);
        self.p()
    }

    /// Sets the pending message to the value in the accumulator, and returns the
    /// previous pending message in the accumulator.
    pub unsafe fn set_pending_message(&self) -> Ptr<Self> {
        self.output_set_pending_message();
        self.p()
    }

    pub unsafe fn throw(&self) -> Ptr<Self> {
        self.output_throw();
        self.p()
    }

    pub unsafe fn re_throw(&self) -> Ptr<Self> {
        self.output_re_throw();
        self.p()
    }

    pub unsafe fn abort(&self, reason: AbortReason) -> Ptr<Self> {
        rt::dcheck!((reason as u8) < AbortReason::LastErrorMessage as u8);
        rt::dcheck!(reason as u8 >= AbortReason::NoReason as u8);
        self.output_abort(reason as i32);
        self.p()
    }

    pub unsafe fn return_(&self) -> Ptr<Self> {
        self.output_return();
        self.p()
    }

    pub unsafe fn throw_reference_error_if_tdz_hole(&self, name: Ptr<AstRawString>) -> Ptr<Self> {
        let entry = self.get_constant_pool_entry(name);
        self.output_throw_reference_error_if_tdz_hole(entry);
        self.p()
    }

    pub unsafe fn throw_super_not_called_if_tdz_hole(&self) -> Ptr<Self> {
        self.output_throw_super_not_called_if_tdz_hole();
        self.p()
    }

    pub unsafe fn throw_super_already_called_if_not_tdz_hole(&self) -> Ptr<Self> {
        self.output_throw_super_already_called_if_not_tdz_hole();
        self.p()
    }

    pub unsafe fn throw_if_not_super_constructor(&self, constructor: Register) -> Ptr<Self> {
        self.output_throw_if_not_super_constructor(constructor);
        self.p()
    }

    /// Debugger.
    pub unsafe fn debugger(&self) -> Ptr<Self> {
        self.output_debugger();
        self.p()
    }

    /// Increment the block counter at the given slot (block code coverage).
    pub unsafe fn inc_block_counter(&self, coverage_array_slot: i32) -> Ptr<Self> {
        self.output_inc_block_counter(coverage_array_slot);
        self.p()
    }

    /// Complex flow control.
    pub unsafe fn for_in_enumerate(&self, receiver: Register) -> Ptr<Self> {
        self.output_for_in_enumerate(receiver);
        self.p()
    }

    pub unsafe fn for_in_prepare(&self, cache_info_triple: RegisterList, feedback_slot: i32) -> Ptr<Self> {
        rt::dcheck!(3 == cache_info_triple.register_count());
        self.output_for_in_prepare(cache_info_triple, feedback_slot);
        self.p()
    }

    pub unsafe fn for_in_next(
        &self,
        receiver: Register,
        index: Register,
        cache_type_array_pair: RegisterList,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        rt::dcheck!(2 == cache_type_array_pair.register_count());
        self.output_for_in_next(receiver, index, cache_type_array_pair, feedback_slot);
        self.p()
    }

    pub unsafe fn for_in_step(&self, index: Register) -> Ptr<Self> {
        self.output_for_in_step(index);
        self.p()
    }

    /// Store from the accumulator into a module variable. |depth| is the depth of
    /// the current context relative to the module context.
    pub unsafe fn store_module_variable(&self, cell_index: i32, depth: i32) -> Ptr<Self> {
        self.output_sta_module_variable(cell_index, depth);
        self.p()
    }

    /// Load from a module variable into the accumulator. |depth| is the depth of
    /// the current context relative to the module context.
    pub unsafe fn load_module_variable(&self, cell_index: i32, depth: i32) -> Ptr<Self> {
        self.output_lda_module_variable(cell_index, depth);
        self.p()
    }

    /// Generators.
    pub unsafe fn suspend_generator(&self, generator: Register, registers: RegisterList, suspend_id: i32) -> Ptr<Self> {
        self.output_suspend_generator(generator, registers, registers.register_count(), suspend_id);
        self.p()
    }

    pub unsafe fn switch_on_generator_state(
        &self,
        generator: Register,
        jump_table: Ptr<BytecodeJumpTable>,
    ) -> Ptr<Self> {
        rt::dcheck!(jump_table.case_value_base() == 0);
        let mut node =
            self.create_switch_on_generator_state_node(generator, jump_table.constant_pool_index(), jump_table.size());
        self.write_switch(node.p(), jump_table);
        self.p()
    }

    pub unsafe fn resume_generator(&self, generator: Register, registers: RegisterList) -> Ptr<Self> {
        self.output_resume_generator(generator, registers, registers.register_count());
        self.p()
    }

    /// Call a JS function which is known to be a property of a JS object. The
    /// JSFunction or Callable to be called should be in |callable|. The arguments
    /// should be in |args|, with the receiver in |args[0]|. Type feedback is
    /// recorded in the |feedback_slot| in the type feedback vector.
    pub unsafe fn call_property(&self, callable: Register, args: RegisterList, feedback_slot: i32) -> Ptr<Self> {
        if args.register_count() == 1 {
            self.output_call_property0(callable, args.index(0), feedback_slot);
        } else if args.register_count() == 2 {
            self.output_call_property1(callable, args.index(0), args.index(1), feedback_slot);
        } else if args.register_count() == 3 {
            self.output_call_property2(callable, args.index(0), args.index(1), args.index(2), feedback_slot);
        } else {
            self.output_call_property(callable, args, args.register_count(), feedback_slot);
        }
        self.p()
    }

    /// Call a JS function with an known undefined receiver. The JSFunction or
    /// Callable to be called should be in |callable|. The arguments should be in
    /// |args|, with no receiver as it is implicitly set to undefined. Type
    /// feedback is recorded in the |feedback_slot| in the type feedback vector.
    pub unsafe fn call_undefined_receiver(
        &self,
        callable: Register,
        args: RegisterList,
        feedback_slot: i32,
    ) -> Ptr<Self> {
        if args.register_count() == 0 {
            self.output_call_undefined_receiver0(callable, feedback_slot);
        } else if args.register_count() == 1 {
            self.output_call_undefined_receiver1(callable, args.index(0), feedback_slot);
        } else if args.register_count() == 2 {
            self.output_call_undefined_receiver2(callable, args.index(0), args.index(1), feedback_slot);
        } else {
            self.output_call_undefined_receiver(callable, args, args.register_count(), feedback_slot);
        }
        self.p()
    }

    /// Call a JS function with an any receiver, possibly (but not necessarily)
    /// undefined. The JSFunction or Callable to be called should be in |callable|.
    /// The arguments should be in |args|, with the receiver in |args[0]|. Type
    /// feedback is recorded in the |feedback_slot| in the type feedback vector.
    pub unsafe fn call_any_receiver(&self, callable: Register, args: RegisterList, feedback_slot: i32) -> Ptr<Self> {
        self.output_call_any_receiver(callable, args, args.register_count(), feedback_slot);
        self.p()
    }

    /// Call a JS function. The JSFunction or Callable to be called should be in
    /// |callable|, the receiver in |args[0]| and the arguments in |args[1]|
    /// onwards. The final argument must be a spread.
    pub unsafe fn call_with_spread(&self, callable: Register, args: RegisterList, feedback_slot: i32) -> Ptr<Self> {
        self.output_call_with_spread(callable, args, args.register_count(), feedback_slot);
        self.p()
    }

    /// Call the Construct operator. The accumulator holds the |new_target|.
    /// The |constructor| is in a register and arguments are in |args|.
    pub unsafe fn construct(&self, constructor: Register, args: RegisterList, feedback_slot_id: i32) -> Ptr<Self> {
        self.output_construct(constructor, args, args.register_count(), feedback_slot_id);
        self.p()
    }

    /// Call the Construct operator for use with a spread. The accumulator holds
    /// the |new_target|. The |constructor| is in a register and arguments are in
    /// |args|. The final argument must be a spread.
    pub unsafe fn construct_with_spread(
        &self,
        constructor: Register,
        args: RegisterList,
        feedback_slot_id: i32,
    ) -> Ptr<Self> {
        self.output_construct_with_spread(constructor, args, args.register_count(), feedback_slot_id);
        self.p()
    }

    /// Call the Construct operator, forwarding all arguments passed to the current
    /// interpreted frame, including the receiver. The accumulator holds the
    /// |new_target|. The |constructor| is in a register.
    pub unsafe fn construct_forward_all_args(&self, constructor: Register, feedback_slot_id: i32) -> Ptr<Self> {
        self.output_construct_forward_all_args(constructor, feedback_slot_id);
        self.p()
    }

    /// Call the runtime function with |function_id| and arguments |args|.
    pub unsafe fn call_runtime_with_args(&self, function_id: FunctionId, args: RegisterList) -> Ptr<Self> {
        rt::dcheck!(1 == Runtime::function_for_id(function_id).result_size);
        rt::dcheck!(Bytecodes::size_for_unsigned_operand(function_id as u32) as u8 <= OperandSize::Short as u8);
        self.update_max_arguments(args.register_count());
        if IntrinsicsHelper::is_supported(function_id) {
            let intrinsic_id = IntrinsicsHelper::from_runtime_id(function_id);
            self.output_invoke_intrinsic(intrinsic_id as i32, args, args.register_count());
        } else {
            self.output_call_runtime(function_id as i32, args, args.register_count());
        }
        self.p()
    }

    /// Call the runtime function with |function_id| with single argument |arg|.
    pub unsafe fn call_runtime_with_arg(&self, function_id: FunctionId, arg: Register) -> Ptr<Self> {
        self.call_runtime_with_args(function_id, RegisterList::with_register(arg))
    }

    /// Call the runtime function with |function_id| with no arguments.
    pub unsafe fn call_runtime(&self, function_id: FunctionId) -> Ptr<Self> {
        self.call_runtime_with_args(function_id, RegisterList::new())
    }

    /// Call the runtime function with |function_id| and arguments |args|, that
    /// returns a pair of values. The return values will be returned in
    /// |return_pair|.
    pub unsafe fn call_runtime_for_pair(
        &self,
        function_id: FunctionId,
        args: RegisterList,
        return_pair: RegisterList,
    ) -> Ptr<Self> {
        rt::dcheck!(2 == Runtime::function_for_id(function_id).result_size);
        rt::dcheck!(Bytecodes::size_for_unsigned_operand(function_id as u32) as u8 <= OperandSize::Short as u8);
        rt::dcheck!(2 == return_pair.register_count());
        self.update_max_arguments(args.register_count());
        self.output_call_runtime_for_pair(function_id as u16, args, args.register_count(), return_pair);
        self.p()
    }

    /// Call the runtime function with |function_id| with single argument |arg|
    /// that returns a pair of values. The return values will be returned in
    /// |return_pair|.
    pub unsafe fn call_runtime_for_pair_register(
        &self,
        function_id: FunctionId,
        arg: Register,
        return_pair: RegisterList,
    ) -> Ptr<Self> {
        self.call_runtime_for_pair(function_id, RegisterList::with_register(arg), return_pair)
    }

    /// Call the JS runtime function with |context_index| and arguments |args|,
    /// with no receiver as it is implicitly set to undefined.
    pub unsafe fn call_js_runtime(&self, context_index: i32, args: RegisterList) -> Ptr<Self> {
        self.update_max_arguments(args.register_count());
        self.output_call_js_runtime(context_index, args, args.register_count());
        self.p()
    }

    /// Deletes property from an object. This expects that accumulator contains
    /// the key to be deleted and the register contains a reference to the object.
    pub unsafe fn delete(&self, object: Register, language_mode: LanguageMode) -> Ptr<Self> {
        if matches!(language_mode, LanguageMode::Sloppy) {
            self.output_delete_property_sloppy(object);
        } else {
            rt::dcheck!(matches!(language_mode, LanguageMode::Strict));
            self.output_delete_property_strict(object);
        }
        self.p()
    }

    /// Gets a constant pool entry.
    pub unsafe fn get_constant_pool_entry(&self, raw_string: Ptr<AstRawString>) -> usize {
        self.constant_array_builder().insert_ast_raw_string(raw_string)
    }

    pub unsafe fn get_constant_pool_entry_ast_cons_string(&self, cons_string: Ptr<AstConsString>) -> usize {
        self.constant_array_builder().insert_ast_cons_string(cons_string)
    }

    pub unsafe fn get_constant_pool_entry_ast_bigint(&self, bigint: AstBigInt) -> usize {
        self.constant_array_builder().insert_ast_bigint(bigint)
    }

    pub unsafe fn get_constant_pool_entry_scope(&self, scope: Ptr<Scope>) -> usize {
        self.constant_array_builder().insert_scope(scope)
    }

    pub unsafe fn get_constant_pool_entry_f64(&self, number: f64) -> usize {
        self.constant_array_builder().insert_f64(number)
    }

    pub unsafe fn async_iterator_symbol_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_async_iterator_symbol()
    }

    pub unsafe fn class_fields_symbol_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_class_fields_symbol()
    }

    pub unsafe fn empty_array_boilerplate_description_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_empty_array_boilerplate_description()
    }

    pub unsafe fn empty_fixed_array_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_empty_fixed_array()
    }

    pub unsafe fn empty_object_boilerplate_description_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_empty_object_boilerplate_description()
    }

    pub unsafe fn interpreter_trampoline_symbol_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_interpreter_trampoline_symbol()
    }

    pub unsafe fn iterator_symbol_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_iterator_symbol()
    }

    pub unsafe fn nan_constant_pool_entry(&self) -> usize { self.constant_array_builder().insert_nan() }

    /// Allocates a new jump table of given |size| and |case_value_base| in the
    /// constant pool.
    pub unsafe fn allocate_jump_table(&self, size: i32, case_value_base: i32) -> Ptr<BytecodeJumpTable> {
        rt::dcheck!(size > 0);
        rt::dcheck!(!self.remainder_of_block_is_dead());
        let constant_pool_index = self.constant_array_builder().insert_jump_table(size as usize);
        self.zone().make(BytecodeJumpTable::new(constant_pool_index, size, case_value_base, self.zone()))
    }

    pub unsafe fn trim_jump_table(&self, jump_table: Ptr<BytecodeJumpTable>, size: i32) {
        if size == jump_table.size() {
            return;
        }
        self.bytecode_array_writer.patch_jump_table_size(jump_table, size);
    }

    /// Allocates a slot in the constant pool which can later be set.
    pub unsafe fn allocate_deferred_constant_pool_entry(&self) -> usize {
        self.constant_array_builder().insert_deferred()
    }

    /// Sets the deferred value into an allocated constant pool entry.
    pub unsafe fn set_deferred_constant_pool_entry(&self, entry: usize, object: Handle<Object>) {
        self.constant_array_builder().set_deferred_at(entry, object);
    }

    pub unsafe fn register_is_valid(&self, reg: Register) -> bool {
        if !reg.is_valid() {
            return false;
        }
        if reg.is_current_context() || reg.is_function_closure() {
            true
        } else if reg.is_parameter() {
            let parameter_index = reg.to_parameter_index();
            parameter_index >= 0 && parameter_index < self.parameter_count() as i32
        } else if reg.index() < self.fixed_register_count() {
            true
        } else {
            self.register_allocator().register_is_live(reg)
        }
    }

    pub unsafe fn register_list_is_valid(&self, reg_list: RegisterList) -> bool {
        if reg_list.register_count() == 0 {
            reg_list.first_register().eq(Register::new(0))
        } else {
            let first_reg_index = reg_list.first_register().index();
            for i in 0..reg_list.register_count() {
                if !self.register_is_valid(Register::new(first_reg_index.wrapping_add(i))) {
                    return false;
                }
            }
            true
        }
    }

    /// Returns the raw operand value for the given register or register list.
    pub unsafe fn get_input_register_operand(&self, mut reg: Register) -> u32 {
        rt::dcheck!(self.register_is_valid(reg));
        if !self.register_optimizer.is_null() {
            reg = self.register_optimizer.get_input_register(reg);
        }
        reg.to_operand() as u32
    }

    pub unsafe fn get_output_register_operand(&self, reg: Register) -> u32 {
        rt::dcheck!(self.register_is_valid(reg));
        if !self.register_optimizer.is_null() {
            self.register_optimizer.prepare_output_register(reg);
        }
        reg.to_operand() as u32
    }

    pub unsafe fn get_input_output_register_operand(&self, reg: Register) -> u32 {
        rt::dcheck!(self.register_is_valid(reg));
        if !self.register_optimizer.is_null() {
            self.register_optimizer.prepare_output_register(reg);
            rt::dcheck!(reg.eq(self.register_optimizer.get_input_register(reg)));
        }
        reg.to_operand() as u32
    }

    pub unsafe fn get_input_register_list_operand(&self, mut reg_list: RegisterList) -> u32 {
        rt::dcheck!(self.register_list_is_valid(reg_list));
        if !self.register_optimizer.is_null() {
            reg_list = self.register_optimizer.get_input_register_list(reg_list);
        }
        reg_list.first_register().to_operand() as u32
    }

    pub unsafe fn get_output_register_list_operand(&self, reg_list: RegisterList) -> u32 {
        rt::dcheck!(self.register_list_is_valid(reg_list));
        if !self.register_optimizer.is_null() {
            self.register_optimizer.prepare_output_register_list(reg_list);
        }
        reg_list.first_register().to_operand() as u32
    }

    pub unsafe fn emit_function_start_source_position(&self, position: i32) {
        self.bytecode_array_writer.set_function_entry_source_position(position);
        // Force an expression position to make sure we have one. If the next bytecode
        // overwrites it, it’s fine since it would mean we have a source position
        // anyway.
        self.latest_source_info.force_expression_position(position);
    }
}

pub unsafe fn print_to_boolean_mode(os: Ptr<ostream>, mode: Ptr<ToBooleanMode>) -> Ptr<ostream> {
    match *mode {
        ToBooleanMode::AlreadyBoolean => print_str(os, c"AlreadyBoolean".p()),
        ToBooleanMode::ConvertToBoolean => print_str(os, c"ConvertToBoolean".p()),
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
