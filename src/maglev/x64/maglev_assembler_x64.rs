// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/x64/maglev-assembler-x64-inl.h, src/maglev/x64/maglev-assembler-x64.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::{
    BOUNDED_SIZE_SHIFT, HEAP_OBJECT_TAG, WEAK_HEAP_OBJECT_TAG, smi_values_are31_bits, smi_values_are32_bits,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::iterator::{ne_iterator, reverse_iterator};
use crate::lib::ranges::{
    TransformViewArgsFromToClosure, TransformViewArgsFromToClosure_8, TransformViewArgsFromToClosure_9, eq_iterator,
    transform_view, transform_view_iterator,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_573_VALUE, source_location};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::{BitFieldBool0U8, BitFieldBool1U8};
use crate::src::base::iterator::{iterator_range, make_iterator_range, reversed, reversed_ref};
use crate::src::base::logging::{check, check_le_3, unreachable};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::macro_assembler::ComparisonMode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssembler, SharedMacroAssemblerBase,
};
use crate::src::codegen::x64::macro_assembler_x64;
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
use crate::src::compiler::heap_refs::{HeapObjectRef, NativeContextRef};
use crate::src::copies::lib::iterator::ne_register;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::frames::{StackFrame, StackFrameType};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_assembler::{
    CharCodeMaskMode, MaglevAssembler, MapCompare, RepeatIterator, SaveRegisterStateForCall, StackSlot,
    TemporaryRegisterScopeBase, TemporaryRegisterScopeBaseSavedData, ToFn, ToFn_2, ToFn_3, ZoneLabelRef,
    allocate_builtin, allocate_slow_plain_i32, allocate_slow_plain_register, space_allocation_limit_address,
    space_allocation_top_address,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{MaglevCodeGenState, to_register};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_ir::{
    ArgsFromToClosure, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckTypedArrayValid, ConstInput,
    FIXED_INPUT_COUNT_4, HeapConstant, Input, NodeBase, Opcode, RegisterSnapshot, RootConstant, SmiConstant,
    StackArgsClosure, ValueNode,
};
use crate::src::objects::contexts::{ContextCell, ContextCellState, NativeContext};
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
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, SlicedString, String, ThinString};
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use rt::offset_of;

#[inline]
pub unsafe fn condition_for_float64(operation: Operation) -> Condition {
    match operation {
        Operation::Equal | Operation::StrictEqual => Condition::equal,
        Operation::LessThan => Condition::below,
        Operation::LessThanOrEqual => Condition::below_equal,
        Operation::GreaterThan => Condition::above,
        Operation::GreaterThanOrEqual => Condition::above_equal,
        _ => unreachable!(),
    }
}

#[inline]
pub unsafe fn condition_for_nan() -> Condition { Condition::parity_even }

#[inline]
pub unsafe fn scale_factor_from_int(n: i32) -> ScaleFactor {
    match n {
        1 => ScaleFactor::times_1,
        2 => ScaleFactor::times_2,
        4 => ScaleFactor::times_4,
        8 => ScaleFactor::times_8,
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScope {
    pub masm: *mut MaglevAssembler,
    pub prev_scope: *mut TemporaryRegisterScope,
    pub available: RegListBase<Register>,
    pub available_double: RegListBase<XMMRegister>,
    pub has_scratch_register: bool,
    pub has_double_scratch_register: bool,
}

impl TemporaryRegisterScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TemporaryRegisterScopeBase::destroy(this as *mut TemporaryRegisterScopeBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporaryRegisterScopeSavedData {
    pub base: TemporaryRegisterScopeBaseSavedData,
    pub has_scratch_register: bool,
    pub has_double_scratch_register: bool,
}

impl TemporaryRegisterScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, masm: *mut MaglevAssembler) {
        TemporaryRegisterScopeBase::construct(this as *mut TemporaryRegisterScopeBase, masm);
        (*this).has_scratch_register =
            if !(*this).prev_scope.is_null() { (*(*this).prev_scope).has_scratch_register } else { true };
        (*this).has_double_scratch_register =
            if !(*this).prev_scope.is_null() { (*(*this).prev_scope).has_double_scratch_register } else { true };
    }

    #[inline]
    pub unsafe fn construct_with_saved_data(
        this: *mut Self,
        masm: *mut MaglevAssembler,
        saved_data: *const TemporaryRegisterScopeSavedData,
    ) {
        TemporaryRegisterScopeBase::construct_with_saved_data(
            this as *mut TemporaryRegisterScopeBase,
            masm,
            (*saved_data).base,
        );
        (*this).has_scratch_register = (*saved_data).has_scratch_register;
        (*this).has_double_scratch_register = (*saved_data).has_double_scratch_register;
    }

    #[inline]
    pub unsafe fn acquire_scratch(this: *mut Self) -> Register {
        check!((*this).has_scratch_register, c"has_scratch_register_");
        (*this).has_scratch_register = false;
        SCRATCH_REGISTER
    }

    #[inline]
    pub unsafe fn acquire_scratch_double(this: *mut Self) -> XMMRegister {
        check!((*this).has_double_scratch_register, c"has_double_scratch_register_");
        (*this).has_double_scratch_register = false;
        SCRATCH_DOUBLE_REG
    }

    #[inline]
    pub unsafe fn include_scratch(this: *mut Self, reg: Register) { (*this).has_scratch_register = true; }

    #[inline]
    pub unsafe fn copy_for_defer(this: *mut Self) -> TemporaryRegisterScopeSavedData {
        TemporaryRegisterScopeSavedData {
            base: TemporaryRegisterScopeBase::copy_for_defer_base(this as *mut TemporaryRegisterScopeBase),
            has_scratch_register: (*this).has_scratch_register,
            has_double_scratch_register: (*this).has_double_scratch_register,
        }
    }

    #[inline]
    pub unsafe fn reset_to_default_impl(this: *mut Self) {
        (*this).has_scratch_register = true;
        (*this).has_double_scratch_register = true;
    }
}

impl rt::Destroy for TemporaryRegisterScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TemporaryRegisterScope) { TemporaryRegisterScope::destroy(this) }
}

impl MapCompare {
    #[inline]
    pub unsafe fn new(masm: *mut MaglevAssembler, object: Register, map_count: usize) -> Self {
        let mut this = Self { masm, object, map_count, map: RegisterBase::<Register>::no_reg() };
        if this.map_count != 1 {
            this.map = TemporaryRegisterScopeBase::acquire(
                MaglevAssembler::scratch_register_scope(this.masm) as *mut TemporaryRegisterScopeBase
            );
            MacroAssembler::load_map(this.masm as *mut MacroAssembler, this.map, this.object);
        }
        this
    }

    #[inline]
    pub unsafe fn generate(
        this: *mut Self,
        map: Handle<Map>,
        cond: Condition,
        if_true: *mut Label,
        distance: LabelDistance,
    ) {
        if (*this).map_count == 1 {
            MacroAssembler::cmp_operand_object(
                (*this).masm as *mut MacroAssembler,
                field_operand((*this).object, offset_of!(HeapObject, map) as i32),
                Handle::<Object>::from_handle::<Map>(map),
            );
            MaglevAssembler::jump_if((*this).masm, cond, if_true, distance);
        } else {
            MaglevAssembler::compare_tagged_and_jump_if_heap_object(
                (*this).masm,
                (*this).map,
                Handle::<HeapObject>::from_handle::<Map>(map),
                cond,
                if_true,
                distance,
            );
        }
    }

    #[inline]
    pub unsafe fn get_map(this: *mut Self) -> Register {
        if (*this).map_count == 1 {
            // Load the map; the object is in register_for_map_compare. This
            // avoids loading the map in the fast path of CheckMapsWithMigration.
            MacroAssembler::load_map((*this).masm as *mut MacroAssembler, SCRATCH_REGISTER, (*this).object);
            SCRATCH_REGISTER
        } else {
            (*this).map
        }
    }

    /// For counting the temporaries needed by the above operations:
    #[inline]
    pub unsafe fn temporary_count(map_count: usize) -> i32 { if map_count == 1 { 0 } else { 1 } }
}

#[inline]
pub unsafe fn push_input(masm: *mut MaglevAssembler, input: ConstInput) {
    if (*input.operand()).is_constant() {
        ValueNode::load_to_register(input.node(), masm, SCRATCH_REGISTER);
        MaglevAssembler::push::<Register>(masm, SCRATCH_REGISTER);
    } else {
        // TODO(leszeks): Consider special casing the value. (Toon: could possibly
        // be done through Input directly?)
        let operand = AllocatedOperand::cast_instruction_operand(input.operand());
        if InstructionOperand::is_register(&raw const operand.base.base) {
            MaglevAssembler::push::<Register>(masm, operand.base.get_register());
        } else {
            MaglevAssembler::push::<Operand>(masm, MaglevAssembler::get_stack_slot(masm, operand));
        }
    }
}

#[inline]
pub unsafe fn push_iterator<T: Copy, const N: usize>(masm: *mut MaglevAssembler, mut range: transform_view<T>)
where
    T: Call<i32, Input, N, (), 0>,
{
    let mut begin = transform_view::<T>::begin(&raw mut range);
    let end = transform_view::<T>::end(&raw mut range);
    while !eq_iterator::<T>(begin, end) {
        let value = begin.deref::<Input, N>();
        MaglevAssembler::push_3::<Input, PushAllHelperInput, 0>(masm, value);
        transform_view_iterator::<T>::inc(&raw mut begin);
    }
}

#[inline]
pub unsafe fn push_iterator_reverse<T: Copy, const N: usize>(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view_iterator<T>>,
) where
    T: Call<i32, Input, N, (), 0>,
{
    let range_2 =
        reversed_ref::<iterator_range<transform_view_iterator<T>>, transform_view_iterator<T>>(&raw mut range);
    let mut begin = iterator_range::<reverse_iterator<transform_view_iterator<T>>>::begin_2(&raw const range_2);
    let end = iterator_range::<reverse_iterator<transform_view_iterator<T>>>::end_2(&raw const range_2);
    while ne_iterator::<T>(begin, end) {
        let item = begin.deref_5::<N>();
        MaglevAssembler::push_3::<Input, PushAllHelperInput, 0>(masm, item);
        reverse_iterator::<transform_view_iterator<T>>::inc(&raw mut begin);
    }
}

#[inline]
pub unsafe fn push_iterator_reverse_maglev_assembler<T: Copy>(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view_iterator<ArgsFromToClosure<4, T>>>,
    args: iterator_range<RepeatIterator>,
) {
    PushAllHelper::<iterator_range<RepeatIterator>>::push_reverse_register(masm, args);
    let range_2 = reversed_ref::<
        iterator_range<transform_view_iterator<ArgsFromToClosure<4, T>>>,
        transform_view_iterator<ArgsFromToClosure<4, T>>,
    >(&raw mut range);
    let mut begin = iterator_range::<reverse_iterator<transform_view_iterator<ArgsFromToClosure<4, T>>>>::begin_2(
        &raw const range_2,
    );
    let end =
        iterator_range::<reverse_iterator<transform_view_iterator<ArgsFromToClosure<4, T>>>>::end_2(&raw const range_2);
    while ne_iterator::<ArgsFromToClosure<4, T>>(begin, end) {
        let item = begin.deref_5::<{ FIXED_INPUT_COUNT_4 }>();
        MaglevAssembler::push_3::<Input, PushAllHelperInput, 0>(masm, item);
        reverse_iterator::<transform_view_iterator<ArgsFromToClosure<4, T>>>::inc(&raw mut begin);
    }
}

