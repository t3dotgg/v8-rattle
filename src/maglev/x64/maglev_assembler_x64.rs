// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/x64/maglev-assembler-x64-inl.h, src/maglev/x64/maglev-assembler-x64.cc

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    BOUNDED_SIZE_SHIFT, HEAP_OBJECT_TAG, WEAK_HEAP_OBJECT_TAG, smi_values_are31_bits, smi_values_are32_bits,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::iterator::ne_iterator;
use crate::lib::ranges::{eq_iterator, transform_view, transform_view_iterator};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_603_VALUE, source_location};
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::BitField;
use crate::src::base::iterator::{iterator_range, make_iterator_range, reversed};
use crate::src::base::logging::{check, check_le, unreachable};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::macro_assembler::ComparisonMode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, EmitMov, Immediate, Operand, RoundingMode, ScaleFactor, negate_condition,
};
use crate::src::codegen::x64::macro_assembler_x64::{
    MacroAssembler, StackLimitKind, field_mem_operand, field_operand, field_operand_register,
};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER, JS_FUNCTION_REGISTER, RAX, RBP, RBX, RETURN_REGISTER0,
    ROOT_REGISTER, RSP, Register, SCRATCH_DOUBLE_REG, SCRATCH_REGISTER, XMMRegister,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, DOUBLE_SIZE, HOLE_NAN_UPPER32, STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES,
    SYSTEM_POINTER_SIZE, TAGGED_SIZE, TypedArrayAccessMode, UNDEFINED_NAN_UPPER32,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::copies::lib::iterator::ne_register;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::frames::{StackFrame, StackFrameType};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::maglev::maglev_assembler;
use crate::src::maglev::maglev_assembler::{
    CharCodeMaskMode, MaglevAssembler, MapCompare, RepeatIterator, SaveRegisterStateForCall, StackSlot,
    TemporaryRegisterScopeBase, TemporaryRegisterScopeBaseSavedData, ZoneLabelRef, allocate_builtin,
    allocate_slow_plain_i32, allocate_slow_plain_register, space_allocation_limit_address,
    space_allocation_top_address,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::to_register;
use crate::src::maglev::maglev_code_generator::{Move, MoveRegister};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallKnownBuiltin, CallKnownJSFunction,
    CallSelf, CheckTypedArrayValid, ConstInput, HeapConstant, Input, Opcode, RegisterSnapshot, RootConstant,
    SmiConstant, StackArgsClosure, ValueNode,
};
use crate::src::objects::contexts::{ContextCell, ContextCellState};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    InstanceType, LAST_STRING_TYPE, SEQ_ONE_BYTE_STRING_TAG, STRING_MAP_ENCODING_MASK,
    STRING_REPRESENTATION_AND_ENCODING_MASK, TWO_BYTE_STRING_MAP_BIT, UniqueMapRangeOfStringType,
};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::map::Map;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, SlicedString, String, ThinString};
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::codegen::assembler::AssemblerBase, src::codegen::cpu_features::CpuFeature,
    src::codegen::cpu_features::CpuFeatures,
};

#[inline]
pub unsafe fn condition_for_float64(operation: Operation) -> Condition {
    match operation {
        Operation::Equal | Operation::StrictEqual => Condition::Equal,
        Operation::LessThan => Condition::Below,
        Operation::LessThanOrEqual => Condition::BelowEqual,
        Operation::GreaterThan => Condition::Above,
        Operation::GreaterThanOrEqual => Condition::AboveEqual,
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn condition_for_nan() -> Condition { Condition::ParityEven }

#[inline]
pub unsafe fn scale_factor_from_int(n: i32) -> ScaleFactor {
    match n {
        1 => ScaleFactor::Times1,
        2 => ScaleFactor::Times2,
        4 => ScaleFactor::Times4,
        8 => ScaleFactor::Times8,
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScope {
    pub masm: Ptr<MaglevAssembler>,
    pub prev_scope: Ptr<TemporaryRegisterScope>,
    pub available: RegListBase<Register>,
    pub available_double: RegListBase<XMMRegister>,
    pub has_scratch_register: bool,
    pub has_double_scratch_register: bool,
}

impl TemporaryRegisterScope {
    #[inline]
    pub unsafe fn destroy(&self) { TemporaryRegisterScopeBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScopeSavedData {
    pub base: TemporaryRegisterScopeBaseSavedData,
    pub has_scratch_register: bool,
    pub has_double_scratch_register: bool,
}

rt::derives!(TemporaryRegisterScopeSavedData, base: TemporaryRegisterScopeBaseSavedData);

impl TemporaryRegisterScope {
    #[inline]
    pub unsafe fn construct(&self, masm: Ptr<MaglevAssembler>) {
        TemporaryRegisterScopeBase::construct(self, masm);
        self.m().has_scratch_register =
            if !self.prev_scope.is_null() { self.prev_scope.has_scratch_register } else { true };
        self.m().has_double_scratch_register =
            if !self.prev_scope.is_null() { self.prev_scope.has_double_scratch_register } else { true };
    }

    #[inline]
    pub unsafe fn construct_with_saved_data(
        &self,
        masm: Ptr<MaglevAssembler>,
        saved_data: Ptr<TemporaryRegisterScopeSavedData>,
    ) {
        TemporaryRegisterScopeBase::construct_with_saved_data(self, masm, saved_data.base);
        self.m().has_scratch_register = saved_data.has_scratch_register;
        self.m().has_double_scratch_register = saved_data.has_double_scratch_register;
    }

    #[inline]
    pub unsafe fn acquire_scratch(&self) -> Register {
        check!(self.has_scratch_register, c"has_scratch_register_");
        self.m().has_scratch_register = false;
        SCRATCH_REGISTER
    }

    #[inline]
    pub unsafe fn acquire_scratch_double(&self) -> XMMRegister {
        check!(self.has_double_scratch_register, c"has_double_scratch_register_");
        self.m().has_double_scratch_register = false;
        SCRATCH_DOUBLE_REG
    }

    #[inline]
    pub unsafe fn include_scratch(&self, reg: Register) {
        // DCHECK_EQ(reg, SCRATCH_REGISTER);
        self.m().has_scratch_register = true;
    }

    #[inline]
    pub unsafe fn copy_for_defer(&self) -> TemporaryRegisterScopeSavedData {
        TemporaryRegisterScopeSavedData {
            base: self.copy_for_defer_base(),
            has_scratch_register: self.has_scratch_register,
            has_double_scratch_register: self.has_double_scratch_register,
        }
    }

    #[inline]
    pub unsafe fn reset_to_default_impl(&self) {
        self.m().has_scratch_register = true;
        self.m().has_double_scratch_register = true;
    }
}

impl rt::Destroy for TemporaryRegisterScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemporaryRegisterScope) { TemporaryRegisterScope::destroy(&*this) }
}

rt::derives!(TemporaryRegisterScope as TemporaryRegisterScopeBase);

impl MapCompare {
    #[inline]
    pub unsafe fn new(masm: Ptr<MaglevAssembler>, object: Register, map_count: usize) -> Self {
        let mut this = Self { masm, object, map_count, map: RegisterBase::no_reg() };
        if this.map_count != 1 {
            this.map = this.masm.scratch_register_scope().acquire();
            this.masm.load_map(this.map, this.object);
        }
        this
    }

    #[inline]
    pub unsafe fn generate(&self, map: Handle_2<Map>, cond: Condition, if_true: Ptr<Label>, distance: LabelDistance) {
        if self.map_count == 1 {
            self.masm.cmp_operand_object(
                field_operand(self.object, offset_of!(HeapObject, map) as i32),
                Handle::from_handle(map),
            );
            self.masm.jump_if(cond, if_true, distance);
        } else {
            self.masm.compare_tagged_and_jump_if_heap_object(
                self.map,
                Handle_2::from_handle(map),
                cond,
                if_true,
                distance,
            );
        }
    }

    #[inline]
    pub unsafe fn get_map(&self) -> Register {
        if self.map_count == 1 {
            // DCHECK_EQ(map, Register::no_reg());
            // Load the map; the object is in register_for_map_compare. This
            // avoids loading the map in the fast path of CheckMapsWithMigration.
            self.masm.load_map(SCRATCH_REGISTER, self.object);
            SCRATCH_REGISTER
        } else {
            self.map
        }
    }

    /// For counting the temporaries needed by the above operations:
    #[inline]
    pub unsafe fn temporary_count(map_count: usize) -> i32 { if map_count == 1 { 0 } else { 1 } }
}

#[inline]
pub unsafe fn push_input(masm: Ptr<MaglevAssembler>, input: ConstInput) {
    if input.operand().is_constant() {
        input.node().load_to_register(masm, SCRATCH_REGISTER);
        masm.push::<_, PushAllHelper<Register>>(SCRATCH_REGISTER);
    } else {
        // TODO(leszeks): Consider special casing the value. (Toon: could possibly
        // be done through Input directly?)
        let operand = AllocatedOperand::cast_instruction_operand(input.operand());
        if operand.is_register() {
            masm.push::<_, PushAllHelper<Register>>(operand.get_register());
        } else {
            rt::dcheck!(InstructionOperand::is_stack_slot(&operand));
            masm.push::<_, PushAllHelper<Operand>>(masm.get_stack_slot(operand));
        }
    }
}

#[inline]
pub unsafe fn push_iterator<T: Copy>(masm: Ptr<MaglevAssembler>, range: transform_view<T>)
where
    transform_view_iterator<T>: Deref,
{
    let begin = range.begin();
    let end = range.end();
    while !eq_iterator(begin, end) {
        let value = <transform_view_iterator<T> as Deref>::deref(&begin);
        masm.push::<_, PushAllHelperInput>(value);
        begin.inc();
    }
}

pub trait Deref: Sized {
    unsafe fn deref(&self) -> Input;
}

#[inline]
pub unsafe fn push_iterator_reverse<T: Copy>(
    masm: Ptr<MaglevAssembler>,
    mut range: iterator_range<transform_view_iterator<T>>,
) where
    transform_view_iterator<T>: Deref,
{
    let range_2 = reversed(range.p());
    let begin = range_2.begin();
    let end = range_2.end();
    while ne_iterator(begin, end) {
        let item = begin.deref();
        masm.push::<_, PushAllHelperInput>(item);
        begin.inc();
    }
}

#[inline]
pub unsafe fn push_iterator_reverse_maglev_assembler<T: Copy>(
    masm: Ptr<MaglevAssembler>,
    mut range: iterator_range<transform_view_iterator<ArgsFromToClosure<4, T>>>,
    args: iterator_range<RepeatIterator>,
) {
    PushAllHelper::<iterator_range<RepeatIterator>>::push_reverse(masm, args);
    let range_2 = reversed(range.p());
    let begin = range_2.begin();
    let end = range_2.end();
    while ne_iterator(begin, end) {
        let item = begin.deref();
        masm.push::<_, PushAllHelperInput>(item);
        begin.inc();
    }
}

#[inline]
pub unsafe fn push_iterator_reverse_register(masm: Ptr<MaglevAssembler>, range: iterator_range<RepeatIterator>) {
    let range_2 = reversed(range);
    let begin = range_2.begin_2();
    let end = range_2.end_2();
    while ne_register(begin, end) {
        let item = begin.deref();
        masm.push::<_, PushAllHelper<Register>>(item);
        begin.inc();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperInputRegister<Args1> {
    pub _empty: u8,
    pub _of: PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperInputI32<Args1> {
    pub _empty: u8,
    pub _of: PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperInput {
    pub _empty: u8,
}

impl PushAllHelperInput {
    #[inline]
    pub unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Input) { push_input(masm, ConstInput::new(arg)); }
}

impl<T: Copy> PushAllHelperInputRegister<transform_view<ArgsFromToClosure<4, T>>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: Ptr<MaglevAssembler>,
        arg: Input,
        args: transform_view<ArgsFromToClosure<4, T>>,
        args_2: iterator_range<RepeatIterator>,
    ) {
        PushAllHelper2::<transform_view<ArgsFromToClosure<4, T>>, iterator_range<RepeatIterator>>::push_reverse(
            masm, args, args_2,
        );
        push_input(masm, ConstInput::new(arg));
    }
}

impl<const N: usize, T: Copy> PushAllHelperInputI32<transform_view<ArgsFromToClosure<N, T>>> {
    #[inline]
    pub unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: Input, args: transform_view<ArgsFromToClosure<N, T>>)
    where
        transform_view_iterator<ArgsFromToClosure<N, T>>: Deref,
    {
        PushAllHelper::<transform_view<ArgsFromToClosure<N, T>>>::push_reverse(masm, args);
        push_input(masm, ConstInput::new(arg));
    }
}

rt::forward!(PushAllHelperInput as PushWithMasm<Input>: push(masm: Ptr<MaglevAssembler>, arg: Input) = Self::push);

impl<T: Copy> PushReverseInput<Input, transform_view<ArgsFromToClosure<4, T>>, iterator_range<RepeatIterator>>
    for PushAllHelperInputRegister<transform_view<ArgsFromToClosure<4, T>>>
{
    #[inline(always)]
    unsafe fn push_reverse(
        masm: Ptr<MaglevAssembler>,
        arg: Input,
        args: transform_view<ArgsFromToClosure<4, T>>,
        args_2: iterator_range<RepeatIterator>,
    ) {
        PushAllHelperInputRegister::<transform_view<ArgsFromToClosure<4, T>>>::push_reverse(masm, arg, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper<Args0> {
    pub _empty: u8,
    pub _of: PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper2<Args0, Args1> {
    pub _empty: u8,
    pub _of: PhantomData<(Args0, Args1)>,
}

pub type PushAllHelperI32 =
    PushAllHelper2<transform_view<ArgsFromToClosure<4, CallKnownJSFunction>>, iterator_range<RepeatIterator>>;

pub type PushAllHelperI32_2 =
    PushAllHelper2<transform_view<ArgsFromToClosure<4, CallSelf>>, iterator_range<RepeatIterator>>;

pub type PushAllHelperI32_3 =
    PushAllHelper2<transform_view<ArgsFromToClosure<4, CallKnownBuiltin>>, iterator_range<RepeatIterator>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperFunctionTemplateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper3<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: PhantomData<(Args0, Args1, Args2)>,
}

pub type PushAllHelperSmi = PushAllHelper3<TaggedSmi, Handle_2<FeedbackVector>, transform_view<StackArgsClosure>>;

pub type PushAllHelperTaggedIndex =
    PushAllHelper3<TaggedTaggedIndex, Handle_2<FeedbackVector>, transform_view<StackArgsClosure>>;

impl<T: Copy> PushAllHelper<transform_view<T>> {
    #[inline]
    pub unsafe fn push_i32(masm: Ptr<MaglevAssembler>, arg: transform_view<T>)
    where
        transform_view_iterator<T>: Deref,
    {
        push_iterator(masm, arg);
    }

    #[inline]
    pub unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: transform_view<T>)
    where
        transform_view_iterator<T>: Deref,
    {
        push_iterator_reverse(masm, make_iterator_range(arg.begin(), arg.end()));
    }
}

impl<T: Copy> PushAllHelper<Handle_2<T>> {
    #[inline]
    pub unsafe fn push_handle(masm: Ptr<MaglevAssembler>, arg: Handle_2<T>) {
        MacroAssembler::push_heap_object(&*masm, Handle_2::from_handle(arg));
    }
}

impl PushAllHelperFunctionTemplateInfo {
    #[inline]
    pub unsafe fn push(
        masm: Ptr<MaglevAssembler>,
        arg: Handle_2<FunctionTemplateInfo>,
        args: Register,
        args_2: Register,
        args_3: Register,
    ) {
        MacroAssembler::push_heap_object(&*masm, Handle_2::from_handle(arg));
        PushAllHelper3::<Register, Register, Register>::push(masm, args, args_2, args_3);
    }
}

impl PushAllHelper2<Handle_2<SharedFunctionInfo>, Handle_2<FeedbackCell>> {
    #[inline]
    pub unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Handle_2<SharedFunctionInfo>, args: Handle_2<FeedbackCell>) {
        MacroAssembler::push_heap_object(&*masm, Handle_2::from_handle(arg));
        PushAllHelper::push_handle(masm, args);
    }
}

impl<Args0: Copy> PushAllHelper<Args0> {
    #[inline]
    pub unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Args0)
    where
        MacroAssembler: Push<Args0>,
    {
        <MacroAssembler as Push<Args0>>::push(&*masm, arg);
    }
}

impl<Args1: Copy> PushAllHelper2<Register, Args1> {
    #[inline]
    pub unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Register, args: Args1)
    where
        PushAllHelper<Args1>: PushWithMasm<Args1>,
    {
        MacroAssembler::push_register(&*masm, arg);
        <PushAllHelper<Args1> as PushWithMasm<Args1>>::push(masm, args);
    }
}

impl PushAllHelper3<Register, Register, Register> {
    #[inline]
    pub unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Register, args: Register, args_2: Register) {
        MacroAssembler::push_register(&*masm, arg);
        PushAllHelper2::<Register, Register>::push(masm, args, args_2);
    }
}

impl<T: Copy> PushAllHelper2<transform_view<ArgsFromToClosure<4, T>>, iterator_range<RepeatIterator>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: Ptr<MaglevAssembler>,
        arg: transform_view<ArgsFromToClosure<4, T>>,
        args: iterator_range<RepeatIterator>,
    ) {
        push_iterator_reverse_maglev_assembler(masm, make_iterator_range(arg.begin(), arg.end()), args);
    }
}

impl PushAllHelper<iterator_range<RepeatIterator>> {
    #[inline]
    pub unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: iterator_range<RepeatIterator>) {
        push_iterator_reverse_register(masm, arg);
    }
}

impl PushAllHelper2<Handle_2<FeedbackVector>, transform_view<StackArgsClosure>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: Ptr<MaglevAssembler>,
        arg: Handle_2<FeedbackVector>,
        args: transform_view<StackArgsClosure>,
    ) {
        PushAllHelper::<transform_view<StackArgsClosure>>::push_reverse(masm, args);
        masm.push::<_, PushAllHelper<Handle_2<FeedbackVector>>>(arg);
    }
}

impl PushAllHelper<Handle_2<FeedbackVector>> {
    #[inline]
    pub unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: Handle_2<FeedbackVector>) {
        masm.push::<_, PushAllHelper<Handle_2<FeedbackVector>>>(arg);
    }
}

impl<Args0: Copy> PushAllHelper3<Args0, Handle_2<FeedbackVector>, transform_view<StackArgsClosure>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: Ptr<MaglevAssembler>,
        arg: Args0,
        args: Handle_2<FeedbackVector>,
        args_2: transform_view<StackArgsClosure>,
    ) where
        PushAllHelper<Args0>: PushWithMasm<Args0>,
    {
        PushAllHelper2::<Handle_2<FeedbackVector>, transform_view<StackArgsClosure>>::push_reverse(masm, args, args_2);
        masm.push::<_, PushAllHelper<Args0>>(arg);
    }
}

pub trait Push<T>: Sized {
    unsafe fn push(&self, index: T);
}

pub trait PushWithMasm<Args0>: Sized {
    unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Args0);
}

impl<T: Copy> PushWithMasm<transform_view<T>> for PushAllHelper<transform_view<T>>
where
    transform_view_iterator<T>: Deref,
{
    #[inline(always)]
    unsafe fn push(masm: Ptr<MaglevAssembler>, arg: transform_view<T>) {
        PushAllHelper::<transform_view<T>>::push_i32(masm, arg)
    }
}

impl<T: Copy> PushWithMasm<Handle_2<T>> for PushAllHelper<Handle_2<T>> {
    #[inline(always)]
    unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Handle_2<T>) {
        PushAllHelper::<Handle_2<T>>::push_handle(masm, arg)
    }
}

rt::forward!(PushAllHelper2<Handle_2<SharedFunctionInfo>, Handle_2<FeedbackCell>> as PushWithMasmRegister<Handle_2<SharedFunctionInfo>, Handle_2<FeedbackCell>>: push(masm: Ptr<MaglevAssembler>, arg: Handle_2<SharedFunctionInfo>, args: Handle_2<FeedbackCell>) = Self::push);
rt::forward!(PushAllHelper<Operand> as PushWithMasm<Operand>: push(masm: Ptr<MaglevAssembler>, arg: Operand) = Self::push);
rt::forward!(PushAllHelper<Register> as PushWithMasm<Register>: push(masm: Ptr<MaglevAssembler>, arg: Register) = Self::push);
rt::forward!(PushAllHelper<TaggedSmi> as PushWithMasm<TaggedSmi>: push(masm: Ptr<MaglevAssembler>, arg: TaggedSmi) = Self::push);
rt::forward!(PushAllHelper<TaggedTaggedIndex> as PushWithMasm<TaggedTaggedIndex>: push(masm: Ptr<MaglevAssembler>, arg: TaggedTaggedIndex) = Self::push);

impl<Args1: Copy> PushWithMasmRegister<Register, Args1> for PushAllHelper2<Register, Args1>
where
    PushAllHelper<Args1>: PushWithMasm<Args1>,
{
    #[inline(always)]
    unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Register, args: Args1) {
        PushAllHelper2::<Register, Args1>::push(masm, arg, args)
    }
}

impl<T: Copy> PushReverse<transform_view<T>> for PushAllHelper<transform_view<T>>
where
    transform_view_iterator<T>: Deref,
{
    #[inline(always)]
    unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: transform_view<T>) {
        PushAllHelper::<transform_view<T>>::push_reverse(masm, arg)
    }
}

rt::forward!(PushAllHelper<Handle_2<FeedbackVector>> as PushReverse<Handle_2<FeedbackVector>>: push_reverse(masm: Ptr<MaglevAssembler>, arg: Handle_2<FeedbackVector>) = Self::push_reverse);

impl<Args0: Copy> PushReverseInput<Args0, Handle_2<FeedbackVector>, transform_view<StackArgsClosure>>
    for PushAllHelper3<Args0, Handle_2<FeedbackVector>, transform_view<StackArgsClosure>>
where
    PushAllHelper<Args0>: PushWithMasm<Args0>,
{
    #[inline(always)]
    unsafe fn push_reverse(
        masm: Ptr<MaglevAssembler>,
        arg: Args0,
        args: Handle_2<FeedbackVector>,
        args_2: transform_view<StackArgsClosure>,
    ) {
        PushAllHelper3::<Args0, Handle_2<FeedbackVector>, transform_view<StackArgsClosure>>::push_reverse(
            masm, arg, args, args_2,
        )
    }
}

pub trait PushWithMasmRegister<Args0, Args1>: Sized {
    unsafe fn push(masm: Ptr<MaglevAssembler>, arg: Args0, args: Args1);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn push<T0: Copy, T: Copy>(&self, vals: T0)
    where
        T: PushWithMasm<T0>,
    {
        <T as PushWithMasm<T0>>::push(self.p(), vals);
    }

    #[inline]
    pub unsafe fn push_2<T0: Copy, T1: Copy>(&self, vals: T0, vals_2: T1)
    where
        PushAllHelper2<T0, T1>: PushWithMasmRegister<T0, T1>,
    {
        <PushAllHelper2<T0, T1> as PushWithMasmRegister<T0, T1>>::push(self.p(), vals, vals_2);
    }

    #[inline]
    pub unsafe fn push_reverse<T0: Copy>(&self, vals: T0)
    where
        PushAllHelper<T0>: PushReverse<T0>,
    {
        <PushAllHelper<T0> as PushReverse<T0>>::push_reverse(self.p(), vals);
    }