#[inline]
pub unsafe fn push_iterator_reverse_register(masm: *mut MaglevAssembler, range: iterator_range<RepeatIterator>) {
    let range_2 =
        reversed::<iterator_range<RepeatIterator>, reverse_iterator<RepeatIterator>, iterator_range<RepeatIterator>>(
            range,
        );
    let mut begin = range_2.begin();
    let end = range_2.end();
    while ne_register(begin, end) {
        let item = begin.deref_register();
        MaglevAssembler::push::<Register>(masm, item);
        reverse_iterator::<RepeatIterator>::inc(&raw mut begin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperInputI32<Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperInputArgsFromToClosure<Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperInput {
    pub _empty: u8,
}

impl PushAllHelperInput {
    #[inline]
    pub unsafe fn push(masm: *mut MaglevAssembler, arg: Input) { push_input(masm, ConstInput::new(arg)); }
}

impl<T: Copy> PushAllHelperInputI32<transform_view<ArgsFromToClosure<4, T>>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: *mut MaglevAssembler,
        arg: Input,
        args: transform_view<ArgsFromToClosure<4, T>>,
        args_4: iterator_range<RepeatIterator>,
    ) {
        PushAllHelper_2::<transform_view<ArgsFromToClosure<4, T>>, iterator_range<RepeatIterator>>::push_reverse(
            masm, args, args_4,
        );
        push_input(masm, ConstInput::new(arg));
    }
}

impl<const N: usize, T: Copy> PushAllHelperInputArgsFromToClosure<transform_view<ArgsFromToClosure<N, T>>> {
    #[inline]
    pub unsafe fn push_reverse<const M: usize>(
        masm: *mut MaglevAssembler,
        arg: Input,
        args: transform_view<ArgsFromToClosure<N, T>>,
    ) {
        PushAllHelper::<transform_view<ArgsFromToClosure<N, T>>>::push_reverse::<M>(masm, args);
        push_input(masm, ConstInput::new(arg));
    }
}

pub trait Push<Args0, const N: usize>: Sized {
    unsafe fn push(masm: *mut MaglevAssembler, arg: Args0);
}

impl Push<Input, 0> for PushAllHelperInput {
    #[inline(always)]
    unsafe fn push(masm: *mut MaglevAssembler, arg: Input) { PushAllHelperInput::push(masm, arg) }
}

pub trait PushReverse_2<Args0, Args1, Args2>: Sized {
    unsafe fn push_reverse(masm: *mut MaglevAssembler, arg: Args0, args: Args1, args_4: Args2);
}

impl<T: Copy> PushReverse_2<Input, transform_view<ArgsFromToClosure<4, T>>, iterator_range<RepeatIterator>>
    for PushAllHelperInputI32<transform_view<ArgsFromToClosure<4, T>>>
{
    #[inline(always)]
    unsafe fn push_reverse(
        masm: *mut MaglevAssembler,
        arg: Input,
        args: transform_view<ArgsFromToClosure<4, T>>,
        args_4: iterator_range<RepeatIterator>,
    ) {
        PushAllHelperInputI32::<transform_view<ArgsFromToClosure<4, T>>>::push_reverse(masm, arg, args, args_4)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_2<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type PushAllHelperI32 = PushAllHelper_2<TransformViewArgsFromToClosure_8, iterator_range<RepeatIterator>>;

pub type PushAllHelperI32_2 = PushAllHelper_2<TransformViewArgsFromToClosure_9, iterator_range<RepeatIterator>>;

pub type PushAllHelperI32_3 = PushAllHelper_2<TransformViewArgsFromToClosure, iterator_range<RepeatIterator>>;

pub type PushAllHelperFeedbackVector = PushAllHelper_2<Handle<FeedbackVector>, transform_view<StackArgsClosure>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelperFunctionTemplateInfo {
    pub _empty: u8,
}

pub type PushAllHelperSharedFunctionInfo = PushAllHelper_2<Handle<SharedFunctionInfo>, Handle<FeedbackCell>>;

pub type PushAllHelperRegisterMap = PushAllHelper_2<Register, Handle<Map>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_3<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type PushAllHelperRegisterRegister = PushAllHelper_3<Register, Register, Register>;

pub type PushAllHelperSmi = PushAllHelper_3<TaggedSmi, Handle<FeedbackVector>, transform_view<StackArgsClosure>>;

pub type PushAllHelperTaggedIndex =
    PushAllHelper_3<TaggedTaggedIndex, Handle<FeedbackVector>, transform_view<StackArgsClosure>>;

impl<T: Copy> PushAllHelper<transform_view<T>> {
    #[inline]
    pub unsafe fn push_i32<const N: usize>(masm: *mut MaglevAssembler, arg: transform_view<T>)
    where
        T: Call<i32, Input, N, (), 0>,
    {
        push_iterator::<T, N>(masm, arg);
    }

    #[inline]
    pub unsafe fn push_reverse<const N: usize>(masm: *mut MaglevAssembler, mut arg: transform_view<T>)
    where
        T: Call<i32, Input, N, (), 0>,
    {
        push_iterator_reverse::<T, N>(
            masm,
            make_iterator_range::<transform_view_iterator<T>>(
                transform_view::<T>::begin(&raw mut arg),
                transform_view::<T>::end(&raw mut arg),
            ),
        );
    }
}

impl<T: Copy> PushAllHelper<Handle<T>> {
    #[inline]
    pub unsafe fn push(masm: *mut MaglevAssembler, arg: Handle<T>) {
        MacroAssembler::push_heap_object(masm as *mut MacroAssembler, Handle::<HeapObject>::from_handle::<T>(arg));
    }
}

impl PushAllHelperFunctionTemplateInfo {
    #[inline]
    pub unsafe fn push(
        masm: *mut MaglevAssembler,
        arg: Handle<FunctionTemplateInfo>,
        args: Register,
        args_4: Register,
        args_5: Register,
    ) {
        MacroAssembler::push_heap_object(
            masm as *mut MacroAssembler,
            Handle::<HeapObject>::from_handle::<FunctionTemplateInfo>(arg),
        );
        PushAllHelperRegisterRegister::push(masm, args, args_4, args_5);
    }
}

impl PushAllHelperSharedFunctionInfo {
    #[inline]
    pub unsafe fn push(masm: *mut MaglevAssembler, arg: Handle<SharedFunctionInfo>, args: Handle<FeedbackCell>) {
        MacroAssembler::push_heap_object(
            masm as *mut MacroAssembler,
            Handle::<HeapObject>::from_handle::<SharedFunctionInfo>(arg),
        );
        PushAllHelper::<Handle<FeedbackCell>>::push(masm, args);
    }
}

impl<Args0: Copy> PushAllHelper<Args0> {
    #[inline]
    pub unsafe fn push_2(masm: *mut MaglevAssembler, arg: Args0)
    where
        MacroAssembler: macro_assembler_x64::Push<Args0>,
    {
        <MacroAssembler as macro_assembler_x64::Push<Args0>>::push(masm as *mut MacroAssembler, arg);
    }
}

impl PushAllHelperRegisterMap {
    #[inline]
    pub unsafe fn push(masm: *mut MaglevAssembler, arg: Register, args: Handle<Map>) {
        MacroAssembler::push_register(masm as *mut MacroAssembler, arg);
        PushAllHelper::<Handle<Map>>::push(masm, args);
    }
}

impl PushAllHelperRegisterRegister {
    #[inline]
    pub unsafe fn push(masm: *mut MaglevAssembler, arg: Register, args: Register, args_4: Register) {
        MacroAssembler::push_register(masm as *mut MacroAssembler, arg);
        PushAllHelper_2::<Register, Register>::push(masm, args, args_4);
    }
}

impl PushAllHelper_2<Register, Register> {
    #[inline]
    pub unsafe fn push(masm: *mut MaglevAssembler, arg: Register, args: Register) {
        MacroAssembler::push_register(masm as *mut MacroAssembler, arg);
        PushAllHelper::<Register>::push_2(masm, args);
    }
}

impl<T: Copy> PushAllHelper_2<transform_view<ArgsFromToClosure<4, T>>, iterator_range<RepeatIterator>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: *mut MaglevAssembler,
        mut arg: transform_view<ArgsFromToClosure<4, T>>,
        args: iterator_range<RepeatIterator>,
    ) {
        push_iterator_reverse_maglev_assembler::<T>(
            masm,
            make_iterator_range::<transform_view_iterator<ArgsFromToClosure<4, T>>>(
                transform_view::<ArgsFromToClosure<4, T>>::begin(&raw mut arg),
                transform_view::<ArgsFromToClosure<4, T>>::end(&raw mut arg),
            ),
            args,
        );
    }
}

impl PushAllHelper<iterator_range<RepeatIterator>> {
    #[inline]
    pub unsafe fn push_reverse_register(masm: *mut MaglevAssembler, arg: iterator_range<RepeatIterator>) {
        push_iterator_reverse_register(masm, arg);
    }
}

impl PushAllHelperFeedbackVector {
    #[inline]
    pub unsafe fn push_reverse_feedback_vector(
        masm: *mut MaglevAssembler,
        arg: Handle<FeedbackVector>,
        args: transform_view<StackArgsClosure>,
    ) {
        PushAllHelper::<transform_view<StackArgsClosure>>::push_reverse::<0>(masm, args);
        MaglevAssembler::push_3::<Handle<FeedbackVector>, PushAllHelper<Handle<FeedbackVector>>, 0>(masm, arg);
    }
}

impl PushAllHelper<Handle<FeedbackVector>> {
    #[inline]
    pub unsafe fn push_reverse_feedback_vector(masm: *mut MaglevAssembler, arg: Handle<FeedbackVector>) {
        MaglevAssembler::push_3::<Handle<FeedbackVector>, PushAllHelper<Handle<FeedbackVector>>, 0>(masm, arg);
    }
}

impl<Args0: Copy> PushAllHelper_3<Args0, Handle<FeedbackVector>, transform_view<StackArgsClosure>> {
    #[inline]
    pub unsafe fn push_reverse(
        masm: *mut MaglevAssembler,
        arg: Args0,
        args: Handle<FeedbackVector>,
        args_4: transform_view<StackArgsClosure>,
    ) where
        MacroAssembler: macro_assembler_x64::Push<Args0>,
    {
        PushAllHelperFeedbackVector::push_reverse_feedback_vector(masm, args, args_4);
        MaglevAssembler::push::<Args0>(masm, arg);
    }
}

pub trait Push_2<Args0, Args1>: Sized {
    unsafe fn push(masm: *mut MaglevAssembler, arg: Args0, args: Args1);
}

impl<T: Copy, const N: usize> Push<transform_view<T>, N> for PushAllHelper<transform_view<T>>
where
    T: Call<i32, Input, N, (), 0>,
{
    #[inline(always)]
    unsafe fn push(masm: *mut MaglevAssembler, arg: transform_view<T>) {
        PushAllHelper::<transform_view<T>>::push_i32::<N>(masm, arg)
    }
}

impl<T: Copy> Push<Handle<T>, 0> for PushAllHelper<Handle<T>> {
    #[inline(always)]
    unsafe fn push(masm: *mut MaglevAssembler, arg: Handle<T>) { PushAllHelper::<Handle<T>>::push(masm, arg) }
}

impl Push_2<Handle<SharedFunctionInfo>, Handle<FeedbackCell>> for PushAllHelperSharedFunctionInfo {
    #[inline(always)]
    unsafe fn push(masm: *mut MaglevAssembler, arg: Handle<SharedFunctionInfo>, args: Handle<FeedbackCell>) {
        PushAllHelperSharedFunctionInfo::push(masm, arg, args)
    }
}

impl Push_2<Register, Handle<Map>> for PushAllHelperRegisterMap {
    #[inline(always)]
    unsafe fn push(masm: *mut MaglevAssembler, arg: Register, args: Handle<Map>) {
        PushAllHelperRegisterMap::push(masm, arg, args)
    }
}

impl Push_2<Register, Register> for PushAllHelper_2<Register, Register> {
    #[inline(always)]
    unsafe fn push(masm: *mut MaglevAssembler, arg: Register, args: Register) {
        PushAllHelper_2::<Register, Register>::push(masm, arg, args)
    }
}

pub trait PushReverse<Args0, const N: usize>: Sized {
    unsafe fn push_reverse(masm: *mut MaglevAssembler, arg: Args0);
}

impl<T: Copy, const N: usize> PushReverse<transform_view<T>, N> for PushAllHelper<transform_view<T>>
where
    T: Call<i32, Input, N, (), 0>,
{
    #[inline(always)]
    unsafe fn push_reverse(masm: *mut MaglevAssembler, arg: transform_view<T>) {
        PushAllHelper::<transform_view<T>>::push_reverse::<N>(masm, arg)
    }
}

impl PushReverse<Handle<FeedbackVector>, 0> for PushAllHelper<Handle<FeedbackVector>> {
    #[inline(always)]
    unsafe fn push_reverse(masm: *mut MaglevAssembler, arg: Handle<FeedbackVector>) {
        PushAllHelper::<Handle<FeedbackVector>>::push_reverse_feedback_vector(masm, arg)
    }
}

impl<Args0: Copy> PushReverse_2<Args0, Handle<FeedbackVector>, transform_view<StackArgsClosure>>
    for PushAllHelper_3<Args0, Handle<FeedbackVector>, transform_view<StackArgsClosure>>
where
    MacroAssembler: macro_assembler_x64::Push<Args0>,
{
    #[inline(always)]
    unsafe fn push_reverse(
        masm: *mut MaglevAssembler,
        arg: Args0,
        args: Handle<FeedbackVector>,
        args_4: transform_view<StackArgsClosure>,
    ) {
        PushAllHelper_3::<Args0, Handle<FeedbackVector>, transform_view<StackArgsClosure>>::push_reverse(
            masm, arg, args, args_4,
        )
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn push_3<T0: Copy, T: Copy, const N: usize>(this: *mut Self, vals: T0)
    where
        T: Push<T0, N>,
    {
        <T as Push<T0, N>>::push(this, vals);
    }

    #[inline]
    pub unsafe fn push_2<T0: Copy, T1: Copy>(this: *mut Self, vals: T0, vals_2: T1)
    where
        PushAllHelper_2<T0, T1>: Push_2<T0, T1>,
    {
        <PushAllHelper_2<T0, T1> as Push_2<T0, T1>>::push(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn push<T0: Copy>(this: *mut Self, vals: T0)
    where
        MacroAssembler: macro_assembler_x64::Push<T0>,
    {
        PushAllHelper::<T0>::push_2(this, vals);
    }

    #[inline]
    pub unsafe fn push_reverse<T0: Copy, const N: usize>(this: *mut Self, vals: T0)
    where
        PushAllHelper<T0>: PushReverse<T0, N>,
    {
        <PushAllHelper<T0> as PushReverse<T0, N>>::push_reverse(this, vals);
    }

    #[inline]
    pub unsafe fn push_reverse_2<T0: Copy, T1: Copy, T2: Copy, T: Copy>(
        this: *mut Self,
        vals: T0,
        vals_2: T1,
        vals_3: T2,
    ) where
        T: PushReverse_2<T0, T1, T2>,
    {
        <T as PushReverse_2<T0, T1, T2>>::push_reverse(this, vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn push_reverse_i32<const N: usize, T: Copy, const M: usize>(
        this: *mut Self,
        vals: Input,
        vals_2: transform_view<ArgsFromToClosure<N, T>>,
    ) {
        PushAllHelperInputArgsFromToClosure::<transform_view<ArgsFromToClosure<N, T>>>::push_reverse::<M>(
            this, vals, vals_2,
        );
    }

    #[inline]
    pub unsafe fn move_repr<Dest: Copy, Source: Copy>(
        this: *mut Self,
        repr: MachineRepresentation,
        dst: Dest,
        src: Source,
    ) where
        Assembler: EmitMov<Dest, Source>,
    {
        match repr {
            MachineRepresentation::Word32 => {
                Assembler::movl::<Dest, Source>(this as *mut Assembler, dst, src);
            }
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::Word64 => {
                Assembler::movq::<Dest, Source>(this as *mut Assembler, dst, src);
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn push_register(
        this: *mut Self,
        vals: Handle<FunctionTemplateInfo>,
        vals_2: Register,
        vals_3: Register,
        vals_4: Register,
    ) {
        PushAllHelperFunctionTemplateInfo::push(this, vals, vals_2, vals_3, vals_4);
    }

    #[inline]
    pub unsafe fn bind_jump_target(this: *mut Self, label: *mut Label) {
        MacroAssembler::bind_jump_target(this as *mut MacroAssembler, label);
    }

    #[inline]
    pub unsafe fn bind_block(this: *mut Self, block: *mut BasicBlock) {
        Assembler::bind(this as *mut Assembler, BasicBlock::label(block));
    }

    /// Returns the condition code satisfied if tagging is successful. Only use
    /// this when smi_values_are31_bits(); otherwise use SmiTag(dst, src).
    #[inline]
    pub unsafe fn try_smi_tag_int32(this: *mut Self, dst: Register, src: Register) -> Condition {
        check!(!smi_values_are32_bits(), c"!SmiValuesAre32Bits()");
        Self::move_register_register(this, dst, src);
        Assembler::addl::<Register, Register>(this as *mut Assembler, dst, dst);
        Condition::NoOverflow
    }

    /// Try to smi-tag {obj}. Result is thrown away. Only use this when
    /// smi_values_are31_bits().
    #[inline]
    pub unsafe fn check_int32_is_smi(this: *mut Self, obj: Register, fail: *mut Label, mut scratch: Register) {
        check!(!smi_values_are32_bits(), c"!SmiValuesAre32Bits()");
        if scratch.base.eq(RegisterBase::<Register>::no_reg().base) {
            scratch = SCRATCH_REGISTER;
        }
        Assembler::movl::<Register, Register>(this as *mut Assembler, scratch, obj);
        Assembler::addl::<Register, Register>(this as *mut Assembler, scratch, scratch);
        Self::jump_if(this, Condition::Overflow, fail, LabelDistance::Far);
    }

    /// Add/Subtract a constant (not smi tagged) to a smi. Jump to {fail} if the
    /// result doesn't fit.
    #[inline]
    pub unsafe fn smi_add_constant_register(
        this: *mut Self,
        dst: Register,
        src: Register,
        value: i32,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::move_register_register(this, dst, src);
        if value != 0 {
            if smi_values_are31_bits() {
                Assembler::addl::<Register, Immediate>(
                    this as *mut Assembler,
                    dst,
                    Immediate::from_smi(Smi::from_int(value)),
                );
            } else {
                Self::move_register_smi(this, SCRATCH_REGISTER, Smi::from_int(value));
                Assembler::addq::<Register, Register>(this as *mut Assembler, dst, SCRATCH_REGISTER);
            }
            Self::jump_if(this, Condition::Overflow, fail, distance);
        }
    }

    #[inline]
    pub unsafe fn smi_sub_constant_register(
        this: *mut Self,
        dst: Register,
        src: Register,
        value: i32,
        fail: *mut Label,
        distance: LabelDistance,
    ) {
        Self::move_register_register(this, dst, src);
        if value != 0 {
            if smi_values_are31_bits() {
                Assembler::subl::<Register, Immediate>(
                    this as *mut Assembler,
                    dst,
                    Immediate::from_smi(Smi::from_int(value)),
                );
            } else {
                Self::move_register_smi(this, SCRATCH_REGISTER, Smi::from_int(value));
                Assembler::subq_ps::<Register, Register>(this as *mut Assembler, dst, SCRATCH_REGISTER);
            }
            Self::jump_if(this, Condition::Overflow, fail, distance);
        }
    }

    #[inline]
    pub unsafe fn move_heap_number(this: *mut Self, dst: Register, value: f64) {
        Assembler::movq_heap_number(this as *mut Assembler, dst, value);
    }

    #[inline]
    pub unsafe fn is_root_constant(this: *mut Self, input: Input, root_index: RootIndex) -> Condition {
        if InstructionOperand::is_register(input.operand()) {
            MacroAssembler::compare_root_register(
                this as *mut MacroAssembler,
                to_register(input.operand()),
                root_index,
                ComparisonMode::Default,
            );
        } else {
            MacroAssembler::compare_root(
                this as *mut MacroAssembler,
                Self::to_mem_operand(this, input.operand()),
                root_index,
            );
        }
        Condition::equal
    }

    #[inline]
    pub unsafe fn get_frame_pointer(this: *mut Self) -> Register { RBP }

    #[inline]
    pub unsafe fn get_stack_slot(this: *mut Self, operand: AllocatedOperand) -> Operand {
        rt::local!(v = Operand::construct(RBP, Self::get_frame_pointer_offset_for_stack_slot(this, operand)));
        *v
    }

    #[inline]
    pub unsafe fn to_mem_operand(this: *mut Self, operand: *const InstructionOperand) -> Operand {
        Self::get_stack_slot(this, AllocatedOperand::cast_instruction_operand(operand))
    }

    #[inline]
    pub unsafe fn build_typed_array_data_pointer(this: *mut Self, data_pointer: Register, object: Register) {
        Self::load_external_pointer_field(
            this,
            data_pointer,
            field_operand(object, offset_of!(JSTypedArray, external_pointer) as i32),
        );
        if JSTypedArray::MAX_SIZE_IN_HEAP == 0 {
            return;
        }
        let base = SCRATCH_REGISTER;
        Assembler::movl::<Register, Operand>(
            this as *mut Assembler,
            base,
            field_operand(object, offset_of!(JSTypedArray, base_pointer) as i32),
        );
        Assembler::addq::<Register, Register>(this as *mut Assembler, data_pointer, base);
    }

    #[inline]
    pub unsafe fn typed_array_element_operand(
        this: *mut Self,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) -> Operand {
        rt::local!(v = Operand::construct_with_index(data_pointer, index, scale_factor_from_int(element_size), 0));
        *v
    }

    #[inline]
    pub unsafe fn store_data_view_element(
        this: *mut Self,
        value: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address = Operand::construct_with_index(data_pointer, index, ScaleFactor::times_1, 0));
        Self::store_field(this, *element_address, value, element_size);
    }

    #[inline]
    pub unsafe fn load_data_view_element(
        this: *mut Self,
        result: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address = Operand::construct_with_index(data_pointer, index, ScaleFactor::times_1, 0));
        Self::load_signed_field(this, result, *element_address, element_size);
    }

    #[inline]
    pub unsafe fn load_unsigned_data_view_element(
        this: *mut Self,
        result: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address = Operand::construct_with_index(data_pointer, index, ScaleFactor::times_1, 0));
        Self::load_unsigned_field(this, result, *element_address, element_size);
    }

    #[inline]
    pub unsafe fn load_tagged_field_by_index(
        this: *mut Self,
        result: Register,
        object: Register,
        index: Register,
        scale: i32,
        offset: i32,
    ) {
        Self::load_tagged_field(
            this,
            result,
            field_operand_register(object, index, scale_factor_from_int(scale), offset),
        );
    }

    #[inline]
    pub unsafe fn load_bounded_size_from_object(this: *mut Self, result: Register, object: Register, offset: i32) {
        Assembler::movq::<Register, Operand>(this as *mut Assembler, result, field_operand(object, offset));
        Assembler::shrq_register(this as *mut Assembler, result, Immediate::new(BOUNDED_SIZE_SHIFT as i32));
    }

    #[inline]
    pub unsafe fn load_external_pointer_field(this: *mut Self, result: Register, operand: Operand) {
        MacroAssembler::load_sandboxed_pointer_field(this as *mut MacroAssembler, result, operand);
    }

    #[inline]
    pub unsafe fn load_fixed_array_element(this: *mut Self, result: Register, array: Register, index: Register) {
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::assert_object_type_in_range(
                this,
                array,
                instance_types::FIRST_FIXED_ARRAY_TYPE,
                instance_types::LAST_FIXED_ARRAY_TYPE,
                AbortReason::UnexpectedValue,
            );
            Self::compare_int32_and_assert_i32(
                this,
                index,
                0,
                Condition::UnsignedGreaterThanEqual,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        Self::load_tagged_field_by_index(
            this,
            result,
            array,
            index,
            TAGGED_SIZE,
            FixedArray::offset_of_data_start_fixed_array(),
        );
    }

    #[inline]
    pub unsafe fn load_tagged_field_without_decompressing(
        this: *mut Self,
        result: Register,
        object: Register,
        offset: i32,
    ) {
        MacroAssembler::load_tagged_field_without_decompressing(
            this as *mut MacroAssembler,
            result,
            field_mem_operand(object, offset),
        );
    }

    #[inline]
    pub unsafe fn load_fixed_array_element_without_decompressing(
        this: *mut Self,
        result: Register,
        array: Register,
        index: Register,
    ) {
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::assert_object_type_in_range(
                this,
                array,
                instance_types::FIRST_FIXED_ARRAY_TYPE,
                instance_types::LAST_FIXED_ARRAY_TYPE,
                AbortReason::UnexpectedValue,
            );
            Self::compare_int32_and_assert_i32(
                this,
                index,
                0,
                Condition::UnsignedGreaterThanEqual,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        MacroAssembler::load_tagged_field_without_decompressing(
            this as *mut MacroAssembler,
            result,
            field_operand_register(
                array,
                index,
                ScaleFactor::times_tagged_size,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
    }

    #[inline]
    pub unsafe fn load_fixed_double_array_element(
        this: *mut Self,
        result: XMMRegister,
        array: Register,
        index: Register,
    ) {
        if FlagValues::DEBUG_CODE.to_bool() {
            Self::assert_object_type(
                this,
                array,
                instance_types::FIXED_DOUBLE_ARRAY_TYPE,
                AbortReason::UnexpectedValue,
            );
            Self::compare_int32_and_assert_i32(
                this,
                index,
                0,
                Condition::UnsignedGreaterThanEqual,
                AbortReason::UnexpectedNegativeValue,
            );
        }
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            this as *mut SharedMacroAssemblerBase,
            result,
            field_operand_register(array, index, ScaleFactor::times_8, FixedDoubleArray::offset_of_data_start()),
        );
    }

    #[inline]
    pub unsafe fn store_fixed_double_array_element(
        this: *mut Self,
        array: Register,
        index: Register,
        value: XMMRegister,
    ) {
        SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            field_operand_register(array, index, ScaleFactor::times_8, FixedDoubleArray::offset_of_data_start()),
            value,
        );
    }

    #[inline]
    pub unsafe fn load_signed_field(this: *mut Self, result: Register, operand: Operand, size: i32) {
        if size == 1 {
            Assembler::movsxbl_operand(this as *mut Assembler, result, operand);
        } else if size == 2 {
            Assembler::movsxwl_operand(this as *mut Assembler, result, operand);
        } else {
            Assembler::movl::<Register, Operand>(this as *mut Assembler, result, operand);
        }
    }

    #[inline]
    pub unsafe fn load_unsigned_field(this: *mut Self, result: Register, operand: Operand, size: i32) {
        if size == 1 {
            Assembler::movzxbl::<Operand>(this as *mut Assembler, result, operand);
        } else if size == 2 {
            Assembler::movzxwl(this as *mut Assembler, result, operand);
        } else {
            Assembler::movl::<Register, Operand>(this as *mut Assembler, result, operand);
        }
    }

    #[inline]
    pub unsafe fn set_slot_address_for_tagged_field(
        this: *mut Self,
        slot_reg: Register,
        object: Register,
        offset: i32,
    ) {
        Assembler::leaq(this as *mut Assembler, slot_reg, field_operand(object, offset));
    }

    #[inline]
    pub unsafe fn set_slot_address_for_fixed_array_element(
        this: *mut Self,
        slot_reg: Register,
        object: Register,
        index: Register,
    ) {
        Assembler::leaq(
            this as *mut Assembler,
            slot_reg,
            field_operand_register(
                object,
                index,
                ScaleFactor::times_tagged_size,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
        );
    }

    #[inline]
    pub unsafe fn store_tagged_field_no_write_barrier(this: *mut Self, object: Register, offset: i32, value: Register) {
        MacroAssembler::store_tagged_field_register(this as *mut MacroAssembler, field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn store_tagged_field_no_write_barrier_value_node(
        this: *mut Self,
        object: Register,
        offset: i32,
        constant: *mut ValueNode,
    ) {
        match NodeBase::opcode(&raw const (*constant).base.base) {
            Opcode::SmiConstant => {
                MacroAssembler::store_tagged_field(
                    this as *mut MacroAssembler,
                    field_operand(object, offset),
                    Immediate::from_smi(SmiConstant::value(NodeBase::cast::<SmiConstant>(
                        &raw mut (*constant).base.base,
                    ))),
                );
            }
            Opcode::RootConstant => {
                MacroAssembler::store_tagged_field(
                    this as *mut MacroAssembler,
                    field_operand(object, offset),
                    Immediate::new(MacroAssemblerBase::read_only_root_ptr(
                        this as *mut MacroAssemblerBase,
                        RootConstant::index(NodeBase::cast::<RootConstant>(&raw mut (*constant).base.base)),
                    ) as i32),
                );
            }
            Opcode::HeapConstant => {
                Self::store_tagged_field_no_write_barrier_heap_object(
                    this,
                    object,
                    offset,
                    HeapObjectRef::object(&HeapConstant::object(NodeBase::cast::<HeapConstant>(
                        &raw mut (*constant).base.base,
                    ))),
                );
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn store_tagged_field_no_write_barrier_heap_object(
        this: *mut Self,
        object: Register,
        offset: i32,
        constant: Handle<HeapObject>,
    ) {
        let mut root_index = RootIndex::UndefinedValue;
        if RootsTable::is_root_handle(
            Isolate::roots_table(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            constant,
            &raw mut root_index,
        ) && MacroAssemblerBase::can_be_immediate(root_index)
        {
            MacroAssembler::store_tagged_field(
                this as *mut MacroAssembler,
                field_operand(object, offset),
                Immediate::new(
                    MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, root_index) as i32
                ),
            );
            return;
        }
        // Embed the compressed object as a relocatable immediate, like
        // {MacroAssembler::Move(Register, Handle<HeapObject>, RelocInfo::Mode)} does
        // for the register form. Maglev code is never isolate-independent, so no
        // root-relative load is needed.
        let index = AssemblerBase::add_embedded_object(this as *mut AssemblerBase, constant);
        MacroAssembler::store_tagged_field(
            this as *mut MacroAssembler,
            field_operand(object, offset),
            Immediate::with_rmode(index as i32, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT),
        );
    }

    #[inline]
    pub unsafe fn store_fixed_array_element_no_write_barrier(
        this: *mut Self,
        array: Register,
        index: Register,
        value: Register,
    ) {
        MacroAssembler::store_tagged_field_register(
            this as *mut MacroAssembler,
            field_operand_register(
                array,
                index,
                ScaleFactor::times_tagged_size,
                FixedArray::offset_of_data_start_fixed_array(),
            ),
            value,
        );
    }

    #[inline]
    pub unsafe fn store_tagged_signed_field(this: *mut Self, object: Register, offset: i32, value: Register) {
        MacroAssembler::store_tagged_field_register(this as *mut MacroAssembler, field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn store_tagged_signed_field_smi(this: *mut Self, object: Register, offset: i32, value: TaggedSmi) {
        MacroAssembler::store_tagged_signed_field(this as *mut MacroAssembler, field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn store_int32_field(this: *mut Self, object: Register, offset: i32, value: i32) {
        Assembler::movl::<Operand, Immediate>(
            this as *mut Assembler,
            field_operand(object, offset),
            Immediate::new(value),
        );
    }

    #[inline]
    pub unsafe fn store_field(this: *mut Self, operand: Operand, value: Register, size: i32) {
        if size == 1 {
            Assembler::movb_operand(this as *mut Assembler, operand, value);
        } else if size == 2 {
            Assembler::movw_operand(this as *mut Assembler, operand, value);
        } else {
            Assembler::movl::<Operand, Register>(this as *mut Assembler, operand, value);
        }
    }

    #[inline]
    pub unsafe fn store_trusted_pointer_field_no_write_barrier(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
    ) {
        MacroAssembler::store_trusted_pointer_field(this as *mut MacroAssembler, field_operand(object, offset), value);
    }

    #[inline]
    pub unsafe fn reverse_byte_order(this: *mut Self, value: Register, size: i32) {
        if size == 2 {
            Assembler::bswapl(this as *mut Assembler, value);
            Assembler::sarl_register(this as *mut Assembler, value, Immediate::new(16));
        } else if size == 4 {
            Assembler::bswapl(this as *mut Assembler, value);
        }
    }

    #[inline]
    pub unsafe fn reverse_byte_order_unsigned(this: *mut Self, value: Register, size: i32) {
        if size == 2 {
            Assembler::bswapl(this as *mut Assembler, value);
            Assembler::shrl_register(this as *mut Assembler, value, Immediate::new(16));
        } else if size == 4 {
            Assembler::bswapl(this as *mut Assembler, value);
        }
    }

    #[inline]
    pub unsafe fn stack_slot_operand(this: *mut Self, stack_slot: StackSlot) -> Operand {
        rt::local!(v = Operand::construct(RBP, stack_slot.index));
        *v
    }

    #[inline]
    pub unsafe fn increment_int32(this: *mut Self, reg: Register) {
        Assembler::incl::<Register>(this as *mut Assembler, reg);
    }

    #[inline]
    pub unsafe fn decrement_int32(this: *mut Self, reg: Register) {
        Assembler::decl::<Register>(this as *mut Assembler, reg);
    }

    #[inline]
    pub unsafe fn add_int32(this: *mut Self, reg: Register, amount: i32) {
        Assembler::addl::<Register, Immediate>(this as *mut Assembler, reg, Immediate::new(amount));
    }

    #[inline]
    pub unsafe fn add_int32_register(this: *mut Self, reg: Register, other: Register) {
        Assembler::addl::<Register, Register>(this as *mut Assembler, reg, other);
    }

    #[inline]
    pub unsafe fn add_int32_register_with_amount(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.eq(src.base) {
            Self::add_int32(this, dst, amount);
        } else {
            Assembler::leal(this as *mut Assembler, dst, {
                rt::local!(v = Operand::construct(src, amount));
                *v
            });
        }
    }

    #[inline]
    pub unsafe fn and_int32(this: *mut Self, reg: Register, mask: i32) {
        Assembler::andl_register::<Immediate>(this as *mut Assembler, reg, Immediate::new(mask));
    }

    #[inline]
    pub unsafe fn and_int32_register(this: *mut Self, dst: Register, src: Register, mask: i32) {
        if dst.base.ne(src.base) {
            Self::move_register_register(this, dst, src);
        }
        Self::and_int32(this, dst, mask);
    }

    #[inline]
    pub unsafe fn or_int32(this: *mut Self, reg: Register, mask: i32) {
        Assembler::orl_register::<Immediate>(this as *mut Assembler, reg, Immediate::new(mask));
    }

    #[inline]
    pub unsafe fn or_int32_register(this: *mut Self, reg: Register, other: Register) {
        Assembler::orl_register::<Register>(this as *mut Assembler, reg, other);
    }

    #[inline]
    pub unsafe fn shift_left(this: *mut Self, reg: Register, amount: i32) {
        Assembler::shll_register(this as *mut Assembler, reg, Immediate::new(amount));
    }

    #[inline]
    pub unsafe fn load_address(this: *mut Self, dst: Register, location: Operand) {
        Assembler::leaq(this as *mut Assembler, dst, location);
    }

    #[inline]
    pub unsafe fn make_weak(this: *mut Self, dst: Register, src: Register) {
        if dst.base.ne(src.base) {
            Self::move_register_register(this, dst, src);
        }
        Assembler::orq_register::<Immediate>(this as *mut Assembler, dst, Immediate::new(WEAK_HEAP_OBJECT_TAG));
    }

    #[inline]
    pub unsafe fn emit_enter_exit_frame(
        this: *mut Self,
        extra_slots: i32,
        frame_type: StackFrameType,
        scratch: Register,
    ) {
        MacroAssembler::enter_exit_frame(this as *mut MacroAssembler, extra_slots, frame_type);
    }
}

pub trait Move_3<T>: Sized {
    unsafe fn move_(this: *mut MaglevAssembler, dst: StackSlot, src: T);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_(this: *mut Self, dst: StackSlot, src: Register) {
        Assembler::movq::<Operand, Register>(this as *mut Assembler, Self::stack_slot_operand(this, dst), src);
    }
}

impl Move_3<Register> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: StackSlot, src: Register) { MaglevAssembler::move_(this, dst, src) }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_xmm_register(this: *mut Self, dst: StackSlot, src: XMMRegister) {
        SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            Self::stack_slot_operand(this, dst),
            src,
        );
    }
}

impl Move_3<XMMRegister> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: StackSlot, src: XMMRegister) {
        MaglevAssembler::move_xmm_register(this, dst, src)
    }
}

pub trait Move_2<T>: Sized {
    unsafe fn move_(this: *mut MaglevAssembler, dst: T, src: StackSlot);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register(this: *mut Self, dst: Register, src: StackSlot) {
        Assembler::movq::<Register, Operand>(this as *mut Assembler, dst, Self::stack_slot_operand(this, src));
    }
}

impl Move_2<Register> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, src: StackSlot) { MaglevAssembler::move_register(this, dst, src) }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_xmm_register_xmm_register(this: *mut Self, dst: XMMRegister, src: StackSlot) {
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            Self::stack_slot_operand(this, src),
        );
    }
}

impl Move_2<XMMRegister> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: XMMRegister, src: StackSlot) {
        MaglevAssembler::move_xmm_register_xmm_register(this, dst, src)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_operand(this: *mut Self, dst: Operand, src: Register) {
        Assembler::movq::<Operand, Register>(this as *mut Assembler, dst, src);
    }
}

pub trait Move<T, U>: Sized {
    unsafe fn move_(this: *mut MaglevAssembler, dst: T, src: U);
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_tagged_index(this: *mut Self, dst: Register, i: TaggedTaggedIndex) {
        MacroAssembler::move_tagged_index(this as *mut MacroAssembler, dst, i);
    }
}

impl Move<Register, TaggedTaggedIndex> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, i: TaggedTaggedIndex) {
        MaglevAssembler::move_register_tagged_index(this, dst, i)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_xmm_register_xmm_register_xmm_register(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        MacroAssembler::move_xmm_register_xmm_register(this as *mut MacroAssembler, dst, src);
    }
}

impl Move<XMMRegister, XMMRegister> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        MaglevAssembler::move_xmm_register_xmm_register_xmm_register(this, dst, src)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_smi(this: *mut Self, dst: Register, src: TaggedSmi) {
        MacroAssembler::move_smi(this as *mut MacroAssembler, dst, src);
    }
}

impl Move<Register, TaggedSmi> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, src: TaggedSmi) {
        MaglevAssembler::move_register_smi(this, dst, src)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_external_reference(this: *mut Self, dst: Register, src: ExternalReference) {
        MacroAssembler::move_external_reference(this as *mut MacroAssembler, dst, src);
    }
}

impl Move<Register, ExternalReference> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, src: ExternalReference) {
        MaglevAssembler::move_register_external_reference(this, dst, src)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_operand(this: *mut Self, dst: Register, src: Operand) {
        MacroAssembler::move_operand_register(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn move_register_register(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::move_register(this as *mut MacroAssembler, dst, src);
    }
}

impl Move<Register, Register> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, src: Register) {
        MaglevAssembler::move_register_register(this, dst, src)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_i32(this: *mut Self, dst: Register, i: i32) {
        // Move as a uint32 to avoid sign extension.
        MacroAssembler::move_(this as *mut MacroAssembler, dst, i as u32 as isize);
    }
}

impl Move<Register, i32> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, i: i32) { MaglevAssembler::move_register_i32(this, dst, i) }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_u32(this: *mut Self, dst: Register, i: u32) {
        // Move as a uint32 to avoid sign extension.
        MacroAssembler::move_(this as *mut MacroAssembler, dst, i as isize);
    }
}

impl Move<Register, u32> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, i: u32) { MaglevAssembler::move_register_u32(this, dst, i) }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_register_trusted_pointer_tag(this: *mut Self, dst: Register, i: TrustedPointerTag) {
        MacroAssembler::move_(this as *mut MacroAssembler, dst, i as isize);
    }

    #[inline]
    pub unsafe fn move_xmm_register_xmm_register_f64(this: *mut Self, dst: XMMRegister, n: f64) {
        MacroAssembler::move_xmm_register_f64(this as *mut MacroAssembler, dst, n);
    }

    #[inline]
    pub unsafe fn move_xmm_register_xmm_register_float64(this: *mut Self, dst: XMMRegister, n: Float64) {
        MacroAssembler::move_xmm_register_usize(this as *mut MacroAssembler, dst, n.get_bits());
    }

    #[inline]
    pub unsafe fn move_register_heap_object(this: *mut Self, dst: Register, obj: Handle<HeapObject>) {
        if Self::try_load_root(this, dst, obj) {
            return;
        }
        MacroAssembler::move_heap_object(this as *mut MacroAssembler, dst, obj, RelocInfoMode::FULL_EMBEDDED_OBJECT);
    }
}

impl Move<Register, Handle<HeapObject>> for MaglevAssembler {
    #[inline(always)]
    unsafe fn move_(this: *mut Self, dst: Register, obj: Handle<HeapObject>) {
        MaglevAssembler::move_register_heap_object(this, dst, obj)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn move_tagged(this: *mut Self, dst: Register, obj: Handle<HeapObject>) {
        MacroAssembler::move_heap_object(
            this as *mut MacroAssembler,
            dst,
            obj,
            RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT,
        );
    }

    #[inline]
    pub unsafe fn move_register_isize(this: *mut Self, dst: Register, p: isize) {
        MacroAssembler::move_(this as *mut MacroAssembler, dst, p);
    }

    #[inline]
    pub unsafe fn load_int32(this: *mut Self, dst: Register, src: Operand) {
        Assembler::movl::<Register, Operand>(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn store_int32(this: *mut Self, dst: Operand, src: Register) {
        Assembler::movl::<Operand, Register>(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn load_float32(this: *mut Self, dst: XMMRegister, src: Operand) {
        SharedMacroAssemblerBase::movss::<XMMRegister, Operand>(this as *mut SharedMacroAssemblerBase, dst, src);
        MacroAssembler::cvtss2sd(this as *mut MacroAssembler, dst, dst);
    }

    #[inline]
    pub unsafe fn store_float32(this: *mut Self, dst: Operand, src: XMMRegister) {
        MacroAssembler::cvtsd2ss(this as *mut MacroAssembler, SCRATCH_DOUBLE_REG, src);
        SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            SCRATCH_DOUBLE_REG,
        );
    }

    #[inline]
    pub unsafe fn load_float64(this: *mut Self, dst: XMMRegister, src: Operand) {
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(this as *mut SharedMacroAssemblerBase, dst, src);
    }

    #[inline]
    pub unsafe fn store_float64(this: *mut Self, dst: Operand, src: XMMRegister) {
        SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(this as *mut SharedMacroAssemblerBase, dst, src);
    }

    #[inline]
    pub unsafe fn load_unaligned_float32(this: *mut Self, dst: XMMRegister, base: Register, index: Register) {
        Self::load_float32(this, dst, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
            *v
        });
    }

    #[inline]
    pub unsafe fn load_unaligned_float32_and_reverse_byte_order(
        this: *mut Self,
        dst: XMMRegister,
        base: Register,
        index: Register,
    ) {
        Assembler::movl::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
            *v
        });
        Assembler::bswapl(this as *mut Assembler, SCRATCH_REGISTER);
        SharedMacroAssemblerBase::movd::<XMMRegister, Register>(
            this as *mut SharedMacroAssemblerBase,
            dst,
            SCRATCH_REGISTER,
        );
        MacroAssembler::cvtss2sd(this as *mut MacroAssembler, dst, dst);
    }

    #[inline]
    pub unsafe fn store_unaligned_float32(this: *mut Self, base: Register, index: Register, src: XMMRegister) {
        Self::store_float32(
            this,
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
                *v
            },
            src,
        );
    }

    #[inline]
    pub unsafe fn reverse_byte_order_and_store_unaligned_float32(
        this: *mut Self,
        base: Register,
        index: Register,
        src: XMMRegister,
    ) {
        MacroAssembler::cvtsd2ss(this as *mut MacroAssembler, SCRATCH_DOUBLE_REG, src);
        SharedMacroAssemblerBase::movd::<Register, XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_REGISTER,
            SCRATCH_DOUBLE_REG,
        );
        Assembler::bswapl(this as *mut Assembler, SCRATCH_REGISTER);
        Assembler::movl::<Operand, Register>(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn load_unaligned_float64(this: *mut Self, dst: XMMRegister, base: Register, index: Register) {
        Self::load_float64(this, dst, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
            *v
        });
    }

    #[inline]
    pub unsafe fn load_unaligned_float64_and_reverse_byte_order(
        this: *mut Self,
        dst: XMMRegister,
        base: Register,
        index: Register,
    ) {
        Assembler::movq::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
            *v
        });
        Assembler::bswapq(this as *mut Assembler, SCRATCH_REGISTER);
        MacroAssembler::movq(this as *mut MacroAssembler, dst, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn store_unaligned_float64(this: *mut Self, base: Register, index: Register, src: XMMRegister) {
        Self::store_float64(
            this,
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
                *v
            },
            src,
        );
    }

    #[inline]
    pub unsafe fn reverse_byte_order_and_store_unaligned_float64(
        this: *mut Self,
        base: Register,
        index: Register,
        src: XMMRegister,
    ) {
        MacroAssembler::movq_register(this as *mut MacroAssembler, SCRATCH_REGISTER, src);
        Assembler::bswapq(this as *mut Assembler, SCRATCH_REGISTER);
        Assembler::movq::<Operand, Register>(
            this as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(base, index, ScaleFactor::times_1, 0));
                *v
            },
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn sign_extend32_to64_bits(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxlq(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn negate_int32(this: *mut Self, val: Register) { Assembler::negl(this as *mut Assembler, val); }

    #[inline]
    pub unsafe fn to_uint8_clamped(
        this: *mut Self,
        result: Register,
        value: XMMRegister,
        min: *mut Label,
        max: *mut Label,
        done: *mut Label,
    ) {
        Self::move_xmm_register_xmm_register_f64(this, SCRATCH_DOUBLE_REG, 0.0);
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            value,
        );
        // Set to 0 if NaN.
        Assembler::j(this as *mut Assembler, Condition::parity_even, min, LabelDistance::Far);
        Assembler::j(this as *mut Assembler, Condition::above_equal, min, LabelDistance::Far);
        Self::move_xmm_register_xmm_register_f64(this, SCRATCH_DOUBLE_REG, 255.0);
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            value,
            SCRATCH_DOUBLE_REG,
        );
        Assembler::j(this as *mut Assembler, Condition::above_equal, max, LabelDistance::Far);
        // if value in [0, 255], then round up to the nearest.
        SharedMacroAssemblerBase::roundsd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            value,
            RoundingMode::RoundToNearest,
        );
        Self::truncate_double_to_int32(this, result, SCRATCH_DOUBLE_REG);
        Assembler::jmp(this as *mut Assembler, done, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn deopt_if_buffer_not_valid(
        this: *mut Self,
        array: Register,
        scratch: Register,
        mode: TypedArrayAccessMode,
        node: *mut CheckTypedArrayValid,
    ) {
        // A detached buffer leads to megamorphic feedback, so we won't have a deopt
        // loop if we deopt here.
        Self::load_tagged_field(this, scratch, field_operand(array, offset_of!(JSArrayBufferView, buffer) as i32));
        Self::load_tagged_field(this, scratch, field_operand(scratch, offset_of!(JSArrayBuffer, bit_field) as i32));
        Assembler::testl::<Register, Immediate>(
            this as *mut Assembler,
            scratch,
            Immediate::new(JSArrayBuffer::not_valid_mask(mode) as i32),
        );
        Self::emit_eager_deopt_if::<CheckTypedArrayValid>(
            this,
            Condition::not_zero,
            DeoptimizeReason::ArrayBufferWasDetached,
            node,
        );
    }

    #[inline]
    pub unsafe fn load_byte(this: *mut Self, dst: Register, src: Operand) {
        Assembler::movzxbl::<Operand>(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn is_callable_and_not_undetectable(this: *mut Self, map: Register, scratch: Register) -> Condition {
        Assembler::movb(this as *mut Assembler, scratch, field_operand(map, offset_of!(Map, bit_field) as i32));
        Assembler::andl_register::<Immediate>(
            this as *mut Assembler,
            scratch,
            Immediate::new(BitFieldBool1U8::MASK_BOOL as i32 | BitFieldBool0U8::MASK_BOOL as i32),
        );
        Assembler::cmpl::<Register, Immediate>(
            this as *mut Assembler,
            scratch,
            Immediate::new(BitFieldBool0U8::MASK_BOOL as i32),
        );
        Condition::Equal
    }

    #[inline]
    pub unsafe fn is_not_callable_nor_undetactable(this: *mut Self, map: Register, scratch: Register) -> Condition {
        Assembler::testb_operand(
            this as *mut Assembler,
            field_operand(map, offset_of!(Map, bit_field) as i32),
            Immediate::new(BitFieldBool1U8::MASK_BOOL as i32 | BitFieldBool0U8::MASK_BOOL as i32),
        );
        Condition::Equal
    }

    #[inline]
    pub unsafe fn load_instance_type(this: *mut Self, instance_type: Register, heap_object: Register) {
        MacroAssembler::load_map(this as *mut MacroAssembler, instance_type, heap_object);
        Assembler::movzxwl(
            this as *mut Assembler,
            instance_type,
            field_operand(instance_type, offset_of!(Map, instance_type) as i32),
        );
    }

    #[inline]
    pub unsafe fn jump_if_object_type(
        this: *mut Self,
        heap_object: Register,
        type_: InstanceType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::is_object_type(this as *mut MacroAssembler, heap_object, type_, SCRATCH_REGISTER);
        Self::jump_if(this, Condition::Equal, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_object_type(
        this: *mut Self,
        heap_object: Register,
        type_: InstanceType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::is_object_type(this as *mut MacroAssembler, heap_object, type_, SCRATCH_REGISTER);
        Self::jump_if(this, Condition::NotEqual, target, distance);
    }

    #[inline]
    pub unsafe fn assert_object_type(this: *mut Self, heap_object: Register, type_: InstanceType, reason: AbortReason) {
        MacroAssembler::is_object_type(this as *mut MacroAssembler, heap_object, type_, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn branch_on_object_type(
        this: *mut Self,
        heap_object: Register,
        type_: InstanceType,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::is_object_type(this as *mut MacroAssembler, heap_object, type_, SCRATCH_REGISTER);
        Self::branch_label(
            this,
            Condition::Equal,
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
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::is_object_type_in_range(
            this as *mut MacroAssembler,
            heap_object,
            lower_limit,
            higher_limit,
            SCRATCH_REGISTER,
        );
        Self::jump_if(this, Condition::UnsignedGreaterThan, target, distance);
    }

    #[inline]
    pub unsafe fn assert_object_type_in_range(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        reason: AbortReason,
    ) {
        MacroAssembler::is_object_type_in_range(
            this as *mut MacroAssembler,
            heap_object,
            lower_limit,
            higher_limit,
            SCRATCH_REGISTER,
        );
    }

    #[inline]
    pub unsafe fn branch_on_object_type_in_range(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::is_object_type_in_range(
            this as *mut MacroAssembler,
            heap_object,
            lower_limit,
            higher_limit,
            SCRATCH_REGISTER,
        );
        Self::branch_label(
            this,
            Condition::UnsignedLessThanEqual,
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
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_js_any_is_not_primitive(
            this as *mut MacroAssembler,
            heap_object,
            SCRATCH_REGISTER,
            target,
            distance,
            Condition::UnsignedGreaterThanEqual,
        );
    }

    #[inline]
    pub unsafe fn jump_if_object_not_in_range(
        this: *mut Self,
        heap_object: Register,
        lower_limit: u32,
        higher_limit: u32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        // Only allowed for comparisons against RORoots.
        MacroAssembler::compare_range(this as *mut MacroAssembler, heap_object, lower_limit, higher_limit);
        Self::jump_if(this, Condition::UnsignedGreaterThan, target, distance);
    }

    #[inline]
    pub unsafe fn assert_object_in_range(
        this: *mut Self,
        heap_object: Register,
        lower_limit: u32,
        higher_limit: u32,
        reason: AbortReason,
    ) {
        // Only allowed for comparisons against RORoots.
        MacroAssembler::compare_range(this as *mut MacroAssembler, heap_object, lower_limit, higher_limit);
    }

    #[inline]
    pub unsafe fn compare_map_with_root(this: *mut Self, object: Register, index: RootIndex, scratch: Register) {
        if MacroAssemblerBase::can_be_immediate(index) {
            Assembler::cmp_tagged::<Operand, Immediate>(
                this as *mut Assembler,
                field_operand(object, offset_of!(HeapObject, map) as i32),
                Immediate::new(MacroAssemblerBase::read_only_root_ptr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        MacroAssembler::load_map(this as *mut MacroAssembler, scratch, object);
        MacroAssembler::compare_root_register(this as *mut MacroAssembler, scratch, index, ComparisonMode::Default);
    }

    #[inline]
    pub unsafe fn compare_instance_type(this: *mut Self, map: Register, instance_type: InstanceType) {
        MacroAssembler::cmp_instance_type(this as *mut MacroAssembler, map, instance_type);
    }

    #[inline]
    pub unsafe fn compare_instance_type_range(
        this: *mut Self,
        map: Register,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> Condition {
        MacroAssembler::cmp_instance_type_range(
            this as *mut MacroAssembler,
            map,
            instance_type_out,
            lower_limit,
            higher_limit,
        );
        Condition::UnsignedLessThanEqual
    }

    #[inline]
    pub unsafe fn compare_float64_and_jump_if(
        this: *mut Self,
        src1: XMMRegister,
        src2: XMMRegister,
        cond: Condition,
        target: *mut Label,
        nan_failed: *mut Label,
        distance: LabelDistance,
    ) {
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, src1, src2);
        // Ucomisd sets these flags accordingly:
        //   UNORDERED(one of the operands is a NaN): ZF,PF,CF := 111;
        //   GREATER_THAN: ZF,PF,CF := 000;
        //   LESS_THAN: ZF,PF,CF := 001;
        //   EQUAL: ZF,PF,CF := 100;
        // Since ZF can be set by NaN or EQUAL, we check for NaN first.
        Self::jump_if(this, condition_for_nan(), nan_failed, LabelDistance::Far);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_float64_and_branch(
        this: *mut Self,
        src1: XMMRegister,
        src2: XMMRegister,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
        nan_failed: *mut BasicBlock,
    ) {
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, src1, src2);
        Self::jump_if(this, condition_for_nan(), BasicBlock::label(nan_failed), LabelDistance::Far);
        Self::branch(this, cond, if_true, if_false, next_block);
    }

    #[inline]
    pub unsafe fn prepare_call_c_function(this: *mut Self, num_reg_arguments: i32, num_double_registers: i32) {
        MacroAssembler::prepare_call_c_function(
            this as *mut MacroAssembler,
            num_reg_arguments.wrapping_add(num_double_registers),
        );
    }

    #[inline]
    pub unsafe fn call_self(this: *mut Self) {
        MacroAssembler::call_label(
            this as *mut MacroAssembler,
            MaglevCodeGenState::entry_label(Self::code_gen_state(this)),
        );
    }

    #[inline]
    pub unsafe fn jump(this: *mut Self, target: *mut Label, distance: LabelDistance) {
        // Any eager deopts should go through jump_if to enable us to support the
        // `--deopt-every-n-times` stress mode. See emit_eager_deopt_stress.
        Assembler::jmp(this as *mut Assembler, target, distance);
    }

    #[inline]
    pub unsafe fn jump_to_deopt(this: *mut Self, target: *mut Label) {
        Assembler::jmp(this as *mut Assembler, target, LabelDistance::Far);
    }

    #[inline]
    pub unsafe fn emit_eager_deopt_stress(this: *mut Self, target: *mut Label) {
        if (*V8_FLAGS.p()).deopt_every_n_times.to_i32() <= 0 {
            return;
        }
        let counter = ExternalReference::create(IsolateFieldId::StressDeoptCount);
        let mut fallthrough = Label::new();
        // pushfq / popfq to avoid modifying flags.
        Assembler::pushfq(this as *mut Assembler);
        Assembler::decl::<Operand>(
            this as *mut Assembler,
            MacroAssembler::external_reference_as_operand_external_reference(
                this as *mut MacroAssembler,
                counter,
                SCRATCH_REGISTER,
            ),
        );
        Self::jump_if(this, Condition::not_zero, &raw mut fallthrough, LabelDistance::Near);
        AssemblerBase::record_comment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"--deopt-every-n-times hit, jump to eager deopt".as_ptr(),
                __size: 46,
                _of: std::marker::PhantomData,
            },
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_573_VALUE.p() }),
        );
        // mov and jmp do not modify flags.
        Assembler::popfq(this as *mut Assembler);
        Assembler::movl::<Operand, Immediate>(
            this as *mut Assembler,
            MacroAssembler::external_reference_as_operand_external_reference(
                this as *mut MacroAssembler,
                counter,
                SCRATCH_REGISTER,
            ),
            Immediate::new((*V8_FLAGS.p()).deopt_every_n_times.value()),
        );
        Self::jump_to_deopt(this, target);
        Assembler::bind(this as *mut Assembler, &raw mut fallthrough);
        Assembler::popfq(this as *mut Assembler);
    }

    #[inline]
    pub unsafe fn jump_if(this: *mut Self, cond: Condition, target: *mut Label, distance: LabelDistance) {
        // The least common denominator of all eager deopts is that they eventually
        // (should) bottom out in `jump_if`. We use the opportunity here to trigger
        // extra eager deoptimizations with the `--deopt-every-n-times` stress mode.
        // Since `is_deopt_label` is slow we duplicate the test for the flag here.
        if (*V8_FLAGS.p()).deopt_every_n_times.to_i32() > 0 {
            if Self::is_deopt_label(this, target) {
                Self::emit_eager_deopt_stress(this, target);
            }
        }
        Assembler::j(this as *mut Assembler, cond, target, distance);
    }

    #[inline]
    pub unsafe fn jump_if_root(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_equal: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_root(this as *mut MacroAssembler, with, index, if_equal, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_root(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_not_equal: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::jump_if_not_root(this as *mut MacroAssembler, with, index, if_not_equal, distance);
    }

    #[inline]
    pub unsafe fn jump_if_smi(this: *mut Self, src: Register, on_smi: *mut Label, distance: LabelDistance) {
        MacroAssembler::jump_if_smi(this as *mut MacroAssembler, src, on_smi, distance);
    }

    #[inline]
    pub unsafe fn jump_if_not_smi(this: *mut Self, src: Register, on_not_smi: *mut Label, distance: LabelDistance) {
        MacroAssembler::jump_if_not_smi(this as *mut MacroAssembler, src, on_not_smi, distance);
    }

    #[inline]
    pub unsafe fn jump_if_byte(
        this: *mut Self,
        cc: Condition,
        value: Register,
        byte: i32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmpb(this as *mut MacroAssembler, value, byte);
        Assembler::j(this as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn float64_silence_nan(this: *mut Self, value: XMMRegister) {
        MacroAssembler::canonicalize_nan(this as *mut MacroAssembler, value);
    }

    #[inline]
    pub unsafe fn float64_extract_high_word32(this: *mut Self, dst: Register, src: XMMRegister) {
        SharedMacroAssembler::pextrd(this as *mut SharedMacroAssembler, dst, src, 1);
    }

    #[inline]
    pub unsafe fn jump_if_undefined_nan(
        this: *mut Self,
        mut value: XMMRegister,
        mut scratch: Register,
        target: *mut Label,
    ) {
        // TODO(leszeks): Right now this only accepts Zone-allocated target labels.
        // This works because all callsites are jumping to either a deopt, deferred
        // code, or a basic block. If we ever need to jump to an on-stack label, we
        // have to add support for it here change the caller to pass a ZoneLabelRef.
        let mut is_undefined = ZoneLabelRef::unsafe_from_label_pointer(target);
        let mut is_not_undefined = ZoneLabelRef::from_maglev_assembler(this);
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, value, value);
        Self::jump_if(
            this,
            condition_for_nan(),
            Self::make_deferred_code_ref::<
                JumpIfUndefinedNanClosure,
                XMMRegister,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                u8,
                u8,
                usize,
                usize,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
            >(
                this,
                &mut JumpIfUndefinedNanClosure { _empty: 0 },
                &raw mut value,
                &raw mut scratch,
                &raw mut is_undefined,
                &raw mut is_not_undefined,
            ),
            LabelDistance::Far,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut is_not_undefined));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfUndefinedNanClosure {
    pub _empty: u8,
}

impl JumpIfUndefinedNanClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        value: XMMRegister,
        scratch: Register,
        is_undefined: ZoneLabelRef,
        is_not_undefined: ZoneLabelRef,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, value, scratch, is_undefined, is_not_undefined);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: u8, p3: usize, p4: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: XMMRegister,
        scratch: Register,
        mut is_undefined: ZoneLabelRef,
        mut is_not_undefined: ZoneLabelRef,
    ) {
        SharedMacroAssembler::pextrd(masm as *mut SharedMacroAssembler, scratch, value, 1);
        MaglevAssembler::compare_int32_and_jump_if_i32(
            masm,
            scratch,
            UNDEFINED_NAN_UPPER32 as i32,
            Condition::Equal,
            ZoneLabelRef::deref(&raw mut is_undefined),
            LabelDistance::Far,
        );
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut is_not_undefined), LabelDistance::Far);
    }
}

impl ToFn<u8, u8, usize, usize> for JumpIfUndefinedNanClosure {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        JumpIfUndefinedNanClosure::to_fn(this)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn jump_if_undefined_nan_operand(
        this: *mut Self,
        operand: Operand,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::movl::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_operand(operand, DOUBLE_SIZE / 2));
            *v
        });
        Self::compare_int32_and_jump_if_i32(
            this,
            SCRATCH_REGISTER,
            UNDEFINED_NAN_UPPER32 as i32,
            Condition::Equal,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_not_undefined_nan(
        this: *mut Self,
        value: XMMRegister,
        scratch: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Self::jump_if_not_nan(this, value, target, distance);
        SharedMacroAssembler::pextrd(this as *mut SharedMacroAssembler, scratch, value, 1);
        Self::compare_int32_and_jump_if_i32(
            this,
            scratch,
            UNDEFINED_NAN_UPPER32 as i32,
            Condition::NotEqual,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_hole_nan(this: *mut Self, mut value: XMMRegister, mut scratch: Register, target: *mut Label) {
        // TODO(leszeks): Right now this only accepts Zone-allocated target labels.
        // This works because all callsites are jumping to either a deopt, deferred
        // code, or a basic block. If we ever need to jump to an on-stack label, we
        // have to add support for it here change the caller to pass a ZoneLabelRef.
        let mut is_hole = ZoneLabelRef::unsafe_from_label_pointer(target);
        let mut is_not_hole = ZoneLabelRef::from_maglev_assembler(this);
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, value, value);
        Self::jump_if(
            this,
            condition_for_nan(),
            Self::make_deferred_code_ref::<
                JumpIfHoleNanClosure,
                XMMRegister,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
                u8,
                u8,
                usize,
                usize,
                Register,
                ZoneLabelRef,
                ZoneLabelRef,
            >(
                this,
                &mut JumpIfHoleNanClosure { _empty: 0 },
                &raw mut value,
                &raw mut scratch,
                &raw mut is_hole,
                &raw mut is_not_hole,
            ),
            LabelDistance::Far,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut is_not_hole));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpIfHoleNanClosure {
    pub _empty: u8,
}

impl JumpIfHoleNanClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        value: XMMRegister,
        scratch: Register,
        is_hole: ZoneLabelRef,
        is_not_hole: ZoneLabelRef,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, value, scratch, is_hole, is_not_hole);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: u8, p3: usize, p4: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        value: XMMRegister,
        scratch: Register,
        mut is_hole: ZoneLabelRef,
        mut is_not_hole: ZoneLabelRef,
    ) {
        SharedMacroAssembler::pextrd(masm as *mut SharedMacroAssembler, scratch, value, 1);
        MaglevAssembler::compare_int32_and_jump_if_i32(
            masm,
            scratch,
            HOLE_NAN_UPPER32 as i32,
            Condition::Equal,
            ZoneLabelRef::deref(&raw mut is_hole),
            LabelDistance::Far,
        );
        MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut is_not_hole), LabelDistance::Far);
    }
}

impl ToFn<u8, u8, usize, usize> for JumpIfHoleNanClosure {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)> {
        JumpIfHoleNanClosure::to_fn(this)
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn jump_if_hole_nan_operand(
        this: *mut Self,
        operand: Operand,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::movl::<Register, Operand>(this as *mut Assembler, SCRATCH_REGISTER, {
            rt::local!(v = Operand::construct_with_operand(operand, DOUBLE_SIZE / 2));
            *v
        });
        Self::compare_int32_and_jump_if_i32(
            this,
            SCRATCH_REGISTER,
            HOLE_NAN_UPPER32 as i32,
            Condition::Equal,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_not_hole_nan(
        this: *mut Self,
        value: XMMRegister,
        scratch: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Self::jump_if_not_nan(this, value, target, distance);
        SharedMacroAssembler::pextrd(this as *mut SharedMacroAssembler, scratch, value, 1);
        Self::compare_int32_and_jump_if_i32(
            this,
            scratch,
            HOLE_NAN_UPPER32 as i32,
            Condition::NotEqual,
            target,
            distance,
        );
    }

    #[inline]
    pub unsafe fn jump_if_not_nan(this: *mut Self, value: XMMRegister, target: *mut Label, distance: LabelDistance) {
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, value, value);
        Self::jump_if(this, negate_condition(condition_for_nan()), target, distance);
    }

    #[inline]
    pub unsafe fn load_bits_from_word32(this: *mut Self, dst: Register, src: Register, width: i32, shift: i32) {
        if dst.base.ne(src.base) {
            Self::move_register_register(this, dst, src);
        }
        if shift != 0 {
            Assembler::shrl_register(this as *mut Assembler, dst, Immediate::new(shift));
        }
        if shift.wrapping_add(width) < 32 {
            Assembler::andl_register::<Immediate>(
                this as *mut Assembler,
                dst,
                Immediate::new(1i32.wrapping_shl(width as u32).wrapping_sub(1)),
            );
        }
    }

    #[inline]
    pub unsafe fn compare_int32_and_jump_if(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmpl::<Register, Register>(this as *mut Assembler, r1, r2);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_jump_if(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmpq::<Register, Register>(this as *mut Assembler, r1, r2);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int32_and_jump_if_i32(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmp(this as *mut MacroAssembler, r1, value);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int_ptr_and_jump_if_i32(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmpq(this as *mut MacroAssembler, r1, value);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_int32_and_branch_label(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::cmp(this as *mut MacroAssembler, r1, value);
        Self::branch_label(
            this,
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
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        Assembler::cmpl::<Register, Register>(this as *mut Assembler, r1, r2);
        Self::branch_label(
            this,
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
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut Label,
        true_distance: LabelDistance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: LabelDistance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::cmpq(this as *mut MacroAssembler, r1, value);
        Self::branch_label(
            this,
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
    pub unsafe fn compare_int32_and_assert(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        reason: AbortReason,
    ) {
        Assembler::cmpl::<Register, Register>(this as *mut Assembler, r1, r2);
    }

    #[inline]
    pub unsafe fn compare_int32_and_assert_i32(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        reason: AbortReason,
    ) {
        MacroAssembler::cmp(this as *mut MacroAssembler, r1, value);
    }

    #[inline]
    pub unsafe fn compare_smi_and_jump_if(
        this: *mut Self,
        r1: Register,
        value: TaggedSmi,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmp_smi(this as *mut MacroAssembler, r1, value);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_smi_and_assert(
        this: *mut Self,
        r1: Register,
        value: TaggedSmi,
        cond: Condition,
        reason: AbortReason,
    ) {
        if !FlagValues::DEBUG_CODE.to_bool() {
            return;
        }
        MacroAssembler::cmp_smi(this as *mut MacroAssembler, r1, value);
    }

    #[inline]
    pub unsafe fn compare_byte_and_jump_if(
        this: *mut Self,
        left: Operand,
        right: i8,
        cond: Condition,
        scratch: Register,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmpb_operand_operand_immediate(this as *mut Assembler, left, Immediate::new(right as i32));
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_tagged_and_jump_if(
        this: *mut Self,
        r1: Register,
        value: TaggedSmi,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmp_smi(this as *mut MacroAssembler, r1, value);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_tagged_and_jump_if_heap_object(
        this: *mut Self,
        r1: Register,
        obj: Handle<HeapObject>,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        MacroAssembler::cmp_object(this as *mut MacroAssembler, r1, Handle::<Object>::from_handle::<HeapObject>(obj));
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_tagged_and_jump_if_register(
        this: *mut Self,
        src1: Register,
        src2: Register,
        cond: Condition,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::cmp_tagged::<Register, Register>(this as *mut Assembler, src1, src2);
        Self::jump_if(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn compare_double_and_jump_if_zero_or_nan(
        this: *mut Self,
        operand: Operand,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        // Sets scratch register to 0.0.
        SharedMacroAssemblerBase::xorpd(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, SCRATCH_DOUBLE_REG);
        // Sets ZF if equal to 0.0, -0.0 or NaN.
        SharedMacroAssemblerBase::ucomisd::<Operand>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            operand,
        );
        Self::jump_if(this, Condition::Zero, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_any_set(
        this: *mut Self,
        r1: Register,
        mask: i32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::testl::<Register, Immediate>(this as *mut Assembler, r1, Immediate::new(mask));
        Self::jump_if(this, Condition::NotZero, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_any_set_operand(
        this: *mut Self,
        operand: Operand,
        mask: i32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::testl::<Operand, Immediate>(this as *mut Assembler, operand, Immediate::new(mask));
        Self::jump_if(this, Condition::NotZero, target, distance);
    }

    #[inline]
    pub unsafe fn test_uint8_and_jump_if_any_set(
        this: *mut Self,
        operand: Operand,
        mask: u8,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::testb_operand(this as *mut Assembler, operand, Immediate::new(mask as i32));
        Self::jump_if(this, Condition::NotZero, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_all_clear(
        this: *mut Self,
        r1: Register,
        mask: i32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::testl::<Register, Immediate>(this as *mut Assembler, r1, Immediate::new(mask));
        Self::jump_if(this, Condition::Zero, target, distance);
    }

    #[inline]
    pub unsafe fn test_int32_and_jump_if_all_clear_operand(
        this: *mut Self,
        operand: Operand,
        mask: i32,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::testl::<Operand, Immediate>(this as *mut Assembler, operand, Immediate::new(mask));
        Self::jump_if(this, Condition::Zero, target, distance);
    }

    #[inline]
    pub unsafe fn test_uint8_and_jump_if_all_clear(
        this: *mut Self,
        operand: Operand,
        mask: u8,
        target: *mut Label,
        distance: LabelDistance,
    ) {
        Assembler::testb_operand(this as *mut Assembler, operand, Immediate::new(mask as i32));
        Self::jump_if(this, Condition::Zero, target, distance);
    }

    #[inline]
    pub unsafe fn load_context_cell_state(this: *mut Self, state: Register, cell: Register) {
        Assembler::movl::<Register, Operand>(
            this as *mut Assembler,
            state,
            field_mem_operand(cell, offset_of!(ContextCell, state) as i32),
        );
    }

    #[inline]
    pub unsafe fn load_context_cell_int32_value(this: *mut Self, value: Register, cell: Register) {
        Self::assert_context_cell_state(this, cell, ContextCellState::Int32, Condition::Equal);
        Assembler::movl::<Register, Operand>(
            this as *mut Assembler,
            value,
            field_mem_operand(cell, offset_of!(ContextCell, double_value) as i32),
        );
    }

    #[inline]
    pub unsafe fn load_context_cell_float64_value(this: *mut Self, value: XMMRegister, cell: Register) {
        Self::assert_context_cell_state(this, cell, ContextCellState::Float64, Condition::Equal);
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            this as *mut SharedMacroAssemblerBase,
            value,
            field_operand(cell, offset_of!(ContextCell, double_value) as i32),
        );
    }

    #[inline]
    pub unsafe fn load_heap_number_value(this: *mut Self, result: XMMRegister, heap_number: Register) {
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            this as *mut SharedMacroAssemblerBase,
            result,
            field_operand(heap_number, offset_of!(HeapNumber, value) as i32),
        );
    }

    #[inline]
    pub unsafe fn int32_to_double(this: *mut Self, result: XMMRegister, src: Register) {
        MacroAssembler::cvtlsi2sd(this as *mut MacroAssembler, result, src);
    }

    #[inline]
    pub unsafe fn uint32_to_double(this: *mut Self, result: XMMRegister, src: Register) {
        // TODO(leszeks): Cvtlui2sd does a manual movl to clear the top bits of the
        // input register. We could eliminate this movl by ensuring that word32
        // registers are always written with 32-bit ops and not 64-bit ones.
        MacroAssembler::cvtlui2sd(this as *mut MacroAssembler, result, src);
    }

    #[inline]
    pub unsafe fn int_ptr_to_double(this: *mut Self, result: XMMRegister, src: Register) {
        MacroAssembler::cvtqsi2sd(this as *mut MacroAssembler, result, src);
    }

    /// TODO(victorgomes): Import baseline Pop(T...) methods.
    #[inline]
    pub unsafe fn pop(this: *mut Self, dst: Register) { MacroAssembler::pop(this as *mut MacroAssembler, dst); }

    #[inline]
    pub unsafe fn assert_stack_size_correct(this: *mut Self) {
        if FlagValues::SLOW_DEBUG_CODE.to_bool() {
            Assembler::movq::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, RBP);
            Assembler::subq_ps::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, RSP);
            Assembler::cmpq::<Register, Immediate>(
                this as *mut Assembler,
                SCRATCH_REGISTER,
                Immediate::new(
                    MaglevCodeGenState::stack_slots(Self::code_gen_state(this))
                        .wrapping_mul(SYSTEM_POINTER_SIZE)
                        .wrapping_add(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn function_entry_stack_check(this: *mut Self, stack_check_offset: i32) -> Condition {
        let mut stack_cmp_reg = RSP;
        if stack_check_offset > STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES {
            stack_cmp_reg = SCRATCH_REGISTER;
            Assembler::leaq(this as *mut Assembler, stack_cmp_reg, {
                rt::local!(v = Operand::construct(RSP, -stack_check_offset));
                *v
            });
        }
        Assembler::cmpq::<Register, Operand>(
            this as *mut Assembler,
            stack_cmp_reg,
            MacroAssembler::stack_limit_as_operand(this as *mut MacroAssembler, StackLimitKind::InterruptStackLimit),
        );
        Condition::UnsignedGreaterThanEqual
    }

    #[inline]
    pub unsafe fn move_repr_operand(this: *mut Self, repr: MachineRepresentation, dst: Operand, src: Operand) {
        Self::move_repr::<Register, Operand>(this, repr, SCRATCH_REGISTER, src);
        Self::move_repr::<Operand, Register>(this, repr, dst, SCRATCH_REGISTER);
    }

    #[inline]
    pub unsafe fn maybe_emit_place_holder_for_deopt(this: *mut Self) {
        if FlagValues::CET_COMPATIBLE.to_bool() {
            Assembler::nop_with_n(this as *mut Assembler, Assembler::INTRA_SEGMENT_JMP_INSTR_SIZE);
        }
    }
}

pub unsafe fn load_new_allocation_top(
    masm: *mut MaglevAssembler,
    new_top: Register,
    object: Register,
    size_in_bytes: i32,
) {
    Assembler::leaq(masm as *mut Assembler, new_top, {
        rt::local!(v = Operand::construct(object, size_in_bytes));
        *v
    });
}

pub unsafe fn load_new_allocation_top_register(
    masm: *mut MaglevAssembler,
    new_top: Register,
    object: Register,
    size_in_bytes: Register,
) {
    MaglevAssembler::move_register_register(masm, new_top, object);
    Assembler::addq::<Register, Register>(masm as *mut Assembler, new_top, size_in_bytes);
}

pub unsafe fn allocate_raw_i32(
    masm: *mut MaglevAssembler,
    isolate: *mut Isolate,
    mut register_snapshot: RegisterSnapshot,
    mut object: Register,
    mut size_in_bytes: i32,
    mut alloc_type: AllocationType,
    alignment: AllocationAlignment,
) {
    // TODO(victorgomes): Call the runtime for large object allocation.
    // TODO(victorgomes): Support double alignment.
    if FlagValues::SINGLE_GENERATION.to_bool() {
        alloc_type = AllocationType::Old;
    }
    let top = space_allocation_top_address(alloc_type);
    let limit = space_allocation_limit_address(alloc_type);
    let mut done = ZoneLabelRef::from_maglev_assembler(masm);
    let new_top = SCRATCH_REGISTER;
    // Check if there is enough space.
    MaglevAssembler::move_register_operand(
        masm,
        object,
        MacroAssembler::external_reference_as_operand(masm as *mut MacroAssembler, top),
    );
    load_new_allocation_top(masm, new_top, object, size_in_bytes);
    Assembler::cmpq::<Register, Operand>(
        masm as *mut Assembler,
        new_top,
        MacroAssembler::external_reference_as_operand(masm as *mut MacroAssembler, limit),
    );
    // Otherwise call runtime.
    MaglevAssembler::jump_to_deferred_if_ref::<
        Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
        RegisterSnapshot,
        Register,
        Builtin,
        i32,
        ZoneLabelRef,
        Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
        *mut RegisterSnapshot,
        Builtin,
        i32,
        (),
        (),
        (),
        (),
    >(
        masm,
        Condition::UnsignedGreaterThanEqual,
        Some(allocate_slow_plain_i32),
        &raw mut register_snapshot,
        &raw mut object,
        &mut allocate_builtin(alloc_type),
        &raw mut size_in_bytes,
        &raw mut done,
    );
    // Store new top and tag object.
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        MacroAssembler::external_reference_as_operand(masm as *mut MacroAssembler, top),
        new_top,
    );
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, object, Immediate::new(HEAP_OBJECT_TAG));
    Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
}

pub unsafe fn allocate_raw_register(
    masm: *mut MaglevAssembler,
    isolate: *mut Isolate,
    mut register_snapshot: RegisterSnapshot,
    mut object: Register,
    mut size_in_bytes: Register,
    mut alloc_type: AllocationType,
    alignment: AllocationAlignment,
) {
    // TODO(victorgomes): Call the runtime for large object allocation.
    // TODO(victorgomes): Support double alignment.
    if FlagValues::SINGLE_GENERATION.to_bool() {
        alloc_type = AllocationType::Old;
    }
    let top = space_allocation_top_address(alloc_type);
    let limit = space_allocation_limit_address(alloc_type);
    let mut done = ZoneLabelRef::from_maglev_assembler(masm);
    let new_top = SCRATCH_REGISTER;
    // Check if there is enough space.
    MaglevAssembler::move_register_operand(
        masm,
        object,
        MacroAssembler::external_reference_as_operand(masm as *mut MacroAssembler, top),
    );
    load_new_allocation_top_register(masm, new_top, object, size_in_bytes);
    Assembler::cmpq::<Register, Operand>(
        masm as *mut Assembler,
        new_top,
        MacroAssembler::external_reference_as_operand(masm as *mut MacroAssembler, limit),
    );
    // Otherwise call runtime.
    MaglevAssembler::jump_to_deferred_if_ref::<
        Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
        RegisterSnapshot,
        Register,
        Builtin,
        Register,
        ZoneLabelRef,
        Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
        *mut RegisterSnapshot,
        Builtin,
        Register,
        (),
        (),
        (),
        (),
    >(
        masm,
        Condition::UnsignedGreaterThanEqual,
        Some(allocate_slow_plain_register),
        &raw mut register_snapshot,
        &raw mut object,
        &mut allocate_builtin(alloc_type),
        &raw mut size_in_bytes,
        &raw mut done,
    );
    // Store new top and tag object.
    Assembler::movq::<Operand, Register>(
        masm as *mut Assembler,
        MacroAssembler::external_reference_as_operand(masm as *mut MacroAssembler, top),
        new_top,
    );
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, object, Immediate::new(HEAP_OBJECT_TAG));
    Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
}

impl MaglevAssembler {
    pub unsafe fn allocate(
        this: *mut Self,
        register_snapshot: RegisterSnapshot,
        object: Register,
        size_in_bytes: i32,
        alloc_type: AllocationType,
        alignment: AllocationAlignment,
    ) {
        allocate_raw_i32(
            this,
            (*(this as *mut MacroAssemblerBase)).isolate,
            register_snapshot,
            object,
            size_in_bytes,
            alloc_type,
            alignment,
        );
    }

    pub unsafe fn allocate_register(
        this: *mut Self,
        register_snapshot: RegisterSnapshot,
        object: Register,
        size_in_bytes: Register,
        alloc_type: AllocationType,
        alignment: AllocationAlignment,
    ) {
        allocate_raw_register(
            this,
            (*(this as *mut MacroAssemblerBase)).isolate,
            register_snapshot,
            object,
            size_in_bytes,
            alloc_type,
            alignment,
        );
    }

    pub unsafe fn load_single_character_string_register(
        this: *mut Self,
        result: Register,
        char_code: Register,
        scratch: Register,
    ) {
        if FlagValues::DEBUG_CODE.to_bool() {
            Assembler::cmpq::<Register, Immediate>(
                this as *mut Assembler,
                char_code,
                Immediate::new(String::MAX_ONE_BYTE_CHAR_CODE),
            );
        }
        Assembler::movq::<Register, Operand>(this as *mut Assembler, result, {
            rt::local!(
                v = Operand::construct_with_index(
                    ROOT_REGISTER,
                    char_code,
                    ScaleFactor::times_system_pointer_size,
                    MacroAssemblerBase::root_register_offset_for_root_index(RootIndex::FirstSingleCharacterString)
                )
            );
            *v
        });
    }

    /// Warning: Input {char_code} will be scratched.
    pub unsafe fn string_from_char_code(
        this: *mut Self,
        mut register_snapshot: RegisterSnapshot,
        char_code_fits_one_byte: *mut Label,
        mut result: Register,
        mut char_code: Register,
        mut scratch: Register,
        mask_mode: CharCodeMaskMode,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        if matches!(mask_mode, CharCodeMaskMode::MustApplyMask) {
            Assembler::andl_register::<Immediate>(this as *mut Assembler, char_code, Immediate::new(0xFFFF));
        }
        Assembler::cmpl::<Register, Immediate>(
            this as *mut Assembler,
            char_code,
            Immediate::new(String::MAX_ONE_BYTE_CHAR_CODE),
        );
        Self::jump_to_deferred_if_ref::<
            *mut StringFromCharCodeClosure,
            RegisterSnapshot,
            ZoneLabelRef,
            Register,
            Register,
            Register,
            StringFromCharCodeClosure,
            *mut RegisterSnapshot,
            *mut Register,
            Register,
            RegisterSnapshot,
            usize,
            u8,
            u8,
        >(
            this,
            Condition::above,
            &mut StringFromCharCodeClosure { _empty: 0 },
            &raw mut register_snapshot,
            &raw mut done,
            &raw mut result,
            &raw mut char_code,
            &raw mut scratch,
        );
        if !char_code_fits_one_byte.is_null() {
            Assembler::bind(this as *mut Assembler, char_code_fits_one_byte);
        }
        Self::load_single_character_string_register(this, result, char_code, scratch);
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringFromCharCodeClosure {
    pub _empty: u8,
}

impl StringFromCharCodeClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        register_snapshot: RegisterSnapshot,
        done: ZoneLabelRef,
        result: Register,
        char_code: Register,
        scratch: Register,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, register_snapshot, done, result, char_code, scratch);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: RegisterSnapshot, p2: usize, p3: u8, p4: u8, p5: u8) {
        Self::__invoke(p0, p1, rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4), rt::same_bytes(p5))
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut register_snapshot: RegisterSnapshot,
        mut done: ZoneLabelRef,
        result: Register,
        mut char_code: Register,
        scratch: Register,
    ) {
        // Be sure to save {char_code}. If it aliases with {result}, use
        // the scratch register.
        // TODO(victorgomes): This is probably not needed any more, because
        // we now ensure that results registers don't alias with inputs/temps.
        // Confirm, and drop this check.
        if char_code.base.eq(result.base) {
            // This is guaranteed to be true since we've already checked
            // char_code != scratch.
            MaglevAssembler::move_register_register(masm, scratch, char_code);
            char_code = scratch;
        }
        RegListBase::<Register>::set(&raw mut register_snapshot.live_registers, char_code);
        MaglevAssembler::allocate_two_byte_string(masm, register_snapshot, result, 1);
        Assembler::movw_operand(
            masm as *mut Assembler,
            field_operand(result, SeqTwoByteString::offset_of_data_start()),
            char_code,
        );
        Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

impl maglev_ir::ToFn<RegisterSnapshot, usize, u8, u8> for StringFromCharCodeClosure {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)> {
        StringFromCharCodeClosure::to_fn(this)
    }
}

impl MaglevAssembler {
    /// Warning: Input registers {string} and {index} will be scratched.
    /// {result} is allowed to alias with one the other 3 input registers.
    /// {result} is an int32.
    pub unsafe fn string_char_code_or_code_point_at(
        this: *mut Self,
        mut mode: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        register_snapshot: *mut RegisterSnapshot,
        mut result: Register,
        mut string: Register,
        mut index: Register,
        scratch1: Register,
        scratch2: Register,
        result_fits_one_byte: *mut Label,
    ) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        let mut seq_string = Label::new();
        let mut cons_string = Label::new();
        let mut sliced_string = Label::new();
        let deferred_runtime_call = Self::make_deferred_code_register_ref::<
            StringCharCodeOrCodePointAtClosure,
            BuiltinStringPrototypeCharCodeOrCodePointAtMode,
            RegisterSnapshot,
            ZoneLabelRef,
            Register,
            Register,
            u32,
            RegisterSnapshot,
            usize,
            u8,
            u8,
        >(
            this,
            &mut StringCharCodeOrCodePointAtClosure { _empty: 0 },
            &raw mut mode,
            register_snapshot,
            &raw mut done,
            &raw mut result,
            &raw mut string,
            &raw mut index,
        );
        // We might need to try more than one time for ConsString, SlicedString and
        // ThinString.
        let mut loop_ = Label::new();
        Assembler::bind(this as *mut Assembler, &raw mut loop_);
        if FlagValues::DEBUG_CODE.to_bool() {
            // Check if {string} is a string.
            MacroAssembler::load_map(this as *mut MacroAssembler, scratch1, string);
            MacroAssembler::cmp_instance_type_range(
                this as *mut MacroAssembler,
                scratch1,
                scratch1,
                instance_types::FIRST_STRING_TYPE,
                LAST_STRING_TYPE,
            );
            MacroAssembler::check(this as *mut MacroAssembler, Condition::below_equal, AbortReason::UnexpectedValue);
            Assembler::movl::<Register, Operand>(
                this as *mut Assembler,
                scratch1,
                field_operand(string, offset_of!(String, length) as i32),
            );
            Assembler::cmpl::<Register, Register>(this as *mut Assembler, index, scratch1);
            MacroAssembler::check(this as *mut MacroAssembler, Condition::below, AbortReason::UnexpectedValue);
        }
        let map = scratch1;
        Self::load_map_for_compare(this, map, string);
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound.
        Self::compare_int32_and_jump_if_i32(
            this,
            map,
            UniqueMapRangeOfStringType::SEQ_STRING.second as i32,
            Condition::UnsignedLessThanEqual,
            &raw mut seq_string,
            LabelDistance::Near,
        );
        Self::compare_int32_and_jump_if_i32(
            this,
            map,
            UniqueMapRangeOfStringType::EXTERNAL_STRING.second as i32,
            Condition::UnsignedLessThanEqual,
            deferred_runtime_call,
            LabelDistance::Far,
        );
        // TODO(victorgomes): Add fast path for external strings.

        Self::compare_int32_and_jump_if_i32(
            this,
            map,
            UniqueMapRangeOfStringType::CONS_STRING.second as i32,
            Condition::UnsignedLessThanEqual,
            &raw mut cons_string,
            LabelDistance::Near,
        );
        Self::compare_int32_and_jump_if_i32(
            this,
            map,
            UniqueMapRangeOfStringType::SLICED_STRING.second as i32,
            Condition::UnsignedLessThanEqual,
            &raw mut sliced_string,
            LabelDistance::Near,
        );
        // No need to check for thin strings, they're the last string map.
        // Fallthrough to thin string.
        // Is a thin string.
        Self::load_tagged_field_register(this, string, string, offset_of!(ThinString, actual) as i32);
        Assembler::jmp(this as *mut Assembler, &raw mut loop_, LabelDistance::Near);
        Assembler::bind(this as *mut Assembler, &raw mut sliced_string);
        let offset = scratch1;
        Self::load_and_untag_tagged_signed_field(this, offset, string, offset_of!(SlicedString, offset) as i32);
        Self::load_tagged_field_register(this, string, string, offset_of!(SlicedString, parent) as i32);
        Assembler::addl::<Register, Register>(this as *mut Assembler, index, offset);
        Assembler::jmp(this as *mut Assembler, &raw mut loop_, LabelDistance::Near);
        Assembler::bind(this as *mut Assembler, &raw mut cons_string);
        MacroAssembler::compare_root(
            this as *mut MacroAssembler,
            field_operand(string, offset_of!(ConsString, second) as i32),
            RootIndex::kempty_string,
        );
        Assembler::j(this as *mut Assembler, Condition::not_equal, deferred_runtime_call, LabelDistance::Far);
        Self::load_tagged_field_register(this, string, string, offset_of!(ConsString, first) as i32);
        Assembler::jmp(this as *mut Assembler, &raw mut loop_, LabelDistance::Near); // Try again with first string.
        Assembler::bind(this as *mut Assembler, &raw mut seq_string);
        let mut two_byte_string = Label::new();
        if TWO_BYTE_STRING_MAP_BIT == 0 {
            Self::test_int32_and_jump_if_all_clear(
                this,
                map,
                STRING_MAP_ENCODING_MASK as i32,
                &raw mut two_byte_string,
                LabelDistance::Near,
            );
        } else {
            Self::test_int32_and_jump_if_any_set(
                this,
                map,
                STRING_MAP_ENCODING_MASK as i32,
                &raw mut two_byte_string,
                LabelDistance::Near,
            );
        }
        // The result of one-byte string will be the same for both modes
        // (CharCodeAt/CodePointAt), since it cannot be the first half of a
        // surrogate pair.
        Self::seq_one_byte_string_char_code_at(this, result, string, index);
        Assembler::jmp(this as *mut Assembler, result_fits_one_byte, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, &raw mut two_byte_string);
        if matches!(mode, BuiltinStringPrototypeCharCodeOrCodePointAtMode::CharCodeAt) {
            Assembler::movzxwl(
                this as *mut Assembler,
                result,
                field_operand_register(string, index, ScaleFactor::times_2, SeqTwoByteString::offset_of_data_start()),
            );
        } else {
            let mut string_backup = string;
            if result.base.eq(string.base) {
                string_backup = scratch2;
                Assembler::movq::<Register, Register>(this as *mut Assembler, string_backup, string);
            }
            Assembler::movzxwl(
                this as *mut Assembler,
                result,
                field_operand_register(string, index, ScaleFactor::times_2, SeqTwoByteString::offset_of_data_start()),
            );
            let first_code_point = scratch1;
            Assembler::movl::<Register, Register>(this as *mut Assembler, first_code_point, result);
            Assembler::andl_register::<Immediate>(this as *mut Assembler, first_code_point, Immediate::new(0xfc00));
            Assembler::cmpl::<Register, Immediate>(this as *mut Assembler, first_code_point, Immediate::new(0xd800));
            Assembler::j(
                this as *mut Assembler,
                Condition::not_equal,
                ZoneLabelRef::deref(&raw mut done),
                LabelDistance::Far,
            );
            let length = scratch1;
            Self::string_length(this, length, string_backup);
            Assembler::incl::<Register>(this as *mut Assembler, index);
            Assembler::cmpl::<Register, Register>(this as *mut Assembler, index, length);
            Assembler::j(
                this as *mut Assembler,
                Condition::greater_equal,
                ZoneLabelRef::deref(&raw mut done),
                LabelDistance::Far,
            );
            let second_code_point = scratch1;
            Assembler::movzxwl(
                this as *mut Assembler,
                second_code_point,
                field_operand_register(
                    string_backup,
                    index,
                    ScaleFactor::times_2,
                    SeqTwoByteString::offset_of_data_start(),
                ),
            );
            Assembler::movl::<Register, Register>(this as *mut Assembler, scratch2, second_code_point);
            Assembler::andl_register::<Immediate>(this as *mut Assembler, scratch2, Immediate::new(0xfc00));
            Assembler::cmpl::<Register, Immediate>(this as *mut Assembler, scratch2, Immediate::new(0xdc00));
            Assembler::j(
                this as *mut Assembler,
                Condition::not_equal,
                ZoneLabelRef::deref(&raw mut done),
                LabelDistance::Far,
            );
            let surrogate_offset: i32 = 0x10000 - (0xd800 << 10) - 0xdc00;
            Assembler::addl::<Register, Immediate>(
                this as *mut Assembler,
                second_code_point,
                Immediate::new(surrogate_offset),
            );
            Assembler::shll_register(this as *mut Assembler, result, Immediate::new(10));
            Assembler::addl::<Register, Register>(this as *mut Assembler, result, second_code_point);
        }
        // Fallthrough.
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
        if FlagValues::DEBUG_CODE.to_bool() {
            // We make sure that the user of this macro is not relying in string and
            // index to not be clobbered.
            if result.base.ne(string.base) {
                Assembler::movl::<Register, Immediate>(this as *mut Assembler, string, Immediate::new(-559038737));
            }
            if result.base.ne(index.base) {
                Assembler::movl::<Register, Immediate>(this as *mut Assembler, index, Immediate::new(-559038737));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharCodeOrCodePointAtClosure {
    pub _empty: u8,
}

impl StringCharCodeOrCodePointAtClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        mode: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        register_snapshot: RegisterSnapshot,
        done: ZoneLabelRef,
        result: Register,
        string: Register,
        index: Register,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, mode, register_snapshot, done, result, string, index);
    }

    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: u32,
        p2: RegisterSnapshot,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
    ) {
        Self::__invoke(
            p0,
            BuiltinStringPrototypeCharCodeOrCodePointAtMode::mode(p1),
            p2,
            rt::same_bytes(p3),
            rt::same_bytes(p4),
            rt::same_bytes(p5),
            rt::same_bytes(p6),
        )
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mode: BuiltinStringPrototypeCharCodeOrCodePointAtMode,
        register_snapshot: RegisterSnapshot,
        mut done: ZoneLabelRef,
        result: Register,
        string: Register,
        index: Register,
    ) {
        {
            rt::scoped!(
                SaveRegisterStateForCall,
                save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot)
            );
            MaglevAssembler::push::<Register>(masm, string);
            MacroAssembler::smi_tag(masm as *mut MacroAssembler, index);
            MaglevAssembler::push::<Register>(masm, index);
            MaglevAssembler::move_register_heap_object(
                masm,
                CONTEXT_REGISTER,
                Handle::<HeapObject>::from_handle::<NativeContext>(NativeContextRef::object(
                    &MaglevAssembler::native_context(masm),
                )),
            );
            // This call does not throw nor can deopt.
            if matches!(mode, BuiltinStringPrototypeCharCodeOrCodePointAtMode::CodePointAt) {
                MaglevAssembler::call_runtime(masm, FunctionId::StringCodePointAt);
            } else {
                MaglevAssembler::call_runtime(masm, FunctionId::StringCharCodeAt);
            }
            SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
            MacroAssembler::smi_untag(masm as *mut MacroAssembler, RETURN_REGISTER0);
            MaglevAssembler::move_register_register(masm, result, RETURN_REGISTER0);
        }
        Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

impl ToFn_3<u32, RegisterSnapshot, usize, u8, u8> for StringCharCodeOrCodePointAtClosure {
    #[inline(always)]
    unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, u32, RegisterSnapshot, usize, u8, u8, u8)> {
        StringCharCodeOrCodePointAtClosure::to_fn(this)
    }
}

impl MaglevAssembler {
    pub unsafe fn seq_one_byte_string_char_code_at(
        this: *mut Self,
        result: Register,
        string: Register,
        index: Register,
    ) {
        if FlagValues::DEBUG_CODE.to_bool() {
            rt::object!(scope = TemporaryRegisterScope::construct(this));
            let scratch = TemporaryRegisterScope::acquire_scratch(scope);
            // Check if {string} is a string.
            MacroAssembler::load_map(this as *mut MacroAssembler, scratch, string);
            Self::compare_instance_type_range(
                this,
                scratch,
                scratch,
                instance_types::FIRST_STRING_TYPE,
                LAST_STRING_TYPE,
            );
            MacroAssembler::check(
                this as *mut MacroAssembler,
                Condition::UnsignedLessThanEqual,
                AbortReason::UnexpectedValue,
            );
            // Check if {string} is a sequential one-byte string.
            Self::and_int32(this, scratch, STRING_REPRESENTATION_AND_ENCODING_MASK as i32);
            Self::compare_int32_and_assert_i32(
                this,
                scratch,
                SEQ_ONE_BYTE_STRING_TAG as i32,
                Condition::Equal,
                AbortReason::UnexpectedValue,
            );
            Self::load_int32(this, scratch, field_mem_operand(string, offset_of!(String, length) as i32));
            Self::compare_int32_and_assert(
                this,
                index,
                scratch,
                Condition::UnsignedLessThan,
                AbortReason::UnexpectedValue,
            );
        }
        Assembler::movzxbl::<Operand>(
            this as *mut Assembler,
            result,
            field_operand_register(string, index, ScaleFactor::times_1, SeqOneByteString::offset_of_data_start()),
        );
    }

    pub unsafe fn count_leading_zeros_int32(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::lzcntl(this as *mut MacroAssembler, dst, src);
    }

    pub unsafe fn truncate_double_to_int32(this: *mut Self, mut dst: Register, mut src: XMMRegister) {
        let mut done = ZoneLabelRef::from_maglev_assembler(this);
        MacroAssembler::cvttsd2siq(this as *mut MacroAssembler, dst, src);
        // Check whether the Cvt overflowed.
        Assembler::cmpq::<Register, Immediate>(this as *mut Assembler, dst, Immediate::new(1));
        Self::jump_to_deferred_if::<
            *mut TruncateDoubleToInt32Closure,
            XMMRegister,
            Register,
            ZoneLabelRef,
            TruncateDoubleToInt32Closure,
            ZoneLabelRef,
            u8,
            u8,
            usize,
        >(
            this,
            Condition::overflow,
            &mut TruncateDoubleToInt32Closure { _empty: 0 },
            &raw mut src,
            &raw mut dst,
            &raw mut done,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
        // Zero extend the converted value to complete the truncation.
        Assembler::movl::<Register, Register>(this as *mut Assembler, dst, dst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncateDoubleToInt32Closure {
    pub _empty: u8,
}

impl TruncateDoubleToInt32Closure {
    #[inline]
    pub unsafe fn __invoke(masm: *mut MaglevAssembler, src: XMMRegister, dst: Register, done: ZoneLabelRef) {
        Self::call(std::ptr::null::<Self>(), masm, src, dst, done);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: u8, p3: usize) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        src: XMMRegister,
        dst: Register,
        mut done: ZoneLabelRef,
    ) {
        // Push the double register onto the stack as an input argument.
        // With V8_X64_16BYTE_STACK_ALIGNMENT, reserve 16 bytes instead of 8 so
        // that rsp stays 16-byte aligned at the call (the extra 8 bytes sit
        // above the double; DoubleToI still finds its argument at [rsp]).
        let scratch_size = DOUBLE_SIZE;
        MacroAssembler::allocate_stack_space_i32(masm as *mut MacroAssembler, scratch_size);
        SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
            masm as *mut SharedMacroAssemblerBase,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            src,
        );
        MaglevAssembler::call_builtin(masm, builtin::DoubleToI);
        // DoubleToI sets the result on the stack, pop the result off the stack.
        // Avoid using `pop` to not mix implicit and explicit rsp updates.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, dst, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(scratch_size));
        Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
    }
}

impl ToFn_2<u8, u8, usize> for TruncateDoubleToInt32Closure {
    #[inline(always)]
    unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)> {
        TruncateDoubleToInt32Closure::to_fn(this)
    }
}

impl MaglevAssembler {
    pub unsafe fn try_truncate_double_to_int32(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        // Truncating conversion of the input float64 value to an int32.
        SharedMacroAssemblerBase::cvttpd2dq(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, src);
        // Convert that int32 value back to float64.
        SharedMacroAssemblerBase::cvtdq2pd(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        // Check that the result of the float64->int32->float64 is equal to the input
        // (i.e. that the conversion didn't truncate).
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            src,
        );
        Self::jump_if(this, Condition::parity_even, fail, LabelDistance::Far);
        Self::jump_if(this, Condition::not_equal, fail, LabelDistance::Far);
        // Move to general purpose register.
        MacroAssembler::cvttsd2si(this as *mut MacroAssembler, dst, src);
        // Check if {input} is -0.
        let mut check_done = Label::new();
        MacroAssembler::cmp(this as *mut MacroAssembler, dst, 0);
        Assembler::j(this as *mut Assembler, Condition::not_zero, &raw mut check_done, LabelDistance::Far);
        // In case of 0, we need to check the high bits for the IEEE -0 pattern.
        let high_word32_of_input = SCRATCH_REGISTER;
        SharedMacroAssembler::pextrd(this as *mut SharedMacroAssembler, high_word32_of_input, src, 1);
        MacroAssembler::cmp(this as *mut MacroAssembler, high_word32_of_input, 0);
        Self::jump_if(this, Condition::negative, fail, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, &raw mut check_done);
    }

    pub unsafe fn try_truncate_double_to_uint32(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        let converted_back = SCRATCH_DOUBLE_REG;
        // Convert the input float64 value to int64.
        MacroAssembler::cvttsd2siq(this as *mut MacroAssembler, dst, src);
        // Truncate and zero extend to uint32.
        Assembler::movl::<Register, Register>(this as *mut Assembler, dst, dst);
        // Convert that value back to float64.
        MacroAssembler::cvtqsi2sd(this as *mut MacroAssembler, converted_back, dst);
        // Check that the result of the float64->uint32->float64 is equal to the input
        // (i.e. that the conversion didn't truncate.
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(this as *mut SharedMacroAssemblerBase, src, converted_back);
        Self::jump_if(this, Condition::parity_even, fail, LabelDistance::Far);
        Self::jump_if(this, Condition::not_equal, fail, LabelDistance::Far);
        // Check if {input} is -0.
        let mut check_done = Label::new();
        MacroAssembler::cmp(this as *mut MacroAssembler, dst, 0);
        Assembler::j(this as *mut Assembler, Condition::not_zero, &raw mut check_done, LabelDistance::Far);
        // In case of 0, we need to check the high bits for the IEEE -0 pattern.
        let high_word32_of_input = SCRATCH_REGISTER;
        SharedMacroAssembler::pextrd(this as *mut SharedMacroAssembler, high_word32_of_input, src, 1);
        MacroAssembler::cmp(this as *mut MacroAssembler, high_word32_of_input, 0);
        Self::jump_if(this, Condition::negative, fail, LabelDistance::Far);
        Assembler::bind(this as *mut Assembler, &raw mut check_done);
    }

    pub unsafe fn try_change_float64_to_index(
        this: *mut Self,
        result: Register,
        value: XMMRegister,
        success: *mut Label,
        fail: *mut Label,
    ) {
        // Truncating conversion of the input float64 value to an int32.
        SharedMacroAssemblerBase::cvttpd2dq(this as *mut SharedMacroAssemblerBase, SCRATCH_DOUBLE_REG, value);
        // Convert that int32 value back to float64.
        SharedMacroAssemblerBase::cvtdq2pd(
            this as *mut SharedMacroAssemblerBase,
            SCRATCH_DOUBLE_REG,
            SCRATCH_DOUBLE_REG,
        );
        // Check that the result of the float64->int32->float64 is equal to
        // the input (i.e. that the conversion didn't truncate).
        SharedMacroAssemblerBase::ucomisd::<XMMRegister>(
            this as *mut SharedMacroAssemblerBase,
            value,
            SCRATCH_DOUBLE_REG,
        );
        Self::jump_if(this, Condition::parity_even, fail, LabelDistance::Far);
        Self::jump_if(this, Condition::NotEqual, fail, LabelDistance::Far);
        // Move to general purpose register.
        MacroAssembler::cvttsd2si(this as *mut MacroAssembler, result, value);
        Self::jump(this, success, LabelDistance::Far);
    }

    pub unsafe fn osr_prologue(this: *mut Self, graph: *mut Graph) {
        check!(!Graph::has_recursive_calls(graph), c"!graph->has_recursive_calls()");
        let source_frame_size = Graph::min_maglev_stackslots_for_unoptimized_frame_size(graph);
        Assembler::movq::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, RBP);
        Assembler::subq_ps::<Register, Register>(this as *mut Assembler, SCRATCH_REGISTER, RSP);
        Assembler::cmpq::<Register, Immediate>(
            this as *mut Assembler,
            SCRATCH_REGISTER,
            Immediate::new(
                (source_frame_size as i32)
                    .wrapping_mul(SYSTEM_POINTER_SIZE)
                    .wrapping_add(StandardFrameConstants::FIXED_FRAME_SIZE_FROM_FP),
            ),
        );
        MacroAssembler::sbx_check(this as *mut MacroAssembler, Condition::equal, AbortReason::OsrUnexpectedStackSize);
        let target_frame_size = Graph::tagged_stack_slots(graph).wrapping_add(Graph::untagged_stack_slots(graph));
        check_le_3!(source_frame_size, target_frame_size, c"source_frame_size <= target_frame_size");
        if source_frame_size < target_frame_size {
            Self::move_register_i32(this, SCRATCH_REGISTER, 0);
            let additional_tagged: u32 = if source_frame_size < Graph::tagged_stack_slots(graph) {
                Graph::tagged_stack_slots(graph).wrapping_sub(source_frame_size)
            } else {
                0
            };
            for _ in 0..additional_tagged as usize {
                Assembler::pushq(this as *mut Assembler, SCRATCH_REGISTER);
            }
            let size_so_far = source_frame_size.wrapping_add(additional_tagged);
            check_le_3!(size_so_far, target_frame_size, c"size_so_far <= target_frame_size");
            if size_so_far < target_frame_size {
                Assembler::subq_ps::<Register, Immediate>(
                    this as *mut Assembler,
                    RSP,
                    Immediate::new(
                        target_frame_size.wrapping_sub(size_so_far).wrapping_mul(SYSTEM_POINTER_SIZE as u32) as i32,
                    ),
                );
            }
        }
    }

    pub unsafe fn prologue(this: *mut Self, graph: *mut Graph) {
        MacroAssembler::code_entry(this as *mut MacroAssembler);
        if FlagValues::DEBUG_CODE.to_bool() {
            MacroAssembler::assert_not_deoptimized(this as *mut MacroAssembler, RBX);
        }
        if Graph::has_recursive_calls(graph) {
            Self::bind_jump_target(this, MaglevCodeGenState::entry_label(Self::code_gen_state(this)));
        }
        MacroAssembler::enter_frame(this as *mut MacroAssembler, StackFrame::MAGLEV);
        // Save arguments in frame.
        // TODO(leszeks): Consider eliding this frame if we don't make any calls
        // that could clobber these registers.
        Self::push::<Register>(this, CONTEXT_REGISTER);
        Self::push::<Register>(this, JS_FUNCTION_REGISTER); // Callee's JS function.
        Self::push::<Register>(this, JAVA_SCRIPT_CALL_ARG_COUNT_REGISTER); // Actual argument count.
        // Initialize stack slots.
        if Graph::tagged_stack_slots(graph) > 0 {
            // TODO(leszeks): Consider filling with xmm + movdqa instead.
            Self::move_register_i32(this, RAX, 0);
            // Magic value. Experimentally, an unroll size of 8 doesn't seem any
            // worse than fully unrolled pushes.
            let loop_unroll_size: i32 = 8;
            let tagged_slots = Graph::tagged_stack_slots(graph) as i32;
            if tagged_slots < 2 * loop_unroll_size {
                // If the frame is small enough, just unroll the frame fill
                // completely.
                for _ in 0..tagged_slots {
                    Assembler::pushq(this as *mut Assembler, RAX);
                }
            } else {
                // Extract the first few slots to round to the unroll size.
                let first_slots = tagged_slots % loop_unroll_size;
                for _ in 0..first_slots {
                    Assembler::pushq(this as *mut Assembler, RAX);
                }
                Self::move_register_i32(this, RBX, tagged_slots / loop_unroll_size);
                // We enter the loop unconditionally, so make sure we need to loop at
                // least once.
                let mut loop_ = Label::new();
                Assembler::bind(this as *mut Assembler, &raw mut loop_);
                for _ in 0..loop_unroll_size {
                    Assembler::pushq(this as *mut Assembler, RAX);
                }
                Assembler::decl::<Register>(this as *mut Assembler, RBX);
                Assembler::j(this as *mut Assembler, Condition::greater, &raw mut loop_, LabelDistance::Far);
            }
        }
        if Graph::untagged_stack_slots(graph) > 0 {
            // Extend rsp by the size of the remaining untagged part of the frame,
            // no need to initialise these.
            Assembler::subq_ps::<Register, Immediate>(
                this as *mut Assembler,
                RSP,
                Immediate::new((Graph::untagged_stack_slots(graph) as i32).wrapping_mul(SYSTEM_POINTER_SIZE)),
            );
        }
    }

    pub unsafe fn maybe_emit_deopt_builtins_call(
        this: *mut Self,
        eager_deopt_count: usize,
        eager_deopt_entry: *mut Label,
        lazy_deopt_count: usize,
        lazy_deopt_entry: *mut Label,
    ) {
    }

    pub unsafe fn move_external_reference(this: *mut Self, dst: ExternalReference, imm: i32) {
        rt::object!(temps = TemporaryRegisterScope::construct(this));
        let scratch = TemporaryRegisterScope::acquire_scratch(temps);
        Assembler::movq::<Operand, Immediate>(
            this as *mut Assembler,
            MacroAssembler::external_reference_as_operand_external_reference(this as *mut MacroAssembler, dst, scratch),
            Immediate::new(imm),
        );
    }
}