    #[inline]
    pub unsafe fn push_reverse_2<T0: Copy, T1: Copy, T2: Copy, T: Copy>(&self, vals: T0, vals_2: T1, vals_3: T2)
    where
        T: PushReverseInput<T0, T1, T2>,
    {
        <T as PushReverseInput<T0, T1, T2>>::push_reverse(self.p(), vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn push_reverse_i32<const N: usize, T: Copy>(
        &self,
        vals: Input,
        vals_2: transform_view<ArgsFromToClosure<N, T>>,
    ) where
        transform_view_iterator<ArgsFromToClosure<N, T>>: Deref,
    {
        PushAllHelperInputI32::<transform_view<ArgsFromToClosure<N, T>>>::push_reverse(self.p(), vals, vals_2);
    }

    #[inline]
    pub unsafe fn move_repr<Dest: Copy, Source: Copy>(&self, repr: MachineRepresentation, dst: Dest, src: Source)
    where
        Assembler: EmitMov<Dest, Source>,
    {
        match repr {
            MachineRepresentation::Word32 => {
                self.movl::<Dest, Source>(dst, src);
            }
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::Word64 => {
                Assembler::movq::<Dest, Source>(self, dst, src);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn push_register(
        &self,
        vals: Handle_2<FunctionTemplateInfo>,
        vals_2: Register,
        vals_3: Register,
        vals_4: Register,
    ) {
        PushAllHelperFunctionTemplateInfo::push(self.p(), vals, vals_2, vals_3, vals_4);
    }
}

pub trait PushReverseInput<Args0, Args1, Args2>: Sized {
    unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: Args0, args: Args1, args_2: Args2);
}

pub trait PushReverse<Args0>: Sized {
    unsafe fn push_reverse(masm: Ptr<MaglevAssembler>, arg: Args0);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn bind_jump_target(&self, label: Ptr<Label>) { MacroAssembler::bind_jump_target(self, label); }

    #[inline]
    pub unsafe fn bind_block(&self, block: Ptr<BasicBlock>) { self.bind(block.label()); }

    /// Returns the condition code satisfied if tagging is successful. Only use
    /// this when smi_values_are31_bits(); otherwise use SmiTag(dst, src).
    #[inline]
    pub unsafe fn try_smi_tag_int32(&self, dst: Register, src: Register) -> Condition {
        check!(!smi_values_are32_bits(), c"!SmiValuesAre32Bits()");
        self.move_2_registers(dst, src);
        self.addl::<Register, Register>(dst, dst);
        Condition::NO_OVERFLOW
    }

    /// Try to smi-tag {obj}. Result is thrown away. Only use this when
    /// smi_values_are31_bits().
    #[inline]
    pub unsafe fn check_int32_is_smi(&self, obj: Register, fail: Ptr<Label>, mut scratch: Register) {
        check!(!smi_values_are32_bits(), c"!SmiValuesAre32Bits()");
        if scratch.eq(RegisterBase::<Register>::no_reg().base) {
            scratch = SCRATCH_REGISTER;
        }
        self.movl::<Register, Register>(scratch, obj);
        self.addl::<Register, Register>(scratch, scratch);
        self.jump_if(Condition::OVERFLOW, fail, LabelDistance::Far);
    }

    /// Add/Subtract a constant (not smi tagged) to a smi. Jump to {fail} if the
    /// result doesn't fit.
    #[inline]
    pub unsafe fn smi_add_constant_register(
        &self,
        dst: Register,
        src: Register,
        value: i32,
        fail: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.move_2_registers(dst, src);
        if value != 0 {
            if smi_values_are31_bits() {
                self.addl::<Register, Immediate>(dst, Immediate::from_smi(Smi::from_int(value)));
            } else {
                // DCHECK(!are_aliased(dst, SCRATCH_REGISTER));
                self.move_register_smi(SCRATCH_REGISTER, Smi::from_int(value));
                self.addq::<Register, Register>(dst, SCRATCH_REGISTER);
            }
            self.jump_if(Condition::OVERFLOW, fail, distance);
        }
    }

    #[inline]
    pub unsafe fn smi_sub_constant_register(
        &self,
        dst: Register,
        src: Register,
        value: i32,
        fail: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.move_2_registers(dst, src);
        if value != 0 {
            if smi_values_are31_bits() {
                self.subl::<Register, Immediate>(dst, Immediate::from_smi(Smi::from_int(value)));
            } else {
                // DCHECK(!are_aliased(dst, SCRATCH_REGISTER));
                self.move_register_smi(SCRATCH_REGISTER, Smi::from_int(value));
                self.subq_ps::<Register, Register>(dst, SCRATCH_REGISTER);
            }
            self.jump_if(Condition::OVERFLOW, fail, distance);
        }
    }

    #[inline]
    pub unsafe fn move_heap_number(&self, dst: Register, value: f64) { self.movq_heap_number(dst, value); }

    #[inline]
    pub unsafe fn is_root_constant(&self, input: Input, root_index: RootIndex) -> Condition {
        if input.operand().is_register() {
            self.compare_root_register(to_register(input.operand()), root_index, ComparisonMode::Default);
        } else {
            rt::dcheck!(input.operand().is_stack_slot());
            self.compare_root(self.to_mem_operand(input.operand()), root_index);
        }
        Condition::Equal
    }

    #[inline]
    pub unsafe fn get_frame_pointer(&self) -> Register { RBP }

    #[inline]
    pub unsafe fn get_stack_slot(&self, operand: AllocatedOperand) -> Operand {
        rt::local!(v = Operand::construct(RBP, self.get_frame_pointer_offset_for_stack_slot(operand)));
        *v
    }

    #[inline]
    pub unsafe fn to_mem_operand(&self, operand: Ptr<InstructionOperand>) -> Operand {
        self.get_stack_slot(AllocatedOperand::cast_instruction_operand(operand))
    }

    #[inline]
    pub unsafe fn build_typed_array_data_pointer(&self, data_pointer: Register, object: Register) {
        // DCHECK_NE(data_pointer, object);
        self.load_external_pointer_field(
            data_pointer,
            field_operand(object, offset_of!(JSTypedArray, external_pointer) as i32),
        );
        if JSTypedArray::MAX_SIZE_IN_HEAP == 0 {
            return;
        }
        let base = SCRATCH_REGISTER;
        self.movl::<Register, Operand>(base, field_operand(object, offset_of!(JSTypedArray, base_pointer) as i32));
        self.addq::<Register, Register>(data_pointer, base);
    }

    #[inline]
    pub unsafe fn typed_array_element_operand(
        &self,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) -> Operand {
        rt::local!(v = Operand::construct_with_index(data_pointer, index, scale_factor_from_int(element_size), 0));
        *v
    }

    #[inline]
    pub unsafe fn store_data_view_element(
        &self,
        value: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address = Operand::construct_with_index(data_pointer, index, ScaleFactor::Times1, 0));
        self.store_field(*element_address, value, element_size);
    }

    #[inline]
    pub unsafe fn load_data_view_element(
        &self,
        result: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address = Operand::construct_with_index(data_pointer, index, ScaleFactor::Times1, 0));
        self.load_signed_field(result, *element_address, element_size);
    }

    #[inline]
    pub unsafe fn load_unsigned_data_view_element(
        &self,
        result: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address = Operand::construct_with_index(data_pointer, index, ScaleFactor::Times1, 0));
        self.load_unsigned_field(result, *element_address, element_size);
    }

    #[inline]
    pub unsafe fn load_tagged_field_by_index(
        &self,
        result: Register,
        object: Register,
        index: Register,
        scale: i32,
        offset: i32,
    ) {
        self.load_tagged_field(result, field_operand_register(object, index, scale_factor_from_int(scale), offset));
    }

    #[inline]
    pub unsafe fn load_bounded_size_from_object(&self, result: Register, object: Register, offset: i32) {
        Assembler::movq::<Register, Operand>(self, result, field_operand(object, offset));
        self.shrq_register(result, Immediate::new(BOUNDED_SIZE_SHIFT as i32));
    }

    #[inline]
    pub unsafe fn load_external_pointer_field(&self, result: Register, operand: Operand) {
        self.load_sandboxed_pointer_field(result, operand);
    }

    #[inline]
    pub unsafe fn load_fixed_array_element(&self, result: Register, array: Register, index: Register) {
        if FlagValues::DEBUG_CODE.to_value() {
            self.assert_object_type_in_range(
                array,
                instance_types::FIRST_FIXED_ARRAY_TYPE,
                instance_types::LAST_FIXED_ARRAY_TYPE,
                AbortReason::UnexpectedValue,
            );
            self.compare_int32_and_assert_i32(
                index,
                0,
                Condition::UNSIGNED_GREATER_THAN_EQUAL,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        self.load_tagged_field_by_index(
            result,
            array,
            index,
            TAGGED_SIZE,
            FixedArray::offset_of_data_start_fixed_array(),
        );
    }

    #[inline]
    pub unsafe fn load_tagged_field_without_decompressing(&self, result: Register, object: Register, offset: i32) {
        MacroAssembler::load_tagged_field_without_decompressing(self, result, field_mem_operand(object, offset));
    }

    #[inline]
    pub unsafe fn load_fixed_array_element_without_decompressing(
        &self,
        result: Register,
        array: Register,
        index: Register,
    ) {
        if FlagValues::DEBUG_CODE.to_value() {
            self.assert_object_type_in_range(
                array,
                instance_types::FIRST_FIXED_ARRAY_TYPE,
                instance_types::LAST_FIXED_ARRAY_TYPE,
                AbortReason::UnexpectedValue,
            );
            self.compare_int32_and_assert_i32(
                index,
                0,
                Condition::UNSIGNED_GREATER_THAN_EQUAL,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        MacroAssembler::load_tagged_field_without_decompressing(
            self,
            result,
            field_operand_register(
                array,
                index,
                ScaleFactor::TIMES_TAGGED_SIZE,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
    }

    #[inline]
    pub unsafe fn load_fixed_double_array_element(&self, result: XMMRegister, array: Register, index: Register) {
        if FlagValues::DEBUG_CODE.to_value() {
            self.assert_object_type(array, instance_types::FIXED_DOUBLE_ARRAY_TYPE, AbortReason::UnexpectedValue);
            self.compare_int32_and_assert_i32(
                index,
                0,
                Condition::UNSIGNED_GREATER_THAN_EQUAL,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        self.movsd::<XMMRegister, Operand>(
            result,
            field_operand_register(array, index, ScaleFactor::Times8, FixedDoubleArray::offset_of_data_start()),
        );
    }

    #[inline]
    pub unsafe fn store_fixed_double_array_element(&self, array: Register, index: Register, value: XMMRegister) {
        self.movsd::<Operand, XMMRegister>(
            field_operand_register(array, index, ScaleFactor::Times8, FixedDoubleArray::offset_of_data_start()),
            value,
        );
    }

    #[inline]
    pub unsafe fn load_signed_field(&self, result: Register, operand: Operand, size: i32) {
        if size == 1 {
            self.movsxbl_operand(result, operand);
        } else if size == 2 {
            self.movsxwl_operand(result, operand);
        } else {
            rt::dcheck!(size == 4);
            self.movl::<Register, Operand>(result, operand);
        }
    }

    #[inline]
    pub unsafe fn load_unsigned_field(&self, result: Register, operand: Operand, size: i32) {
        if size == 1 {
            self.movzxbl::<Operand>(result, operand);
        } else if size == 2 {
            self.movzxwl(result, operand);
        } else {
            rt::dcheck!(size == 4);
            self.movl::<Register, Operand>(result, operand);
        }
    }

    #[inline]
    pub unsafe fn set_slot_address_for_tagged_field(&self, slot_reg: Register, object: Register, offset: i32) {
        self.leaq(slot_reg, field_operand(object, offset));
    }

    #[inline]
    pub unsafe fn set_slot_address_for_fixed_array_element(
        &self,
        slot_reg: Register,
        object: Register,
        index: Register,
    ) {
        self.leaq(
            slot_reg,
            field_operand_register(
                object,
                index,
                ScaleFactor::TIMES_TAGGED_SIZE,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
    }

    #[inline]
    pub unsafe fn store_tagged_field_no_write_barrier(&self, object: Register, offset: i32, value: Register) {
        self.store_tagged_field_register(field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn store_tagged_field_no_write_barrier_value_node(
        &self,
        object: Register,
        offset: i32,
        constant: Ptr<ValueNode>,
    ) {
        rt::dcheck!(Self::can_store_tagged_constant(constant));
        match constant.opcode() {
            Opcode::SmiConstant => {
                self.store_tagged_field(
                    field_operand(object, offset),
                    Immediate::from_smi((*constant).cast_mut::<SmiConstant>().value()),
                );
            }
            Opcode::RootConstant => {
                self.store_tagged_field(
                    field_operand(object, offset),
                    Immediate::new(self.read_only_root_ptr((*constant).cast_mut::<RootConstant>().index()) as i32),
                );
            }
            Opcode::HeapConstant => {
                self.store_tagged_field_no_write_barrier_heap_object(
                    object,
                    offset,
                    (*constant).cast_mut::<HeapConstant>().object().object(),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn store_tagged_field_no_write_barrier_heap_object(
        &self,
        object: Register,
        offset: i32,
        constant: Handle_2<HeapObject>,
    ) {
        rt::dcheck!(Self::SUPPORTS_STORE_TAGGED_CONSTANT);
        let mut root_index = RootIndex::UndefinedValue;
        if self.isolate().roots_table().is_root_handle(constant, root_index.p())
            && MacroAssemblerBase::can_be_immediate(root_index)
        {
            self.store_tagged_field(
                field_operand(object, offset),
                Immediate::new(self.read_only_root_ptr(root_index) as i32),
            );
            return;
        }
        // Embed the compressed object as a relocatable immediate, like
        // {MacroAssembler::Move(Register, Handle<HeapObject>, RelocInfo::Mode)} does
        // for the register form. Maglev code is never isolate-independent, so no
        // root-relative load is needed.
        rt::dcheck!(!AssemblerBase::options(self).isolate_independent_code);
        let index = self.add_embedded_object(constant);
        // DCHECK(is_uint32(index));
        self.store_tagged_field(
            field_operand(object, offset),
            Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT),
        );
    }

    #[inline]
    pub unsafe fn store_fixed_array_element_no_write_barrier(&self, array: Register, index: Register, value: Register) {
        self.store_tagged_field_register(
            field_operand_register(
                array,
                index,
                ScaleFactor::TIMES_TAGGED_SIZE,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
            value,
        );
    }

    #[inline]
    pub unsafe fn store_tagged_signed_field(&self, object: Register, offset: i32, value: Register) {
        self.store_tagged_field_register(field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn store_tagged_signed_field_smi(&self, object: Register, offset: i32, value: TaggedSmi) {
        MacroAssembler::store_tagged_signed_field(self, field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn store_int32_field(&self, object: Register, offset: i32, value: i32) {
        self.movl::<Operand, Immediate>(field_operand(object, offset), Immediate::new(value));
    }

    #[inline]
    pub unsafe fn store_field(&self, operand: Operand, value: Register, size: i32) {
        rt::dcheck!(size == 1 || size == 2 || size == 4);
        if size == 1 {
            self.movb_operand(operand, value);
        } else if size == 2 {
            self.movw_operand(operand, value);
        } else {
            rt::dcheck!(size == 4);
            self.movl::<Operand, Register>(operand, value);
        }
    }

    #[inline]
    pub unsafe fn store_trusted_pointer_field_no_write_barrier(&self, object: Register, offset: i32, value: Register) {
        self.store_trusted_pointer_field(field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn reverse_byte_order(&self, value: Register, size: i32) {
        if size == 2 {
            self.bswapl(value);
            self.sarl_register(value, Immediate::new(16));
        } else if size == 4 {
            self.bswapl(value);
            // DCHECK_EQ(size, 1);
        }
    }

    #[inline]
    pub unsafe fn reverse_byte_order_unsigned(&self, value: Register, size: i32) {
        if size == 2 {
            self.bswapl(value);
            self.shrl_register(value, Immediate::new(16));
        } else if size == 4 {
            self.bswapl(value);
            // DCHECK_EQ(size, 1);
        }
    }

    #[inline]
    pub unsafe fn stack_slot_operand(&self, stack_slot: StackSlot) -> Operand {
        rt::local!(v = Operand::construct(RBP, stack_slot.index));
        *v
    }

    #[inline]
    pub unsafe fn increment_int32(&self, reg: Register) { self.incl::<Register>(reg); }

    #[inline]
    pub unsafe fn decrement_int32(&self, reg: Register) { self.decl::<Register>(reg); }

    #[inline]
    pub unsafe fn add_int32(&self, reg: Register, amount: i32) {
        self.addl::<Register, Immediate>(reg, Immediate::new(amount));
    }

    #[inline]
    pub unsafe fn add_int32_register(&self, reg: Register, other: Register) {
        self.addl::<Register, Register>(reg, other);
    }

    #[inline]
    pub unsafe fn add_int32_register_with_amount(&self, dst: Register, src: Register, amount: i32) {
        if dst.eq(src.base) {
            self.add_int32(dst, amount);
        } else {
            self.leal(dst, {
                rt::local!(v = Operand::construct(src, amount));
                *v
            });
        }
    }

    #[inline]
    pub unsafe fn and_int32(&self, reg: Register, mask: i32) {
        self.andl_register::<Immediate>(reg, Immediate::new(mask));
    }

    #[inline]
    pub unsafe fn and_int32_register(&self, dst: Register, src: Register, mask: i32) {
        if dst.ne(src.base) {
            self.move_2_registers(dst, src);
        }
        self.and_int32(dst, mask);
    }

    #[inline]
    pub unsafe fn or_int32(&self, reg: Register, mask: i32) {
        self.orl_register::<Immediate>(reg, Immediate::new(mask));
    }

    #[inline]
    pub unsafe fn or_int32_register(&self, reg: Register, other: Register) {
        self.orl_register::<Register>(reg, other);
    }

    #[inline]
    pub unsafe fn shift_left(&self, reg: Register, amount: i32) { self.shll_register(reg, Immediate::new(amount)); }

    #[inline]
    pub unsafe fn load_address(&self, dst: Register, location: Operand) { self.leaq(dst, location); }

    #[inline]
    pub unsafe fn make_weak(&self, dst: Register, src: Register) {
        if dst.ne(src.base) {
            self.move_2_registers(dst, src);
        }
        self.orq_register::<Immediate>(dst, Immediate::new(WEAK_HEAP_OBJECT_TAG));
    }

    #[inline]
    pub unsafe fn emit_enter_exit_frame(&self, extra_slots: i32, frame_type: StackFrameType, scratch: Register) {
        self.enter_exit_frame(extra_slots, frame_type);
    }

    #[inline]
    pub unsafe fn move_(&self, dst: StackSlot, src: Register) {
        Assembler::movq::<Operand, Register>(self, self.stack_slot_operand(dst), src);
    }
}

rt::forward!(MaglevAssembler as Move<Register>: move_(&self, dst: StackSlot, src: Register) = Self::move_);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_xmm_register(&self, dst: StackSlot, src: XMMRegister) {
        self.movsd::<Operand, XMMRegister>(self.stack_slot_operand(dst), src);
    }
}

rt::forward!(MaglevAssembler as Move<XMMRegister>: move_(&self, dst: StackSlot, src: XMMRegister) = Self::move_xmm_register);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register(&self, dst: Register, src: StackSlot) {
        Assembler::movq::<Register, Operand>(self, dst, self.stack_slot_operand(src));
    }
}

rt::forward!(MaglevAssembler as MoveRegister<Register>: move_(&self, dst: Register, src: StackSlot) = Self::move_register);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_xmm_register_xmm_register(&self, dst: XMMRegister, src: StackSlot) {
        self.movsd::<XMMRegister, Operand>(dst, self.stack_slot_operand(src));
    }
}

rt::forward!(MaglevAssembler as MoveRegister<XMMRegister>: move_(&self, dst: XMMRegister, src: StackSlot) = Self::move_xmm_register_xmm_register);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_operand(&self, dst: Operand, src: Register) {
        Assembler::movq::<Operand, Register>(self, dst, src);
    }

    #[inline]
    pub unsafe fn move_register_tagged_index(&self, dst: Register, i: TaggedTaggedIndex) {
        MacroAssembler::move_tagged_index(self, dst, i);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, TaggedTaggedIndex>: move_(&self, dst: Register, i: TaggedTaggedIndex) = Self::move_register_tagged_index);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_2_xmm_registers(&self, dst: XMMRegister, src: XMMRegister) {
        MacroAssembler::move_2_xmm_registers(self, dst, src);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<XMMRegister, XMMRegister>: move_(&self, dst: XMMRegister, src: XMMRegister) = Self::move_2_xmm_registers);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_smi(&self, dst: Register, src: TaggedSmi) { MacroAssembler::move_smi(self, dst, src); }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, TaggedSmi>: move_(&self, dst: Register, src: TaggedSmi) = Self::move_register_smi);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_external_reference(&self, dst: Register, src: ExternalReference) {
        MacroAssembler::move_external_reference(self, dst, src);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, ExternalReference>: move_(&self, dst: Register, src: ExternalReference) = Self::move_register_external_reference);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_operand(&self, dst: Register, src: Operand) {
        MacroAssembler::move_operand_register(self, dst, src);
    }

    #[inline]
    pub unsafe fn move_2_registers(&self, dst: Register, src: Register) {
        MacroAssembler::move_register(self, dst, src);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, Register>: move_(&self, dst: Register, src: Register) = Self::move_2_registers);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_i32(&self, dst: Register, i: i32) {
        // Move as a uint32 to avoid sign extension.
        MacroAssembler::move_(self, dst, i as u32 as isize);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, i32>: move_(&self, dst: Register, i: i32) = Self::move_register_i32);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_u32(&self, dst: Register, i: u32) {
        // Move as a uint32 to avoid sign extension.
        MacroAssembler::move_(self, dst, i as isize);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, u32>: move_(&self, dst: Register, i: u32) = Self::move_register_u32);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_trusted_pointer_tag(&self, dst: Register, i: TrustedPointerTag) {
        MacroAssembler::move_(self, dst, i as isize);
    }

    #[inline]
    pub unsafe fn move_xmm_register_xmm_register_f64(&self, dst: XMMRegister, n: f64) {
        MacroAssembler::move_xmm_register_f64(self, dst, n);
    }

    #[inline]
    pub unsafe fn move_xmm_register_xmm_register_float64(&self, dst: XMMRegister, n: Float64) {
        MacroAssembler::move_xmm_register_usize(self, dst, n.get_bits());
    }

    #[inline]
    pub unsafe fn move_register_heap_object(&self, dst: Register, obj: Handle_2<HeapObject>) {
        if self.try_load_root(dst, obj) {
            return;
        }
        MacroAssembler::move_heap_object(self, dst, obj, RelocInfoMode::FULL_EMBEDDED_OBJECT);
    }
}

rt::forward!(MaglevAssembler as maglev_assembler::Move<Register, Handle_2<HeapObject>>: move_(&self, dst: Register, obj: Handle_2<HeapObject>) = Self::move_register_heap_object);

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_tagged(&self, dst: Register, obj: Handle_2<HeapObject>) {
        MacroAssembler::move_heap_object(self, dst, obj, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
    }

    #[inline]
    pub unsafe fn move_register_isize(&self, dst: Register, p: isize) { MacroAssembler::move_(self, dst, p); }

    #[inline]
    pub unsafe fn load_int32(&self, dst: Register, src: Operand) { self.movl::<Register, Operand>(dst, src); }

    #[inline]
    pub unsafe fn store_int32(&self, dst: Operand, src: Register) { self.movl::<Operand, Register>(dst, src); }

    #[inline]
    pub unsafe fn load_float32(&self, dst: XMMRegister, src: Operand) {
        self.movss::<XMMRegister, Operand>(dst, src);
        self.cvtss2sd(dst, dst);
    }

    #[inline]
    pub unsafe fn store_float32(&self, dst: Operand, src: XMMRegister) {
        self.cvtsd2ss(SCRATCH_DOUBLE_REG, src);
        self.movss::<Operand, XMMRegister>(dst, SCRATCH_DOUBLE_REG);
    }

    #[inline]
    pub unsafe fn load_float64(&self, dst: XMMRegister, src: Operand) { self.movsd::<XMMRegister, Operand>(dst, src); }

    #[inline]
    pub unsafe fn store_float64(&self, dst: Operand, src: XMMRegister) { self.movsd::<Operand, XMMRegister>(dst, src); }

    #[inline]
    pub unsafe fn load_unaligned_float32(&self, dst: XMMRegister, base: Register, index: Register) {
        self.load_float32(dst, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
            *v
        });
    }

    #[inline]
    pub unsafe fn load_unaligned_float32_and_reverse_byte_order(
        &self,
        dst: XMMRegister,
        base: Register,
        index: Register,
    ) {
        self.movl::<Register, Operand>(SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
            *v
        });
        self.bswapl(SCRATCH_REGISTER);
        self.movd::<XMMRegister, Register>(dst, SCRATCH_REGISTER);
        self.cvtss2sd(dst, dst);
    }

    #[inline]
    pub unsafe fn store_unaligned_float32(&self, base: Register, index: Register, src: XMMRegister) {
        self.store_float32(
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
                *v
            },
            src,
        );
    }

    #[inline]
    pub unsafe fn reverse_byte_order_and_store_unaligned_float32(
        &self,
        base: Register,
        index: Register,
        src: XMMRegister,
    ) {
        self.cvtsd2ss(SCRATCH_DOUBLE_REG, src);
        self.movd::<Register, XMMRegister>(SCRATCH_REGISTER, SCRATCH_DOUBLE_REG);
        self.bswapl(SCRATCH_REGISTER);
        self.movl::<Operand, Register>(
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn load_unaligned_float64(&self, dst: XMMRegister, base: Register, index: Register) {
        self.load_float64(dst, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
            *v
        });
    }

    #[inline]
    pub unsafe fn load_unaligned_float64_and_reverse_byte_order(
        &self,
        dst: XMMRegister,
        base: Register,
        index: Register,
    ) {
        Assembler::movq::<Register, Operand>(self, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
            *v
        });
        self.bswapq(SCRATCH_REGISTER);
        self.movq(dst, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn store_unaligned_float64(&self, base: Register, index: Register, src: XMMRegister) {
        self.store_float64(
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
                *v
            },
            src,
        );
    }

    #[inline]
    pub unsafe fn reverse_byte_order_and_store_unaligned_float64(
        &self,
        base: Register,
        index: Register,
        src: XMMRegister,
    ) {
        self.movq_register(SCRATCH_REGISTER, src);
        self.bswapq(SCRATCH_REGISTER);
        Assembler::movq::<Operand, Register>(
            self,
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::Times1, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn sign_extend32_to64_bits(&self, dst: Register, src: Register) { self.movsxlq(dst, src); }

    #[inline]
    pub unsafe fn negate_int32(&self, val: Register) { self.negl(val); }

    #[inline]
    pub unsafe fn to_uint8_clamped(
        &self,
        result: Register,
        value: XMMRegister,
        min: Ptr<Label>,
        max: Ptr<Label>,
        done: Ptr<Label>,
    ) {
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::SSE4_1));
        self.move_xmm_register_xmm_register_f64(SCRATCH_DOUBLE_REG, 0.0);
        self.ucomisd::<XMMRegister>(SCRATCH_DOUBLE_REG, value);
        // Set to 0 if NaN.
        self.j(Condition::ParityEven, min, LabelDistance::Far);
        self.j(Condition::AboveEqual, min, LabelDistance::Far);
        self.move_xmm_register_xmm_register_f64(SCRATCH_DOUBLE_REG, 255.0);
        self.ucomisd::<XMMRegister>(value, SCRATCH_DOUBLE_REG);
        self.j(Condition::AboveEqual, max, LabelDistance::Far);
        // if value in [0, 255], then round up to the nearest.
        self.roundsd::<XMMRegister>(SCRATCH_DOUBLE_REG, value, RoundingMode::RoundToNearest);
        self.truncate_double_to_int32(result, SCRATCH_DOUBLE_REG);
        self.jmp(done, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn deopt_if_buffer_not_valid(
        &self,
        array: Register,
        scratch: Register,
        mode: TypedArrayAccessMode,
        node: Ptr<CheckTypedArrayValid>,
    ) {
        // A detached buffer leads to megamorphic feedback, so we won't have a deopt
        // loop if we deopt here.
        self.load_tagged_field(scratch, field_operand(array, offset_of!(JSArrayBufferView, buffer) as i32));
        self.load_tagged_field(scratch, field_operand(scratch, offset_of!(JSArrayBuffer, bit_field) as i32));
        self.testl::<Register, Immediate>(scratch, Immediate::new(JSArrayBuffer::not_valid_mask(mode) as i32));
        self.emit_eager_deopt_if(Condition::NOT_ZERO, DeoptimizeReason::ArrayBufferWasDetached, node);
    }

    #[inline]
    pub unsafe fn load_byte(&self, dst: Register, src: Operand) { self.movzxbl::<Operand>(dst, src); }

    #[inline]
    pub unsafe fn is_callable_and_not_undetectable(&self, map: Register, scratch: Register) -> Condition {
        self.movb(scratch, field_operand(map, offset_of!(Map, bit_field) as i32));
        self.andl_register::<Immediate>(
            scratch,
            Immediate::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 | BitField::<bool, 0, 1, u8>::MASK_BOOL as i32),
        );
        self.cmpl::<Register, Immediate>(scratch, Immediate::new(BitField::<bool, 0, 1, u8>::MASK_BOOL as i32));
        Condition::EQUAL
    }

    #[inline]
    pub unsafe fn is_not_callable_nor_undetactable(&self, map: Register, scratch: Register) -> Condition {
        self.testb_operand(
            field_operand(map, offset_of!(Map, bit_field) as i32),
            Immediate::new(BitField::<bool, 1, 1, u8>::MASK_BOOL as i32 | BitField::<bool, 0, 1, u8>::MASK_BOOL as i32),
        );
        Condition::EQUAL
    }

    #[inline]
    pub unsafe fn load_instance_type(&self, instance_type: Register, heap_object: Register) {
        self.load_map(instance_type, heap_object);
        self.movzxwl(instance_type, field_operand(instance_type, offset_of!(Map, instance_type) as i32));
    }

    #[inline]
    pub unsafe fn jump_if_object_type(
        &self,
        heap_object: Register,
        type_: InstanceType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.is_object_type(heap_object, type_, SCRATCH_REGISTER);
        self.jump_if(Condition::EQUAL, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_object_type(
        &self,
        heap_object: Register,
        type_: InstanceType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.is_object_type(heap_object, type_, SCRATCH_REGISTER);
        self.jump_if(Condition::NOT_EQUAL, target, distance);
    }

    #[inline]
    pub unsafe fn assert_object_type(&self, heap_object: Register, type_: InstanceType, reason: AbortReason) {
        self.is_object_type(heap_object, type_, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn branch_on_object_type(
        &self,
        heap_object: Register,
        type_: InstanceType,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        self.is_object_type(heap_object, type_, SCRATCH_REGISTER);
        self.branch_label(
            Condition::EQUAL,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn jump_if_object_type_not_in_range(
        &self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.is_object_type_in_range(heap_object, lower_limit, higher_limit, SCRATCH_REGISTER);
        self.jump_if(Condition::UNSIGNED_GREATER_THAN, target, distance);
    }

    #[inline]
    pub unsafe fn assert_object_type_in_range(
        &self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        reason: AbortReason,
    ) {
        self.is_object_type_in_range(heap_object, lower_limit, higher_limit, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn branch_on_object_type_in_range(
        &self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        self.is_object_type_in_range(heap_object, lower_limit, higher_limit, SCRATCH_REGISTER);
        self.branch_label(
            Condition::UNSIGNED_LESS_THAN_EQUAL,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn jump_if_js_any_is_not_primitive(
        &self,
        heap_object: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_js_any_is_not_primitive(
            self,
            heap_object,
            SCRATCH_REGISTER,
            target,
            distance,
            Condition::UNSIGNED_GREATER_THAN_EQUAL,
        );
    }

    #[inline]
    pub unsafe fn jump_if_object_not_in_range(
        &self,
        heap_object: Register,
        lower_limit: u32,
        higher_limit: u32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        // Only allowed for comparisons against RORoots.
        rt::dcheck!(lower_limit <= crate::static_roots::LastAllocatedRoot);
        rt::dcheck!(higher_limit <= crate::static_roots::LastAllocatedRoot);
        self.compare_range(heap_object, lower_limit, higher_limit);
        self.jump_if(Condition::UNSIGNED_GREATER_THAN, target, distance);
    }

    #[inline]
    pub unsafe fn assert_object_in_range(
        &self,
        heap_object: Register,
        lower_limit: u32,
        higher_limit: u32,
        reason: AbortReason,
    ) {
        // Only allowed for comparisons against RORoots.
        rt::dcheck!(lower_limit <= crate::static_roots::LastAllocatedRoot);
        rt::dcheck!(higher_limit <= crate::static_roots::LastAllocatedRoot);
        self.compare_range(heap_object, lower_limit, higher_limit);
    }

    #[inline]
    pub unsafe fn compare_map_with_root(&self, object: Register, index: RootIndex, scratch: Register) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::cmp_tagged::<Operand, Immediate>(
                self,
                field_operand(object, offset_of!(HeapObject, map) as i32),
                Immediate::new(self.read_only_root_ptr(index) as i32),
            );
            return;
        }
        self.load_map(scratch, object);
        self.compare_root_register(scratch, index, ComparisonMode::Default);
    }

    #[inline]
    pub unsafe fn compare_instance_type(&self, map: Register, instance_type: InstanceType) {
        self.cmp_instance_type(map, instance_type);
    }

    #[inline]
    pub unsafe fn compare_instance_type_range(
        &self,
        map: Register,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> Condition {
        self.cmp_instance_type_range(map, instance_type_out, lower_limit, higher_limit);
        Condition::UNSIGNED_LESS_THAN_EQUAL
    }

    #[inline]
    pub unsafe fn compare_float64_and_jump_if(
        &self,
        src1: XMMRegister,
        src2: XMMRegister,
        cond: Condition,
        target: Ptr<Label>,
        nan_failed: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.ucomisd::<XMMRegister>(src1, src2);
        // Ucomisd sets these flags accordingly:
        //   UNORDERED(one of the operands is a NaN): ZF,PF,CF := 111;
        //   GREATER_THAN: ZF,PF,CF := 000;
        //   LESS_THAN: ZF,PF,CF := 001;
        //   EQUAL: ZF,PF,CF := 100;
        // Since ZF can be set by NaN or EQUAL, we check for NaN first.
        self.jump_if(condition_for_nan(), nan_failed, LabelDistance::Far);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_float64_and_branch(
        &self,
        src1: XMMRegister,
        src2: XMMRegister,
        cond: Condition,
        if_true: Ptr<BasicBlock>,
        if_false: Ptr<BasicBlock>,
        next_block: Ptr<BasicBlock>,
        nan_failed: Ptr<BasicBlock>,
    ) {
        self.ucomisd::<XMMRegister>(src1, src2);
        self.jump_if(condition_for_nan(), nan_failed.label(), LabelDistance::Far);
        self.branch(cond, if_true, if_false, next_block);
    }

    #[inline]
    pub unsafe fn prepare_call_c_function(&self, num_reg_arguments: i32, num_double_registers: i32) {
        MacroAssembler::prepare_call_c_function(self, num_reg_arguments.wrapping_add(num_double_registers));
    }

    #[inline]
    pub unsafe fn call_self(&self) {
        // DCHECK(allow_call());
        rt::dcheck!(self.code_gen_state().entry_label().is_bound());
        self.call_label(self.code_gen_state().entry_label());
    }

    #[inline]
    pub unsafe fn jump(&self, target: Ptr<Label>, distance: LabelDistance) {
        // Any eager deopts should go through jump_if to enable us to support the
        // `--deopt-every-n-times` stress mode. See emit_eager_deopt_stress.
        rt::dcheck!(!self.is_deopt_label(target));
        self.jmp(target, distance);
    }

    #[inline]
    pub unsafe fn jump_to_deopt(&self, target: Ptr<Label>) {
        rt::dcheck!(self.is_deopt_label(target));
        self.jmp(target, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_stress(&self, target: Ptr<Label>) {
        if V8_FLAGS.deopt_every_n_times.to_value() <= 0 {
            return;
        }
        let counter = ExternalReference::create(IsolateFieldId::StressDeoptCount);
        let mut fallthrough = Label::new();
        // pushfq / popfq to avoid modifying flags.
        self.pushfq();
        self.decl::<Operand>(self.external_reference_as_operand_external_reference(counter, SCRATCH_REGISTER));
        self.jump_if(Condition::NOT_ZERO, fallthrough.p(), LabelDistance::Near);
        self.record_comment(
            string_view::of(c"--deopt-every-n-times hit, jump to eager deopt"),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_603_VALUE.p() }),
        );
        // mov and jmp do not modify flags.
        self.popfq();
        self.movl::<Operand, Immediate>(
            self.external_reference_as_operand_external_reference(counter, SCRATCH_REGISTER),
            Immediate::new(V8_FLAGS.deopt_every_n_times.value()),
        );
        self.jump_to_deopt(target);
        self.bind(fallthrough.p());
        self.popfq();
    }

    #[inline]
    pub unsafe fn jump_if(&self, cond: Condition, target: Ptr<Label>, distance: LabelDistance) {
        // The least common denominator of all eager deopts is that they eventually
        // (should) bottom out in `jump_if`. We use the opportunity here to trigger
        // extra eager deoptimizations with the `--deopt-every-n-times` stress mode.
        // Since `is_deopt_label` is slow we duplicate the test for the flag here.
        if V8_FLAGS.deopt_every_n_times.to_value() > 0 {
            if self.is_deopt_label(target) {
                self.emit_eager_deopt_stress(target);
            }
        }
        rt::dcheck!(!self.is_deopt_label(target) || matches!(distance, LabelDistance::Far));
        self.j(cond, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_root(&self, with: Register, index: RootIndex, if_equal: Ptr<Label>, distance: LabelDistance) {
        MacroAssembler::jump_if_root(self, with, index, if_equal, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_root(
        &self,
        with: Register,
        index: RootIndex,
        if_not_equal: Ptr<Label>,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_not_root(self, with, index, if_not_equal, distance);
    }

    #[inline]
    pub unsafe fn jump_if_smi(&self, src: Register, on_smi: Ptr<Label>, distance: LabelDistance) {
        MacroAssembler::jump_if_smi(self, src, on_smi, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_smi(&self, src: Register, on_not_smi: Ptr<Label>, distance: LabelDistance) {
        MacroAssembler::jump_if_not_smi(self, src, on_not_smi, distance);
    }

    #[inline]
    pub unsafe fn jump_if_byte(
        &self,
        cc: Condition,
        value: Register,
        byte: i32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmpb(value, byte);
        self.j(cc, target, distance);
    }

    #[inline]
    pub unsafe fn float64_silence_nan(&self, value: XMMRegister) { self.canonicalize_nan(value); }

    #[inline]
    pub unsafe fn float64_extract_high_word32(&self, dst: Register, src: XMMRegister) { self.pextrd(dst, src, 1); }

    #[inline]
    pub unsafe fn jump_if_undefined_nan(&self, mut value: XMMRegister, mut scratch: Register, target: Ptr<Label>) {
        // TODO(leszeks): Right now this only accepts Zone-allocated target labels.
        // This works because all callsites are jumping to either a deopt, deferred
        // code, or a basic block. If we ever need to jump to an on-stack label, we
        // have to add support for it here change the caller to pass a ZoneLabelRef.
        // DCHECK(compilation_info()->zone()->Contains(target));
        let mut is_undefined = ZoneLabelRef::unsafe_from_label_pointer(target);
        let mut is_not_undefined = ZoneLabelRef::from_maglev_assembler(self.p());
        self.ucomisd::<XMMRegister>(value, value);
        self.jump_if(
            condition_for_nan(),
            self.make_deferred_code::<u8, u8, usize, usize, _, _, _, _, Register, ZoneLabelRef, ZoneLabelRef>(
                Some(|masm: *mut Self, value: u8, scratch: u8, is_undefined: usize, is_not_undefined: usize| {
                    let masm = Ptr::new(masm);
                    let mut value: XMMRegister = rt::same_bytes(value);
                    let mut scratch: Register = rt::same_bytes(scratch);
                    let mut is_undefined: ZoneLabelRef = rt::same_bytes(is_undefined);
                    let mut is_not_undefined: ZoneLabelRef = rt::same_bytes(is_not_undefined);
                    masm.pextrd(scratch, value, 1);
                    masm.compare_int32_and_jump_if_i32(
                        scratch,
                        UNDEFINED_NAN_UPPER32 as i32,
                        Condition::EQUAL,
                        is_undefined.deref(),
                        LabelDistance::Far,
                    );
                    masm.jump(is_not_undefined.deref(), LabelDistance::Far);
                }),
                value.p(),
                scratch.p(),
                is_undefined.p(),
                is_not_undefined.p(),
            ),
            LabelDistance::Far,
        );
        self.bind(is_not_undefined.deref());
    }

    #[inline]
    pub unsafe fn jump_if_undefined_nan_operand(&self, operand: Operand, target: Ptr<Label>, distance: LabelDistance) {
        self.movl::<Register, Operand>(SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_operand(operand, DOUBLE_SIZE / 2));
            *v
        });
        self.compare_int32_and_jump_if_i32(
            SCRATCH_REGISTER,
            UNDEFINED_NAN_UPPER32 as i32,
            Condition::EQUAL,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_not_undefined_nan(
        &self,
        value: XMMRegister,
        scratch: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.jump_if_not_nan(value, target, distance);
        self.pextrd(scratch, value, 1);
        self.compare_int32_and_jump_if_i32(
            scratch,
            UNDEFINED_NAN_UPPER32 as i32,
            Condition::NOT_EQUAL,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_hole_nan(&self, mut value: XMMRegister, mut scratch: Register, target: Ptr<Label>) {
        // TODO(leszeks): Right now this only accepts Zone-allocated target labels.
        // This works because all callsites are jumping to either a deopt, deferred
        // code, or a basic block. If we ever need to jump to an on-stack label, we
        // have to add support for it here change the caller to pass a ZoneLabelRef.
        // DCHECK(compilation_info()->zone()->Contains(target));
        let mut is_hole = ZoneLabelRef::unsafe_from_label_pointer(target);
        let mut is_not_hole = ZoneLabelRef::from_maglev_assembler(self.p());
        self.ucomisd::<XMMRegister>(value, value);
        self.jump_if(
            condition_for_nan(),
            self.make_deferred_code::<u8, u8, usize, usize, _, _, _, _, Register, ZoneLabelRef, ZoneLabelRef>(
                Some(|masm: *mut Self, value: u8, scratch: u8, is_hole: usize, is_not_hole: usize| {
                    let masm = Ptr::new(masm);
                    let mut value: XMMRegister = rt::same_bytes(value);
                    let mut scratch: Register = rt::same_bytes(scratch);
                    let mut is_hole: ZoneLabelRef = rt::same_bytes(is_hole);
                    let mut is_not_hole: ZoneLabelRef = rt::same_bytes(is_not_hole);
                    masm.pextrd(scratch, value, 1);
                    masm.compare_int32_and_jump_if_i32(
                        scratch,
                        HOLE_NAN_UPPER32 as i32,
                        Condition::EQUAL,
                        is_hole.deref(),
                        LabelDistance::Far,
                    );
                    masm.jump(is_not_hole.deref(), LabelDistance::Far);
                }),
                value.p(),
                scratch.p(),
                is_hole.p(),
                is_not_hole.p(),
            ),
            LabelDistance::Far,
        );
        self.bind(is_not_hole.deref());
    }

    #[inline]
    pub unsafe fn jump_if_hole_nan_operand(&self, operand: Operand, target: Ptr<Label>, distance: LabelDistance) {
        self.movl::<Register, Operand>(SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_operand(operand, DOUBLE_SIZE / 2));
            *v
        });
        self.compare_int32_and_jump_if_i32(
            SCRATCH_REGISTER,
            HOLE_NAN_UPPER32 as i32,
            Condition::EQUAL,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_not_hole_nan(
        &self,
        value: XMMRegister,
        scratch: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.jump_if_not_nan(value, target, distance);
        self.pextrd(scratch, value, 1);
        self.compare_int32_and_jump_if_i32(scratch, HOLE_NAN_UPPER32 as i32, Condition::NOT_EQUAL, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_nan(&self, value: XMMRegister, target: Ptr<Label>, distance: LabelDistance) {
        self.ucomisd::<XMMRegister>(value, value);
        self.jump_if(negate_condition(condition_for_nan()), target, distance);
    }

    #[inline]
    pub unsafe fn load_bits_from_word32(&self, dst: Register, src: Register, width: i32, shift: i32) {
        if dst.ne(src.base) {
            self.move_2_registers(dst, src);
        }
        if shift != 0 {
            self.shrl_register(dst, Immediate::new(shift));
        }
        if shift.wrapping_add(width) < 32 {
            self.andl_register::<Immediate>(dst, Immediate::new(1i32.wrapping_shl(width as u32).wrapping_sub(1)));
        }
    }

    #[inline]
    pub unsafe fn compare_int32_and_jump_if(
        &self,
        r1: Register,
        r2: Register,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmpl::<Register, Register>(r1, r2);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_jump_if(
        &self,
        r1: Register,
        r2: Register,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        Assembler::cmpq::<Register, Register>(self, r1, r2);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int32_and_jump_if_i32(
        &self,
        r1: Register,
        value: i32,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmp(r1, value);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_jump_if_i32(
        &self,
        r1: Register,
        value: i32,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmpq(r1, value);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch_label(
        &self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        self.cmp(r1, value);
        self.branch_label(
            cond,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch_register_label(
        &self,
        r1: Register,
        r2: Register,
        cond: Condition,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        self.cmpl::<Register, Register>(r1, r2);
        self.branch_label(
            cond,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_branch_label(
        &self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: Ptr<Label>,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: Ptr<Label>,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        self.cmpq(r1, value);
        self.branch_label(
            cond,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn compare_int32_and_assert(&self, r1: Register, r2: Register, cond: Condition, reason: AbortReason) {
        self.cmpl::<Register, Register>(r1, r2);
    }

    #[inline]
    pub unsafe fn compare_int32_and_assert_i32(&self, r1: Register, value: i32, cond: Condition, reason: AbortReason) {
        self.cmp(r1, value);
    }

    #[inline]
    pub unsafe fn compare_smi_and_jump_if(
        &self,
        r1: Register,
        value: TaggedSmi,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmp_smi(r1, value);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_smi_and_assert(&self, r1: Register, value: TaggedSmi, cond: Condition, reason: AbortReason) {
        if !FlagValues::DEBUG_CODE.to_value() {
            return;
        }
        self.cmp_smi(r1, value);
    }

    #[inline]
    pub unsafe fn compare_byte_and_jump_if(
        &self,
        left: Operand,
        right: i8,
        cond: Condition,
        scratch: Register,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        Assembler::cmpb_operand_operand_immediate(self, left, Immediate::new(right as i32));
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_tagged_and_jump_if(
        &self,
        r1: Register,
        value: TaggedSmi,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmp_smi(r1, value);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_tagged_and_jump_if_heap_object(
        &self,
        r1: Register,
        obj: Handle_2<HeapObject>,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.cmp_object(r1, Handle::from_handle(obj));
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_tagged_and_jump_if_register(
        &self,
        src1: Register,
        src2: Register,
        cond: Condition,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Register, Register>(self, src1, src2);
        self.jump_if(cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_double_and_jump_if_zero_or_nan(
        &self,
        operand: Operand,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        // Sets scratch register to 0.0.
        self.xorpd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        // Sets ZF if equal to 0.0, -0.0 or NaN.
        self.ucomisd::<Operand>(SCRATCH_DOUBLE_REG, operand);
        self.jump_if(Condition::ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_any_set(
        &self,
        r1: Register,
        mask: i32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.testl::<Register, Immediate>(r1, Immediate::new(mask));
        self.jump_if(Condition::NOT_ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_any_set_operand(
        &self,
        operand: Operand,
        mask: i32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.testl::<Operand, Immediate>(operand, Immediate::new(mask));
        self.jump_if(Condition::NOT_ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn test_uint8_and_jump_if_any_set(
        &self,
        operand: Operand,
        mask: u8,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.testb_operand(operand, Immediate::new(mask as i32));
        self.jump_if(Condition::NOT_ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_all_clear(
        &self,
        r1: Register,
        mask: i32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.testl::<Register, Immediate>(r1, Immediate::new(mask));
        self.jump_if(Condition::ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_all_clear_operand(
        &self,
        operand: Operand,
        mask: i32,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.testl::<Operand, Immediate>(operand, Immediate::new(mask));
        self.jump_if(Condition::ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn test_uint8_and_jump_if_all_clear(
        &self,
        operand: Operand,
        mask: u8,
        target: Ptr<Label>,
        distance: LabelDistance,
    ) {
        self.testb_operand(operand, Immediate::new(mask as i32));
        self.jump_if(Condition::ZERO_, target, distance);
    }

    #[inline]
    pub unsafe fn load_context_cell_state(&self, state: Register, cell: Register) {
        self.movl::<Register, Operand>(state, field_mem_operand(cell, offset_of!(ContextCell, state) as i32));
    }

    #[inline]
    pub unsafe fn load_context_cell_int32_value(&self, value: Register, cell: Register) {
        self.assert_context_cell_state(cell, ContextCellState::Int32, Condition::EQUAL);
        self.movl::<Register, Operand>(value, field_mem_operand(cell, offset_of!(ContextCell, double_value) as i32));
    }

    #[inline]
    pub unsafe fn load_context_cell_float64_value(&self, value: XMMRegister, cell: Register) {
        self.assert_context_cell_state(cell, ContextCellState::Float64, Condition::EQUAL);
        self.movsd::<XMMRegister, Operand>(value, field_operand(cell, offset_of!(ContextCell, double_value) as i32));
    }

    #[inline]
    pub unsafe fn load_heap_number_value(&self, result: XMMRegister, heap_number: Register) {
        self.movsd::<XMMRegister, Operand>(result, field_operand(heap_number, offset_of!(HeapNumber, value) as i32));
    }

    #[inline]
    pub unsafe fn int32_to_double(&self, result: XMMRegister, src: Register) { self.cvtlsi2sd(result, src); }

    #[inline]
    pub unsafe fn uint32_to_double(&self, result: XMMRegister, src: Register) {
        // TODO(leszeks): Cvtlui2sd does a manual movl to clear the top bits of the
        // input register. We could eliminate this movl by ensuring that word32
        // registers are always written with 32-bit ops and not 64-bit ones.
        self.cvtlui2sd(result, src);
    }

    #[inline]
    pub unsafe fn int_ptr_to_double(&self, result: XMMRegister, src: Register) { self.cvtqsi2sd(result, src); }

    /// TODO(victorgomes): Import baseline Pop(T...) methods.
    #[inline]
    pub unsafe fn pop(&self, dst: Register) { MacroAssembler::pop(self, dst); }

    #[inline]
    pub unsafe fn assert_stack_size_correct(&self) {
        if FlagValues::SLOW_DEBUG_CODE.to_value() {
            Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, RBP);
            self.subq_ps::<Register, Register>(SCRATCH_REGISTER, RSP);
            Assembler::cmpq::<Register, Immediate>(
                self,
                SCRATCH_REGISTER,
                Immediate::new(
                    self.code_gen_state()
                        .stack_slots()
                        .wrapping_mul(SYSTEM_POINTER_SIZE)
                        .wrapping_add(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn function_entry_stack_check(&self, stack_check_offset: i32) -> Condition {
        let mut stack_cmp_reg = RSP;
        if stack_check_offset > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES {
            stack_cmp_reg = SCRATCH_REGISTER;
            self.leaq(stack_cmp_reg, {
                rt::local!(v = Operand::construct(RSP, -stack_check_offset));
                *v
            });
        }
        Assembler::cmpq::<Register, Operand>(
            self,
            stack_cmp_reg,
            self.stack_limit_as_operand(StackLimitKind::InterruptStackLimit),
        );
        Condition::UNSIGNED_GREATER_THAN_EQUAL
    }

    #[inline]
    pub unsafe fn move_repr_operand(&self, repr: MachineRepresentation, dst: Operand, src: Operand) {
        self.move_repr(repr, SCRATCH_REGISTER, src);
        self.move_repr(repr, dst, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn maybe_emit_place_holder_for_deopt(&self) {
        if FlagValues::CET_COMPATIBLE.to_value() {
            self.nop_with_n(Assembler::INTRA_SEGMENT_JMP_INSTR_SIZE);
        }
    }
}

pub unsafe fn load_new_allocation_top(
    masm: Ptr<MaglevAssembler>,
    new_top: Register,
    object: Register,
    size_in_bytes: i32,
) {
    masm.leaq(new_top, {
        rt::local!(v = Operand::construct(object, size_in_bytes));
        *v
    });
}

pub unsafe fn load_new_allocation_top_register(
    masm: Ptr<MaglevAssembler>,
    new_top: Register,
    object: Register,
    size_in_bytes: Register,
) {
    masm.move_2_registers(new_top, object);
    masm.addq::<Register, Register>(new_top, size_in_bytes);
}

pub unsafe fn allocate_raw_i32(
    masm: Ptr<MaglevAssembler>,
    isolate: Ptr<Isolate>,
    mut register_snapshot: RegisterSnapshot,
    mut object: Register,
    mut size_in_bytes: i32,
    mut alloc_type: AllocationType,
    alignment: AllocationAlignment,
) {
    // TODO(victorgomes): Call the runtime for large object allocation.
    // TODO(victorgomes): Support double alignment.
    // DCHECK_EQ(alignment, TaggedAligned);
    if FlagValues::SINGLE_GENERATION.to_value() {
        alloc_type = AllocationType::Old;
    }
    let top = space_allocation_top_address(alloc_type);
    let limit = space_allocation_limit_address(alloc_type);
    let mut done = ZoneLabelRef::from_maglev_assembler(masm);
    let new_top = SCRATCH_REGISTER;
    // Check if there is enough space.
    masm.move_register_operand(object, masm.external_reference_as_operand(top));
    load_new_allocation_top(masm, new_top, object, size_in_bytes);
    Assembler::cmpq::<Register, Operand>(&*masm, new_top, masm.external_reference_as_operand(limit));
    // Otherwise call runtime.
    masm.jump_to_deferred_if_ref::<Ptr<RegisterSnapshot>, Builtin, RegisterSnapshot, u8, Builtin, i32, usize, _, _, _, _, _, i32>(Condition::UNSIGNED_GREATER_THAN_EQUAL, Some(allocate_slow_plain_i32), register_snapshot.p(), object.p(), Ptr::to(&mut allocate_builtin(alloc_type)), size_in_bytes.p(), done.p());
    // Store new top and tag object.
    Assembler::movq::<Operand, Register>(&*masm, masm.external_reference_as_operand(top), new_top);
    masm.addq::<Register, Immediate>(object, Immediate::new(HEAP_OBJECT_TAG));
    masm.bind(done.deref());
}

pub unsafe fn allocate_raw_register(
    masm: Ptr<MaglevAssembler>,
    isolate: Ptr<Isolate>,
    mut register_snapshot: RegisterSnapshot,
    mut object: Register,
    mut size_in_bytes: Register,
    mut alloc_type: AllocationType,
    alignment: AllocationAlignment,
) {
    // TODO(victorgomes): Call the runtime for large object allocation.
    // TODO(victorgomes): Support double alignment.
    // DCHECK_EQ(alignment, TaggedAligned);
    if FlagValues::SINGLE_GENERATION.to_value() {
        alloc_type = AllocationType::Old;
    }
    let top = space_allocation_top_address(alloc_type);
    let limit = space_allocation_limit_address(alloc_type);
    let mut done = ZoneLabelRef::from_maglev_assembler(masm);
    let new_top = SCRATCH_REGISTER;
    // Check if there is enough space.
    masm.move_register_operand(object, masm.external_reference_as_operand(top));
    load_new_allocation_top_register(masm, new_top, object, size_in_bytes);
    Assembler::cmpq::<Register, Operand>(&*masm, new_top, masm.external_reference_as_operand(limit));
    // Otherwise call runtime.
    masm.jump_to_deferred_if_ref::<Ptr<RegisterSnapshot>, Builtin, RegisterSnapshot, u8, Builtin, u8, usize, _, _, _, _, _, Register>(Condition::UNSIGNED_GREATER_THAN_EQUAL, Some(allocate_slow_plain_register), register_snapshot.p(), object.p(), Ptr::to(&mut allocate_builtin(alloc_type)), size_in_bytes.p(), done.p());
    // Store new top and tag object.
    Assembler::movq::<Operand, Register>(&*masm, masm.external_reference_as_operand(top), new_top);
    masm.addq::<Register, Immediate>(object, Immediate::new(HEAP_OBJECT_TAG));
    masm.bind(done.deref());
}

impl MaglevAssembler {
    pub unsafe fn allocate(
        &self,
        register_snapshot: RegisterSnapshot,
        object: Register,
        size_in_bytes: i32,
        alloc_type: AllocationType,
        alignment: AllocationAlignment,
    ) {
        allocate_raw_i32(self.p(), self.isolate, register_snapshot, object, size_in_bytes, alloc_type, alignment);
    }

    pub unsafe fn allocate_register(
        &self,
        register_snapshot: RegisterSnapshot,
        object: Register,
        size_in_bytes: Register,
        alloc_type: AllocationType,
        alignment: AllocationAlignment,
    ) {
        allocate_raw_register(self.p(), self.isolate, register_snapshot, object, size_in_bytes, alloc_type, alignment);
    }

    pub unsafe fn load_single_character_string_register(
        &self,
        result: Register,
        char_code: Register,
        scratch: Register,
    ) {
        if FlagValues::DEBUG_CODE.to_value() {
            Assembler::cmpq::<Register, Immediate>(self, char_code, Immediate::new(String::MAX_ONE_BYTE_CHAR_CODE));
        }
        // DCHECK_NE(char_code, scratch);
        Assembler::movq::<Register, Operand>(self, result, {
            rt::local!(
                v = Operand::construct_with_index(
                    ROOT_REGISTER,
                    char_code,
                    ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                    MacroAssemblerBase::root_register_offset_for_root_index(RootIndex::FIRST_SINGLE_CHARACTER_STRING)
                )
            );
            *v
        });
    }

    /// Warning: Input {char_code} will be scratched.
    pub unsafe fn string_from_char_code(
        &self,
        mut register_snapshot: RegisterSnapshot,
        char_code_fits_one_byte: Ptr<Label>,
        mut result: Register,
        mut char_code: Register,
        mut scratch: Register,
        mask_mode: CharCodeMaskMode,
    ) {
        // DCHECK_NE(char_code, scratch);
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        if matches!(mask_mode, CharCodeMaskMode::MustApplyMask) {
            self.andl_register::<Immediate>(char_code, Immediate::new(0xFFFF));
        }
        self.cmpl::<Register, Immediate>(char_code, Immediate::new(String::MAX_ONE_BYTE_CHAR_CODE));
        self.jump_to_deferred_if_ref::<Ptr<RegisterSnapshot>, Ptr<Register>, RegisterSnapshot, usize, u8, u8, u8, _, _, _, _, _, Register>(Condition::Above, Some(|masm: *mut Self, register_snapshot: RegisterSnapshot, done: usize, result: u8, char_code: u8, scratch: u8| {
            let masm = Ptr::new(masm);
            let mut done: ZoneLabelRef = rt::same_bytes(done);
            let mut result: Register = rt::same_bytes(result);
            let mut char_code: Register = rt::same_bytes(char_code);
            let mut scratch: Register = rt::same_bytes(scratch);
            // Be sure to save {char_code}. If it aliases with {result}, use
            // the scratch register.
            // TODO(victorgomes): This is probably not needed any more, because
            // we now ensure that results registers don't alias with inputs/temps.
            // Confirm, and drop this check.
            if char_code.eq(result.base) {
                // This is guaranteed to be true since we've already checked
                // char_code != scratch.
    // DCHECK_NE(scratch, result);
                masm.move_2_registers(scratch, char_code);
                char_code = scratch;
            }
    rt::dcheck!(!register_snapshot.live_tagged_registers.has(char_code));
            register_snapshot.live_registers.set(char_code);
            masm.allocate_two_byte_string(register_snapshot, result, 1);
            masm.movw_operand(field_operand(result, SeqTwoByteString::offset_of_data_start()), char_code);
            masm.jmp(done.deref(), LabelDistance::Far);
        }), register_snapshot.p(), done.p(), result.p(), char_code.p(), scratch.p());
        if !char_code_fits_one_byte.is_null() {
            self.bind(char_code_fits_one_byte);
        }
        self.load_single_character_string_register(result, char_code, scratch);
        self.bind(done.deref());
    }

    /// Warning: Input registers {string} and {index} will be scratched.
    /// {result} is allowed to alias with one the other 3 input registers.
    /// {result} is an int32.
    pub unsafe fn string_char_code_or_code_point_at(
        &self,
        mut mode: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        register_snapshot: Ptr<RegisterSnapshot>,
        mut result: Register,
        mut string: Register,
        mut index: Register,
        scratch1: Register,
        scratch2: Register,
        result_fits_one_byte: Ptr<Label>,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        let mut seq_string = Label::new();
        let mut cons_string = Label::new();
        let mut sliced_string = Label::new();
        let deferred_runtime_call = self
            .make_deferred_code_ref_2::<u32, RegisterSnapshot, usize, u8, u8, _, _, _, _, _>(
                Some(
                    |masm: *mut Self,
                     mode: u32,
                     register_snapshot: RegisterSnapshot,
                     done: usize,
                     result: u8,
                     string: u8,
                     index: u8| {
                        let masm = Ptr::new(masm);
                        let mut mode = BuiltinStringPrototypeCharCodeOrCodePointAtMode::from_raw(mode);
                        let mut done: ZoneLabelRef = rt::same_bytes(done);
                        let mut result: Register = rt::same_bytes(result);
                        let mut string: Register = rt::same_bytes(string);
                        let mut index: Register = rt::same_bytes(index);
                        rt::dcheck!(!register_snapshot.live_registers.has(result));
                        rt::dcheck!(!register_snapshot.live_registers.has(string));
                        rt::dcheck!(!register_snapshot.live_registers.has(index));
                        {
                            rt::scoped!(
                                SaveRegisterStateForCall,
                                save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot)
                            );
                            masm.push::<_, PushAllHelper<Register>>(string);
                            masm.smi_tag(index);
                            masm.push::<_, PushAllHelper<Register>>(index);
                            masm.move_register_heap_object(
                                CONTEXT_REGISTER,
                                Handle_2::from_handle(masm.native_context().object()),
                            );
                            // This call does not throw nor can deopt.
                            if matches!(mode, BuiltinStringPrototypeCharCodeOrCodePointAtMode::CodePointAt) {
                                masm.call_runtime(FunctionId::StringCodePointAt);
                            } else {
                                rt::dcheck!(matches!(
                                    mode,
                                    BuiltinStringPrototypeCharCodeOrCodePointAtMode::CharCodeAt
                                ));
                                masm.call_runtime(FunctionId::StringCharCodeAt);
                            }
                            save_register_state.define_safepoint();
                            masm.smi_untag(RETURN_REGISTER0);
                            masm.move_2_registers(result, RETURN_REGISTER0);
                        }
                        masm.jmp(done.deref(), LabelDistance::Far);
                    },
                ),
                mode.p(),
                register_snapshot,
                done.p(),
                result.p(),
                string.p(),
                index.p(),
            );
        // We might need to try more than one time for ConsString, SlicedString and
        // ThinString.
        let mut loop_ = Label::new();
        self.bind(loop_.p());
        if FlagValues::DEBUG_CODE.to_value() {
            // Check if {string} is a string.
            self.load_map(scratch1, string);
            self.cmp_instance_type_range(scratch1, scratch1, instance_types::FIRST_STRING_TYPE, LAST_STRING_TYPE);
            self.check(Condition::BelowEqual, AbortReason::UnexpectedValue);
            self.movl::<Register, Operand>(scratch1, field_operand(string, offset_of!(String, length) as i32));
            self.cmpl::<Register, Register>(index, scratch1);
            self.check(Condition::Below, AbortReason::UnexpectedValue);
        }
        let map = scratch1;
        self.load_map_for_compare(map, string);
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound.
        self.compare_int32_and_jump_if_i32(
            map,
            UniqueMapRangeOfStringType::SEQ_STRING.second as i32,
            Condition::UNSIGNED_LESS_THAN_EQUAL,
            seq_string.p(),
            LabelDistance::Near,
        );
        self.compare_int32_and_jump_if_i32(
            map,
            UniqueMapRangeOfStringType::EXTERNAL_STRING.second as i32,
            Condition::UNSIGNED_LESS_THAN_EQUAL,
            deferred_runtime_call,
            LabelDistance::Far,
        );
        // TODO(victorgomes): Add fast path for external strings.

        self.compare_int32_and_jump_if_i32(
            map,
            UniqueMapRangeOfStringType::CONS_STRING.second as i32,
            Condition::UNSIGNED_LESS_THAN_EQUAL,
            cons_string.p(),
            LabelDistance::Near,
        );
        self.compare_int32_and_jump_if_i32(
            map,
            UniqueMapRangeOfStringType::SLICED_STRING.second as i32,
            Condition::UNSIGNED_LESS_THAN_EQUAL,
            sliced_string.p(),
            LabelDistance::Near,
        );
        // No need to check for thin strings, they're the last string map.
        // Fallthrough to thin string.
        // Is a thin string.
        self.load_tagged_field_register(string, string, offset_of!(ThinString, actual) as i32);
        self.jmp(loop_.p(), LabelDistance::Near);
        self.bind(sliced_string.p());
        let offset = scratch1;
        self.load_and_untag_tagged_signed_field(offset, string, offset_of!(SlicedString, offset) as i32);
        self.load_tagged_field_register(string, string, offset_of!(SlicedString, parent) as i32);
        self.addl::<Register, Register>(index, offset);
        self.jmp(loop_.p(), LabelDistance::Near);
        self.bind(cons_string.p());
        self.compare_root(field_operand(string, offset_of!(ConsString, second) as i32), RootIndex::KemptyString);
        self.j(Condition::NotEqual, deferred_runtime_call, LabelDistance::Far);
        self.load_tagged_field_register(string, string, offset_of!(ConsString, first) as i32);
        self.jmp(loop_.p(), LabelDistance::Near); // Try again with first string.
        self.bind(seq_string.p());
        let mut two_byte_string = Label::new();
        if TWO_BYTE_STRING_MAP_BIT == 0 {
            self.test_int32_and_jump_if_all_clear(
                map,
                STRING_MAP_ENCODING_MASK as i32,
                two_byte_string.p(),
                LabelDistance::Near,
            );
        } else {
            self.test_int32_and_jump_if_any_set(
                map,
                STRING_MAP_ENCODING_MASK as i32,
                two_byte_string.p(),
                LabelDistance::Near,
            );
        }
        // The result of one-byte string will be the same for both modes
        // (CharCodeAt/CodePointAt), since it cannot be the first half of a
        // surrogate pair.
        self.seq_one_byte_string_char_code_at(result, string, index);
        self.jmp(result_fits_one_byte, LabelDistance::Far);
        self.bind(two_byte_string.p());
        if matches!(mode, BuiltinStringPrototypeCharCodeOrCodePointAtMode::CharCodeAt) {
            self.movzxwl(
                result,
                field_operand_register(string, index, ScaleFactor::Times2, SeqTwoByteString::offset_of_data_start()),
            );
        } else {
            rt::dcheck!(matches!(mode, BuiltinStringPrototypeCharCodeOrCodePointAtMode::CodePointAt));
            let mut string_backup = string;
            if result.eq(string.base) {
                string_backup = scratch2;
                Assembler::movq::<Register, Register>(self, string_backup, string);
            }
            self.movzxwl(
                result,
                field_operand_register(string, index, ScaleFactor::Times2, SeqTwoByteString::offset_of_data_start()),
            );
            let first_code_point = scratch1;
            self.movl::<Register, Register>(first_code_point, result);
            self.andl_register::<Immediate>(first_code_point, Immediate::new(0xfc00));
            self.cmpl::<Register, Immediate>(first_code_point, Immediate::new(0xd800));
            self.j(Condition::NotEqual, done.deref(), LabelDistance::Far);
            let length = scratch1;
            self.string_length(length, string_backup);
            self.incl::<Register>(index);
            self.cmpl::<Register, Register>(index, length);
            self.j(Condition::GreaterEqual, done.deref(), LabelDistance::Far);
            let second_code_point = scratch1;
            self.movzxwl(
                second_code_point,
                field_operand_register(
                    string_backup,
                    index,
                    ScaleFactor::Times2,
                    SeqTwoByteString::offset_of_data_start(),
                ),
            );
            self.movl::<Register, Register>(scratch2, second_code_point);
            self.andl_register::<Immediate>(scratch2, Immediate::new(0xfc00));
            self.cmpl::<Register, Immediate>(scratch2, Immediate::new(0xdc00));
            self.j(Condition::NotEqual, done.deref(), LabelDistance::Far);
            let surrogate_offset: i32 = 0x10000 - (0xd800 << 10) - 0xdc00;
            self.addl::<Register, Immediate>(second_code_point, Immediate::new(surrogate_offset));
            self.shll_register(result, Immediate::new(10));
            self.addl::<Register, Register>(result, second_code_point);
        }
        // Fallthrough.
        self.bind(done.deref());
        if FlagValues::DEBUG_CODE.to_value() {
            // We make sure that the user of this macro is not relying in string and
            // index to not be clobbered.
            if result.ne(string.base) {
                self.movl::<Register, Immediate>(string, Immediate::new(-559038737));
            }
            if result.ne(index.base) {
                self.movl::<Register, Immediate>(index, Immediate::new(-559038737));
            }
        }
    }

    pub unsafe fn seq_one_byte_string_char_code_at(&self, result: Register, string: Register, index: Register) {
        if FlagValues::DEBUG_CODE.to_value() {
            rt::object!(scope = TemporaryRegisterScope::construct(self.p()));
            let scratch = scope.acquire_scratch();
            // Check if {string} is a string.
            self.load_map(scratch, string);
            self.compare_instance_type_range(scratch, scratch, instance_types::FIRST_STRING_TYPE, LAST_STRING_TYPE);
            self.check(Condition::UNSIGNED_LESS_THAN_EQUAL, AbortReason::UnexpectedValue);
            // Check if {string} is a sequential one-byte string.
            self.and_int32(scratch, STRING_REPRESENTATION_AND_ENCODING_MASK as i32);
            self.compare_int32_and_assert_i32(
                scratch,
                SEQ_ONE_BYTE_STRING_TAG as i32,
                Condition::EQUAL,
                AbortReason::UnexpectedValue,
            );
            self.load_int32(scratch, field_mem_operand(string, offset_of!(String, length) as i32));
            self.compare_int32_and_assert(index, scratch, Condition::UNSIGNED_LESS_THAN, AbortReason::UnexpectedValue);
        }
        self.movzxbl::<Operand>(
            result,
            field_operand_register(string, index, ScaleFactor::Times1, SeqOneByteString::offset_of_data_start()),
        );
    }

    pub unsafe fn count_leading_zeros_int32(&self, dst: Register, src: Register) { self.lzcntl(dst, src); }

    pub unsafe fn truncate_double_to_int32(&self, mut dst: Register, mut src: XMMRegister) {
        let mut done = ZoneLabelRef::from_maglev_assembler(self.p());
        self.cvttsd2siq(dst, src);
        // Check whether the Cvt overflowed.
        Assembler::cmpq::<Register, Immediate>(self, dst, Immediate::new(1));
        self.jump_to_deferred_if::<u8, u8, usize, _, _, _, ZoneLabelRef>(
            Condition::Overflow,
            Some(|masm: *mut Self, src: u8, dst: u8, done: usize| {
                let masm = Ptr::new(masm);
                let mut src: XMMRegister = rt::same_bytes(src);
                let mut dst: Register = rt::same_bytes(dst);
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                // Push the double register onto the stack as an input argument.
                // With V8_X64_16BYTE_STACK_ALIGNMENT, reserve 16 bytes instead of 8 so
                // that rsp stays 16-byte aligned at the call (the extra 8 bytes sit
                // above the double; DoubleToI still finds its argument at [rsp]).
                let scratch_size = DOUBLE_SIZE;
                masm.allocate_stack_space_i32(scratch_size);
                masm.movsd::<Operand, XMMRegister>(
                    {
                        rt::local!(v = Operand::construct(RSP, 0));
                        *v
                    },
                    src,
                );
                masm.call_builtin(builtin::DoubleToI);
                // DoubleToI sets the result on the stack, pop the result off the stack.
                // Avoid using `pop` to not mix implicit and explicit rsp updates.
                masm.movl::<Register, Operand>(dst, {
                    rt::local!(v = Operand::construct(RSP, 0));
                    *v
                });
                masm.addq::<Register, Immediate>(RSP, Immediate::new(scratch_size));
                masm.jmp(done.deref(), LabelDistance::Far);
            }),
            src.p(),
            dst.p(),
            done.p(),
        );
        self.bind(done.deref());
        // Zero extend the converted value to complete the truncation.
        self.movl::<Register, Register>(dst, dst);
    }

    pub unsafe fn try_truncate_double_to_int32(&self, dst: Register, src: XMMRegister, fail: Ptr<Label>) {
        // DCHECK_NE(src, SCRATCH_DOUBLE_REG);
        // Truncating conversion of the input float64 value to an int32.
        self.cvttpd2dq(SCRATCH_DOUBLE_REG, src);
        // Convert that int32 value back to float64.
        self.cvtdq2pd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        // Check that the result of the float64->int32->float64 is equal to the input
        // (i.e. that the conversion didn't truncate).
        self.ucomisd::<XMMRegister>(SCRATCH_DOUBLE_REG, src);
        self.jump_if(Condition::ParityEven, fail, LabelDistance::Far);
        self.jump_if(Condition::NotEqual, fail, LabelDistance::Far);
        // Move to general purpose register.
        self.cvttsd2si(dst, src);
        // Check if {input} is -0.
        let mut check_done = Label::new();
        self.cmp(dst, 0);
        self.j(Condition::NOT_ZERO, check_done.p(), LabelDistance::Far);
        // In case of 0, we need to check the high bits for the IEEE -0 pattern.
        let high_word32_of_input = SCRATCH_REGISTER;
        self.pextrd(high_word32_of_input, src, 1);
        self.cmp(high_word32_of_input, 0);
        self.jump_if(Condition::Negative, fail, LabelDistance::Far);
        self.bind(check_done.p());
    }

    pub unsafe fn try_truncate_double_to_uint32(&self, dst: Register, src: XMMRegister, fail: Ptr<Label>) {
        let converted_back = SCRATCH_DOUBLE_REG;
        // Convert the input float64 value to int64.
        self.cvttsd2siq(dst, src);
        // Truncate and zero extend to uint32.
        self.movl::<Register, Register>(dst, dst);
        // Convert that value back to float64.
        self.cvtqsi2sd(converted_back, dst);
        // Check that the result of the float64->uint32->float64 is equal to the input
        // (i.e. that the conversion didn't truncate.
        self.ucomisd::<XMMRegister>(src, converted_back);
        self.jump_if(Condition::ParityEven, fail, LabelDistance::Far);
        self.jump_if(Condition::NotEqual, fail, LabelDistance::Far);
        // Check if {input} is -0.
        let mut check_done = Label::new();
        self.cmp(dst, 0);
        self.j(Condition::NOT_ZERO, check_done.p(), LabelDistance::Far);
        // In case of 0, we need to check the high bits for the IEEE -0 pattern.
        let high_word32_of_input = SCRATCH_REGISTER;
        self.pextrd(high_word32_of_input, src, 1);
        self.cmp(high_word32_of_input, 0);
        self.jump_if(Condition::Negative, fail, LabelDistance::Far);
        self.bind(check_done.p());
    }

    pub unsafe fn try_change_float64_to_index(
        &self,
        result: Register,
        value: XMMRegister,
        success: Ptr<Label>,
        fail: Ptr<Label>,
    ) {
        // Truncating conversion of the input float64 value to an int32.
        self.cvttpd2dq(SCRATCH_DOUBLE_REG, value);
        // Convert that int32 value back to float64.
        self.cvtdq2pd(SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        // Check that the result of the float64->int32->float64 is equal to
        // the input (i.e. that the conversion didn't truncate).
        self.ucomisd::<XMMRegister>(value, SCRATCH_DOUBLE_REG);
        self.jump_if(Condition::ParityEven, fail, LabelDistance::Far);
        self.jump_if(Condition::NOT_EQUAL, fail, LabelDistance::Far);
        // Move to general purpose register.
        self.cvttsd2si(result, value);
        self.jump(success, LabelDistance::Far);
    }

    pub unsafe fn osr_prologue(&self, graph: Ptr<Graph>) {
        rt::dcheck!(graph.is_osr());
        check!(!graph.has_recursive_calls(), c"!graph->has_recursive_calls()");
        let source_frame_size = graph.min_maglev_stackslots_for_unoptimized_frame_size();
        Assembler::movq::<Register, Register>(self, SCRATCH_REGISTER, RBP);
        self.subq_ps::<Register, Register>(SCRATCH_REGISTER, RSP);
        Assembler::cmpq::<Register, Immediate>(
            self,
            SCRATCH_REGISTER,
            Immediate::new(
                (source_frame_size as i32)
                    .wrapping_mul(SYSTEM_POINTER_SIZE)
                    .wrapping_add(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP),
            ),
        );
        self.sbx_check(Condition::Equal, AbortReason::OsrUnexpectedStackSize);
        let target_frame_size = graph.tagged_stack_slots().wrapping_add(graph.untagged_stack_slots());
        check_le!(source_frame_size, target_frame_size, c"source_frame_size <= target_frame_size");
        if source_frame_size < target_frame_size {
            self.move_register_i32(SCRATCH_REGISTER, 0);
            let additional_tagged: u32 = if source_frame_size < graph.tagged_stack_slots() {
                graph.tagged_stack_slots().wrapping_sub(source_frame_size)
            } else {
                0
            };
            for _ in 0..additional_tagged as usize {
                self.pushq(SCRATCH_REGISTER);
            }
            let size_so_far = source_frame_size.wrapping_add(additional_tagged);
            check_le!(size_so_far, target_frame_size, c"size_so_far <= target_frame_size");
            if size_so_far < target_frame_size {
                self.subq_ps::<Register, Immediate>(
                    RSP,
                    Immediate::new(
                        target_frame_size.wrapping_sub(size_so_far).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as i32,
                    ),
                );
            }
        }
    }

    pub unsafe fn prologue(&self, graph: Ptr<Graph>) {
        rt::dcheck!(!graph.is_osr());
        self.code_entry();
        if FlagValues::DEBUG_CODE.to_value() {
            self.assert_not_deoptimized(RBX);
        }
        if graph.has_recursive_calls() {
            self.bind_jump_target(self.code_gen_state().entry_label());
        }
        self.enter_frame(StackFrame::MAGLEV);
        // Save arguments in frame.
        // TODO(leszeks): Consider eliding this frame if we don't make any calls
        // that could clobber these registers.
        self.push::<_, PushAllHelper<Register>>(CONTEXT_REGISTER);
        self.push::<_, PushAllHelper<Register>>(JS_FUNCTION_REGISTER); // Callee's JS function.
        self.push::<_, PushAllHelper<Register>>(JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER); // Actual argument count.
        // Initialize stack slots.
        if graph.tagged_stack_slots() > 0 {
            // TODO(leszeks): Consider filling with xmm + movdqa instead.
            self.move_register_i32(RAX, 0);
            // Magic value. Experimentally, an unroll size of 8 doesn't seem any
            // worse than fully unrolled pushes.
            let loop_unroll_size: i32 = 8;
            let tagged_slots = graph.tagged_stack_slots() as i32;
            if tagged_slots < 2 * loop_unroll_size {
                // If the frame is small enough, just unroll the frame fill
                // completely.
                for _ in 0..tagged_slots {
                    self.pushq(RAX);
                }
            } else {
                // Extract the first few slots to round to the unroll size.
                let first_slots = tagged_slots % loop_unroll_size;
                for _ in 0..first_slots {
                    self.pushq(RAX);
                }
                self.move_register_i32(RBX, tagged_slots / loop_unroll_size);
                // We enter the loop unconditionally, so make sure we need to loop at
                // least once.
                rt::dcheck!(tagged_slots / loop_unroll_size > 0);
                let mut loop_ = Label::new();
                self.bind(loop_.p());
                for _ in 0..loop_unroll_size {
                    self.pushq(RAX);
                }
                self.decl::<Register>(RBX);
                self.j(Condition::Greater, loop_.p(), LabelDistance::Far);
            }
        }
        if graph.untagged_stack_slots() > 0 {
            // Extend rsp by the size of the remaining untagged part of the frame,
            // no need to initialise these.
            self.subq_ps::<Register, Immediate>(
                RSP,
                Immediate::new((graph.untagged_stack_slots() as i32).wrapping_mul(SYSTEM_POINTER_SIZE)),
            );
        }
    }

    pub unsafe fn maybe_emit_deopt_builtins_call(
        &self,
        eager_deopt_count: usize,
        eager_deopt_entry: Ptr<Label>,
        lazy_deopt_count: usize,
        lazy_deopt_entry: Ptr<Label>,
    ) {
    }

    pub unsafe fn move_external_reference(&self, dst: ExternalReference, imm: i32) {
        rt::object!(temps = TemporaryRegisterScope::construct(self.p()));
        let scratch = temps.acquire_scratch();
        Assembler::movq::<Operand, Immediate>(
            self,
            self.external_reference_as_operand_external_reference(dst, scratch),
            Immediate::new(imm),
        );
    }
}
