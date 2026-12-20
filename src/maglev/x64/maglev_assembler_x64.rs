// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/x64/maglev-assembler-x64-inl.h, src/maglev/x64/maglev-assembler-x64.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    SmiValuesAre31Bits, SmiValuesAre32Bits, kBoundedSizeShift, kHeapObjectTag, kWeakHeapObjectTag,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::reverse_iterator::{op_ne_reverse_iterator___iterator_0_ref, reverse_iterator};
use crate::lib::__ranges::transform_view::{
    op_eq, ranges_transform_view_iota_view_i32_i32_Lambda_36afc, ranges_transform_view_iota_view_i32_i32_Lambda_c552a,
    ranges_transform_view_iota_view_i32_i32_Lambda_fa815, transform_view, transform_view___iterator,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::{__Cr_source_location___impl_value_47706, source_location};
use crate::lib::string_view::basic_string_view;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u8};
use crate::src::base::iterator::{
    base_Reversed_T_104_278d1, base_iterator_range_reverse_iterator___iterator_0_88a41,
    base_iterator_range_reverse_iterator___iterator_0_a78be, base_iterator_range_reverse_iterator___iterator_0_c7bb1,
    iterator_range, make_iterator_range,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::macro_assembler::comparison_mode;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, SharedMacroAssembler_MacroAssembler,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, NegateCondition, Operand, ScaleFactor, above, above_equal, below, below_equal,
    equal, greater, greater_equal, kEqual, kNoOverflow, kNotEqual, kNotZero, kOverflow, kRoundToNearest,
    kUnsignedGreaterThan, kUnsignedGreaterThanEqual, kUnsignedLessThan, kUnsignedLessThanEqual, kZero, negative,
    not_equal, not_zero, overflow, parity_even, times_1, times_2, times_4, times_8, times_system_pointer_size,
    times_tagged_size,
};
use crate::src::codegen::x64::macro_assembler_x64::{
    FieldMemOperand, FieldOperand, FieldOperand_Register, MacroAssembler, stack_limit_kind,
};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kContextRegister, kJSFunctionRegister, kJavaScriptCallArgCountRegister, kReturnRegister0,
    kRootRegister, kScratchDoubleReg, kScratchRegister, rax, rbp, rbx, rsp,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, TypedArrayAccessMode, allocation_type, kDoubleSize, kHoleNanUpper32,
    kStackLimitSlackForDeoptimizationInBytes, kSystemPointerSize, kTaggedSize, kUndefinedNanUpper32,
};
use crate::src::common::operation::{Operation, operation};
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand};
use crate::src::compiler::heap_refs::{HeapObjectRef, NativeContextRef};
use crate::src::copies::base::iterator::Reversed_b0fc;
use crate::src::copies::base::logging::CmpLEImpl_u32_u32;
use crate::src::copies::lib::__iterator::reverse_iterator::op_ne_3a39;
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::frames::{StackFrame, StackFrame_Type};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::{
    AllocateBuiltin, AllocateSlow_Register_plain, AllocateSlow_i32_plain, MaglevAssembler,
    MaglevAssembler_CharCodeMaskMode, MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
    MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData, MapCompare, RepeatIterator_Register,
    SaveRegisterStateForCall, SpaceAllocationLimitAddress, SpaceAllocationTopAddress, StackSlot, ZoneLabelRef,
    maglev_assembler_char_code_mask_mode,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_gen_state::{MaglevCodeGenState, ToRegister_InstructionOperand_ref};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_ir::{
    BuiltinStringPrototypeCharCodeOrCodePointAt, BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    CallBuiltin_stack_args_Lambda, CallWithSpread_args_no_spread_Lambda, CheckTypedArrayValid, ConstInput,
    ConstructWithSpread_args_no_spread_Lambda, HeapConstant, Input, NodeBase, RegisterSnapshot, RootConstant,
    SmiConstant, ValueNode, VarargsNodeTMixin_args_from_to_Lambda, maglev_kFixedInputCount_8db4f, opcode,
};
use crate::src::objects::contexts::{ContextCell, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::{
    InstanceType, LAST_STRING_TYPE, kSeqOneByteStringTag, kStringMapEncodingMask, kStringRepresentationAndEncodingMask,
    kTwoByteStringMapBit, kUniqueMapRangeOfStringType,
};
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, SeqOneByteString, SeqTwoByteString, SlicedString, String_, ThinString};
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{RootIndex, RootsTable, root_index};
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use rt::offset_of;

#[inline]
pub unsafe fn ConditionForFloat64(operation: Operation) -> Condition {
    match operation {
        operation::kEqual | operation::kStrictEqual => equal,
        operation::kLessThan => below,
        operation::kLessThanOrEqual => below_equal,
        operation::kGreaterThan => above,
        operation::kGreaterThanOrEqual => above_equal,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[inline]
pub unsafe fn ConditionForNaN() -> Condition { parity_even }

#[inline]
pub unsafe fn ScaleFactorFromInt(n: i32) -> ScaleFactor {
    match n {
        1 => times_1,
        2 => times_2,
        4 => times_4,
        8 => times_8,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TemporaryRegisterScope {
    pub masm_: *mut MaglevAssembler,
    pub prev_scope_: *mut MaglevAssembler_TemporaryRegisterScope,
    pub available_: RegListBase<Register>,
    pub available_double_: RegListBase<XMMRegister>,
    pub has_scratch_register_: bool,
    pub has_double_scratch_register_: bool,
}

impl rt::Destroy for MaglevAssembler_TemporaryRegisterScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevAssembler_TemporaryRegisterScope) {
        MaglevAssembler_TemporaryRegisterScope::dtor(this)
    }
}

impl MaglevAssembler_TemporaryRegisterScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::dtor(
            this as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TemporaryRegisterScope_SavedData {
    pub base: MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope_SavedData,
    pub has_scratch_register_: bool,
    pub has_double_scratch_register_: bool,
}

impl MaglevAssembler_TemporaryRegisterScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, masm: *mut MaglevAssembler) {
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ctor(
            this as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
            masm,
        );
        (*this).has_scratch_register_ =
            if !(*this).prev_scope_.is_null() { (*(*this).prev_scope_).has_scratch_register_ } else { true };
        (*this).has_double_scratch_register_ =
            if !(*this).prev_scope_.is_null() { (*(*this).prev_scope_).has_double_scratch_register_ } else { true };
    }

    #[inline]
    pub unsafe fn ctor_SavedData_ref(
        this: *mut Self,
        masm: *mut MaglevAssembler,
        saved_data: *const MaglevAssembler_TemporaryRegisterScope_SavedData,
    ) {
        MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::ctor_SavedData_ref(
            this as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
            masm,
            (*saved_data).base,
        );
        (*this).has_scratch_register_ = (*saved_data).has_scratch_register_;
        (*this).has_double_scratch_register_ = (*saved_data).has_double_scratch_register_;
    }

    #[inline]
    pub unsafe fn AcquireScratch(this: *mut Self) -> Register {
        rt::check!((*this).has_scratch_register_, V8_Fatal, c"has_scratch_register_");
        (*this).has_scratch_register_ = false;
        kScratchRegister
    }

    #[inline]
    pub unsafe fn AcquireScratchDouble(this: *mut Self) -> XMMRegister {
        rt::check!((*this).has_double_scratch_register_, V8_Fatal, c"has_double_scratch_register_");
        (*this).has_double_scratch_register_ = false;
        kScratchDoubleReg
    }

    #[inline]
    pub unsafe fn IncludeScratch(this: *mut Self, reg: Register) { (*this).has_scratch_register_ = true; }

    #[inline]
    pub unsafe fn CopyForDefer(this: *mut Self) -> MaglevAssembler_TemporaryRegisterScope_SavedData {
        MaglevAssembler_TemporaryRegisterScope_SavedData {
            base: MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::CopyForDeferBase(
                this as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
            ),
            has_scratch_register_: (*this).has_scratch_register_,
            has_double_scratch_register_: (*this).has_double_scratch_register_,
        }
    }

    #[inline]
    pub unsafe fn ResetToDefaultImpl(this: *mut Self) {
        (*this).has_scratch_register_ = true;
        (*this).has_double_scratch_register_ = true;
    }
}

impl MapCompare {
    #[inline]
    pub unsafe fn new(masm: *mut MaglevAssembler, object: Register, map_count: usize) -> Self {
        let mut this = Self {
            masm_: masm,
            object_: object,
            map_count_: map_count,
            map_: RegisterBase::<Register>::internal_no_reg_c6fc0(),
        };
        if this.map_count_ != 1 {
            this.map_ = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
                MaglevAssembler::scratch_register_scope(this.masm_)
                    as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
            );
            MacroAssembler::LoadMap(this.masm_ as *mut MacroAssembler, this.map_, this.object_);
        }
        this
    }

    #[inline]
    pub unsafe fn Generate(
        this: *mut Self,
        map: Handle<Map>,
        cond: Condition,
        if_true: *mut Label,
        distance: Label_Distance,
    ) {
        if (*this).map_count_ == 1 {
            MacroAssembler::Cmp_Operand_Handle_Object(
                (*this).masm_ as *mut MacroAssembler,
                FieldOperand((*this).object_, offset_of!(HeapObject, map_) as i32),
                Handle::<Object>::new_T_172::<Map>(map),
            );
            MaglevAssembler::JumpIf((*this).masm_, cond, if_true, distance);
        } else {
            MaglevAssembler::CompareTaggedAndJumpIf_Handle_HeapObject(
                (*this).masm_,
                (*this).map_,
                Handle::<HeapObject>::new_T_172::<Map>(map),
                cond,
                if_true,
                distance,
            );
        }
    }

    #[inline]
    pub unsafe fn GetMap(this: *mut Self) -> Register {
        if (*this).map_count_ == 1 {
            // Load the map; the object is in register_for_map_compare_. This
            // avoids loading the map in the fast path of CheckMapsWithMigration.
            MacroAssembler::LoadMap((*this).masm_ as *mut MacroAssembler, kScratchRegister, (*this).object_);
            kScratchRegister
        } else {
            (*this).map_
        }
    }

    /// For counting the temporaries needed by the above operations:
    #[inline]
    pub unsafe fn TemporaryCount(map_count: usize) -> i32 { if map_count == 1 { 0 } else { 1 } }
}

#[inline]
pub unsafe fn PushInput(masm: *mut MaglevAssembler, input: ConstInput) {
    if (*input.operand()).IsConstant() {
        ValueNode::LoadToRegister(input.node(), masm, kScratchRegister);
        MaglevAssembler::Push_Register(masm, kScratchRegister);
    } else {
        // TODO(leszeks): Consider special casing the value. (Toon: could possibly
        // be done through Input directly?)
        let operand = AllocatedOperand::cast_InstructionOperand_ref(input.operand());
        if InstructionOperand::IsRegister(&raw const operand.base.base) {
            MaglevAssembler::Push_Register(masm, operand.base.GetRegister());
        } else {
            MaglevAssembler::Push_Operand(masm, MaglevAssembler::GetStackSlot(masm, operand));
        }
    }
}

#[inline]
pub unsafe fn PushIterator_51ad(masm: *mut MaglevAssembler, mut range: transform_view<CallBuiltin_stack_args_Lambda>) {
    let mut begin_1 = transform_view::<CallBuiltin_stack_args_Lambda>::begin(&raw mut range);
    let end_1 = transform_view::<CallBuiltin_stack_args_Lambda>::end(&raw mut range);
    while !op_eq::<CallBuiltin_stack_args_Lambda>(begin_1, end_1) {
        let value = begin_1.ranges_op_deref_const_024fd();
        MaglevAssembler::Push_Input(masm, value);
        transform_view___iterator::<CallBuiltin_stack_args_Lambda>::op_inc(&raw mut begin_1);
    }
}

#[inline]
pub unsafe fn PushIterator_ff35(
    masm: *mut MaglevAssembler,
    mut range: transform_view<CallWithSpread_args_no_spread_Lambda>,
) {
    let mut begin_1 = transform_view::<CallWithSpread_args_no_spread_Lambda>::begin(&raw mut range);
    let end_1 = transform_view::<CallWithSpread_args_no_spread_Lambda>::end(&raw mut range);
    while !op_eq::<CallWithSpread_args_no_spread_Lambda>(begin_1, end_1) {
        let value = begin_1.ranges_op_deref_const_1564e();
        MaglevAssembler::Push_Input(masm, value);
        transform_view___iterator::<CallWithSpread_args_no_spread_Lambda>::op_inc(&raw mut begin_1);
    }
}

#[inline]
pub unsafe fn PushIterator_352c(
    masm: *mut MaglevAssembler,
    mut range: transform_view<ConstructWithSpread_args_no_spread_Lambda>,
) {
    let mut begin_1 = transform_view::<ConstructWithSpread_args_no_spread_Lambda>::begin(&raw mut range);
    let end_1 = transform_view::<ConstructWithSpread_args_no_spread_Lambda>::end(&raw mut range);
    while !op_eq::<ConstructWithSpread_args_no_spread_Lambda>(begin_1, end_1) {
        let value = begin_1.ranges_op_deref_const_97f99();
        MaglevAssembler::Push_Input(masm, value);
        transform_view___iterator::<ConstructWithSpread_args_no_spread_Lambda>::op_inc(&raw mut begin_1);
    }
}

#[inline]
pub unsafe fn PushIterator<const N: usize, T: Copy, const M: usize>(
    masm: *mut MaglevAssembler,
    mut range: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
) {
    let mut begin_1 = transform_view::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::begin(&raw mut range);
    let end_1 = transform_view::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::end(&raw mut range);
    while !op_eq::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>(begin_1, end_1) {
        let value = begin_1.ranges_op_deref_const_09d0d::<M>();
        MaglevAssembler::Push_Input(masm, value);
        transform_view___iterator::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::op_inc(&raw mut begin_1);
    }
}

#[inline]
pub unsafe fn detail_PushIteratorReverse___iterator_0_MaglevAssembler_ptr_iterator_range___iterator_0_01273(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view___iterator<CallBuiltin_stack_args_Lambda>>,
) {
    let range_1 = base_Reversed_T_104_278d1::<transform_view___iterator<CallBuiltin_stack_args_Lambda>>(&raw mut range);
    let mut begin_1 =
        base_iterator_range_reverse_iterator___iterator_0_88a41::base_begin_const_1eae7(&raw const range_1);
    let end_1 = base_iterator_range_reverse_iterator___iterator_0_88a41::base_end_const_5cd47(&raw const range_1);
    while op_ne_reverse_iterator___iterator_0_ref::<CallBuiltin_stack_args_Lambda>(begin_1, end_1) {
        let item = begin_1.__Cr_op_deref_const_44529();
        MaglevAssembler::Push_Input(masm, item);
        reverse_iterator::<transform_view___iterator<CallBuiltin_stack_args_Lambda>>::__Cr_op_inc_607db(
            &raw mut begin_1,
        );
    }
}

#[inline]
pub unsafe fn detail_PushIteratorReverse___iterator_0_MaglevAssembler_ptr_iterator_range___iterator_0_5a6fc(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view___iterator<CallWithSpread_args_no_spread_Lambda>>,
) {
    let range_1 =
        base_Reversed_T_104_278d1::<transform_view___iterator<CallWithSpread_args_no_spread_Lambda>>(&raw mut range);
    let mut begin_1 =
        base_iterator_range_reverse_iterator___iterator_0_a78be::base_begin_const_1eae7(&raw const range_1);
    let end_1 = base_iterator_range_reverse_iterator___iterator_0_a78be::base_end_const_5cd47(&raw const range_1);
    while op_ne_reverse_iterator___iterator_0_ref::<CallWithSpread_args_no_spread_Lambda>(begin_1, end_1) {
        let item = begin_1.__Cr_op_deref_const_0b921();
        MaglevAssembler::Push_Input(masm, item);
        reverse_iterator::<transform_view___iterator<CallWithSpread_args_no_spread_Lambda>>::__Cr_op_inc_607db(
            &raw mut begin_1,
        );
    }
}

#[inline]
pub unsafe fn detail_PushIteratorReverse___iterator_0_MaglevAssembler_ptr_iterator_range___iterator_0_65213(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda>>,
) {
    let range_1 = base_Reversed_T_104_278d1::<transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda>>(
        &raw mut range,
    );
    let mut begin_1 =
        base_iterator_range_reverse_iterator___iterator_0_c7bb1::base_begin_const_1eae7(&raw const range_1);
    let end_1 = base_iterator_range_reverse_iterator___iterator_0_c7bb1::base_end_const_5cd47(&raw const range_1);
    while op_ne_reverse_iterator___iterator_0_ref::<ConstructWithSpread_args_no_spread_Lambda>(begin_1, end_1) {
        let item = begin_1.__Cr_op_deref_const_cf6be();
        MaglevAssembler::Push_Input(masm, item);
        reverse_iterator::<transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda>>::__Cr_op_inc_607db(
            &raw mut begin_1,
        );
    }
}

#[inline]
pub unsafe fn PushIteratorReverse_iterator_range_RepeatIterator_Register<T: Copy>(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>,
    args: iterator_range<RepeatIterator_Register>,
) {
    detail_PushAllHelper_623dd::<iterator_range<RepeatIterator_Register>>::PushReverse_iterator_range_RepeatIterator_Register(masm, args);
    let range_1 = base_Reversed_T_104_278d1::<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>(
        &raw mut range,
    );
    let mut begin_1 = iterator_range::<
        reverse_iterator<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>,
    >::base_begin_const_1eae7(&raw const range_1);
    let end_1 = iterator_range::<
        reverse_iterator<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>,
    >::base_end_const_5cd47(&raw const range_1);
    while op_ne_reverse_iterator___iterator_0_ref::<VarargsNodeTMixin_args_from_to_Lambda<4, T>>(begin_1, end_1) {
        let item = begin_1.__Cr_op_deref_const_c8f8f::<{ maglev_kFixedInputCount_8db4f }>();
        MaglevAssembler::Push_Input(masm, item);
        reverse_iterator::<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>::__Cr_op_inc_607db(
            &raw mut begin_1,
        );
    }
}

#[inline]
pub unsafe fn PushIteratorReverse<const N: usize, T: Copy, const M: usize>(
    masm: *mut MaglevAssembler,
    mut range: iterator_range<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>,
) {
    let range_1 = base_Reversed_T_104_278d1::<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>(
        &raw mut range,
    );
    let mut begin_1 = iterator_range::<
        reverse_iterator<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>,
    >::base_begin_const_1eae7(&raw const range_1);
    let end_1 = iterator_range::<
        reverse_iterator<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>,
    >::base_end_const_5cd47(&raw const range_1);
    while op_ne_reverse_iterator___iterator_0_ref::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>(begin_1, end_1) {
        let item = begin_1.__Cr_op_deref_const_c8f8f::<M>();
        MaglevAssembler::Push_Input(masm, item);
        reverse_iterator::<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>::__Cr_op_inc_607db(
            &raw mut begin_1,
        );
    }
}

#[inline]
pub unsafe fn PushIteratorReverse_RepeatIterator_Register(
    masm: *mut MaglevAssembler,
    range: iterator_range<RepeatIterator_Register>,
) {
    let range_1 = Reversed_b0fc(range);
    let mut begin_1 = range_1.base_begin_const_9c209();
    let end_1 = range_1.base_end_const_3780d();
    while op_ne_3a39(begin_1, end_1) {
        let item = begin_1.__Cr_op_deref_const_bd78f();
        MaglevAssembler::Push_Register(masm, item);
        reverse_iterator::<RepeatIterator_Register>::__Cr_op_inc_5e3d2(&raw mut begin_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_bb16d<Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_8c20d<Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args1>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_Input {
    pub _empty: u8,
}

impl PushAllHelper_Input {
    #[inline]
    pub unsafe fn Push(masm: *mut MaglevAssembler, arg: Input) { PushInput(masm, ConstInput::new(arg)); }
}

impl<T: Copy> detail_PushAllHelper_bb16d<transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>> {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut MaglevAssembler,
        arg: Input,
        args: transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>,
        args_4: iterator_range<RepeatIterator_Register>,
    ) {
        detail_PushAllHelper_b89b3::<
            transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>,
            iterator_range<RepeatIterator_Register>,
        >::PushReverse_transform_view_iota_view_i32_i32_Lambda(masm, args, args_4);
        PushInput(masm, ConstInput::new(arg));
    }
}

impl<const N: usize, T: Copy> detail_PushAllHelper_8c20d<transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>> {
    #[inline]
    pub unsafe fn PushReverse<const M: usize>(
        masm: *mut MaglevAssembler,
        arg: Input,
        args: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
    ) {
        detail_PushAllHelper_623dd::<transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>::detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_14027::<M>(masm, args);
        PushInput(masm, ConstInput::new(arg));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_623dd<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_b89b3<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type PushAllHelper_09c0 = detail_PushAllHelper_b89b3<
    ranges_transform_view_iota_view_i32_i32_Lambda_fa815,
    iterator_range<RepeatIterator_Register>,
>;

pub type PushAllHelper_a30a = detail_PushAllHelper_b89b3<
    ranges_transform_view_iota_view_i32_i32_Lambda_c552a,
    iterator_range<RepeatIterator_Register>,
>;

pub type PushAllHelper_df4b = detail_PushAllHelper_b89b3<
    ranges_transform_view_iota_view_i32_i32_Lambda_36afc,
    iterator_range<RepeatIterator_Register>,
>;

pub type PushAllHelper_7f3a =
    detail_PushAllHelper_b89b3<Handle<FeedbackVector>, transform_view<CallBuiltin_stack_args_Lambda>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PushAllHelper_65b1 {
    pub _empty: u8,
}

pub type PushAllHelper_984d = detail_PushAllHelper_b89b3<Handle<SharedFunctionInfo>, Handle<FeedbackCell>>;

pub type PushAllHelper_Register_Handle_Map = detail_PushAllHelper_b89b3<Register, Handle<Map>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_PushAllHelper_0b79b<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type PushAllHelper_Register_Register_Register = detail_PushAllHelper_0b79b<Register, Register, Register>;

pub type PushAllHelper_Tagged_Smi_d70a =
    detail_PushAllHelper_0b79b<Tagged_Smi, Handle<FeedbackVector>, transform_view<CallBuiltin_stack_args_Lambda>>;

pub type PushAllHelper_b6a4 = detail_PushAllHelper_0b79b<
    Tagged_TaggedIndex,
    Handle<FeedbackVector>,
    transform_view<CallBuiltin_stack_args_Lambda>,
>;

impl detail_PushAllHelper_623dd<transform_view<CallBuiltin_stack_args_Lambda>> {
    #[inline]
    pub unsafe fn detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_fcb7f(
        masm: *mut MaglevAssembler,
        arg: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        PushIterator_51ad(masm, arg);
    }

    #[inline]
    pub unsafe fn detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_cb24b(
        masm: *mut MaglevAssembler,
        mut arg: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        detail_PushIteratorReverse___iterator_0_MaglevAssembler_ptr_iterator_range___iterator_0_01273(
            masm,
            make_iterator_range::<transform_view___iterator<CallBuiltin_stack_args_Lambda>>(
                transform_view::<CallBuiltin_stack_args_Lambda>::begin(&raw mut arg),
                transform_view::<CallBuiltin_stack_args_Lambda>::end(&raw mut arg),
            ),
        );
    }
}

impl detail_PushAllHelper_623dd<transform_view<CallWithSpread_args_no_spread_Lambda>> {
    #[inline]
    pub unsafe fn detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_98a68(
        masm: *mut MaglevAssembler,
        arg: transform_view<CallWithSpread_args_no_spread_Lambda>,
    ) {
        PushIterator_ff35(masm, arg);
    }

    #[inline]
    pub unsafe fn detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_a4aaf(
        masm: *mut MaglevAssembler,
        mut arg: transform_view<CallWithSpread_args_no_spread_Lambda>,
    ) {
        detail_PushIteratorReverse___iterator_0_MaglevAssembler_ptr_iterator_range___iterator_0_5a6fc(
            masm,
            make_iterator_range::<transform_view___iterator<CallWithSpread_args_no_spread_Lambda>>(
                transform_view::<CallWithSpread_args_no_spread_Lambda>::begin(&raw mut arg),
                transform_view::<CallWithSpread_args_no_spread_Lambda>::end(&raw mut arg),
            ),
        );
    }
}

impl detail_PushAllHelper_623dd<transform_view<ConstructWithSpread_args_no_spread_Lambda>> {
    #[inline]
    pub unsafe fn detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_b70bb(
        masm: *mut MaglevAssembler,
        arg: transform_view<ConstructWithSpread_args_no_spread_Lambda>,
    ) {
        PushIterator_352c(masm, arg);
    }

    #[inline]
    pub unsafe fn detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_cbc8f(
        masm: *mut MaglevAssembler,
        mut arg: transform_view<ConstructWithSpread_args_no_spread_Lambda>,
    ) {
        detail_PushIteratorReverse___iterator_0_MaglevAssembler_ptr_iterator_range___iterator_0_65213(
            masm,
            make_iterator_range::<transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda>>(
                transform_view::<ConstructWithSpread_args_no_spread_Lambda>::begin(&raw mut arg),
                transform_view::<ConstructWithSpread_args_no_spread_Lambda>::end(&raw mut arg),
            ),
        );
    }
}

impl<const N: usize, T: Copy> detail_PushAllHelper_623dd<transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>> {
    #[inline]
    pub unsafe fn detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_f43a5<const M: usize>(
        masm: *mut MaglevAssembler,
        arg: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
    ) {
        PushIterator::<N, T, M>(masm, arg);
    }

    #[inline]
    pub unsafe fn detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_14027<const M: usize>(
        masm: *mut MaglevAssembler,
        mut arg: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
    ) {
        PushIteratorReverse::<N, T, M>(
            masm,
            make_iterator_range::<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>(
                transform_view::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::begin(&raw mut arg),
                transform_view::<VarargsNodeTMixin_args_from_to_Lambda<N, T>>::end(&raw mut arg),
            ),
        );
    }
}

impl<T: Copy> detail_PushAllHelper_623dd<Handle<T>> {
    #[inline]
    pub unsafe fn Push(masm: *mut MaglevAssembler, arg: Handle<T>) {
        MacroAssembler::Push_Handle_HeapObject(masm as *mut MacroAssembler, Handle::<HeapObject>::new_T_172::<T>(arg));
    }
}

impl PushAllHelper_65b1 {
    #[inline]
    pub unsafe fn Push(
        masm: *mut MaglevAssembler,
        arg: Handle<FunctionTemplateInfo>,
        args: Register,
        args_4: Register,
        args_5: Register,
    ) {
        MacroAssembler::Push_Handle_HeapObject(
            masm as *mut MacroAssembler,
            Handle::<HeapObject>::new_T_172::<FunctionTemplateInfo>(arg),
        );
        PushAllHelper_Register_Register_Register::Push(masm, args, args_4, args_5);
    }
}

impl PushAllHelper_984d {
    #[inline]
    pub unsafe fn Push_Handle_SharedFunctionInfo(
        masm: *mut MaglevAssembler,
        arg: Handle<SharedFunctionInfo>,
        args: Handle<FeedbackCell>,
    ) {
        MacroAssembler::Push_Handle_HeapObject(
            masm as *mut MacroAssembler,
            Handle::<HeapObject>::new_T_172::<SharedFunctionInfo>(arg),
        );
        detail_PushAllHelper_623dd::<Handle<FeedbackCell>>::Push(masm, args);
    }
}

impl detail_PushAllHelper_623dd<Operand> {
    #[inline]
    pub unsafe fn Push_Operand(masm: *mut MaglevAssembler, arg: Operand) {
        MacroAssembler::Push(masm as *mut MacroAssembler, arg);
    }
}

impl PushAllHelper_Register_Handle_Map {
    #[inline]
    pub unsafe fn Push_Handle_Map(masm: *mut MaglevAssembler, arg: Register, args: Handle<Map>) {
        MacroAssembler::Push_Register(masm as *mut MacroAssembler, arg);
        detail_PushAllHelper_623dd::<Handle<Map>>::Push(masm, args);
    }
}

impl PushAllHelper_Register_Register_Register {
    #[inline]
    pub unsafe fn Push(masm: *mut MaglevAssembler, arg: Register, args: Register, args_4: Register) {
        MacroAssembler::Push_Register(masm as *mut MacroAssembler, arg);
        detail_PushAllHelper_b89b3::<Register, Register>::Push(masm, args, args_4);
    }
}

impl detail_PushAllHelper_b89b3<Register, Register> {
    #[inline]
    pub unsafe fn Push(masm: *mut MaglevAssembler, arg: Register, args: Register) {
        MacroAssembler::Push_Register(masm as *mut MacroAssembler, arg);
        detail_PushAllHelper_623dd::<Register>::Push_Register(masm, args);
    }
}

impl detail_PushAllHelper_623dd<Register> {
    #[inline]
    pub unsafe fn Push_Register(masm: *mut MaglevAssembler, arg: Register) {
        MacroAssembler::Push_Register(masm as *mut MacroAssembler, arg);
    }
}

impl detail_PushAllHelper_623dd<Tagged_Smi> {
    #[inline]
    pub unsafe fn Push_Tagged_Smi(masm: *mut MaglevAssembler, arg: Tagged_Smi) {
        MacroAssembler::Push_Tagged_Smi(masm as *mut MacroAssembler, arg);
    }
}

impl detail_PushAllHelper_623dd<Tagged_TaggedIndex> {
    #[inline]
    pub unsafe fn Push_Tagged_TaggedIndex(masm: *mut MaglevAssembler, arg: Tagged_TaggedIndex) {
        MacroAssembler::Push_Tagged_TaggedIndex(masm as *mut MacroAssembler, arg);
    }
}

impl<T: Copy>
    detail_PushAllHelper_b89b3<
        transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>,
        iterator_range<RepeatIterator_Register>,
    >
{
    #[inline]
    pub unsafe fn PushReverse_transform_view_iota_view_i32_i32_Lambda(
        masm: *mut MaglevAssembler,
        mut arg: transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>,
        args: iterator_range<RepeatIterator_Register>,
    ) {
        PushIteratorReverse_iterator_range_RepeatIterator_Register::<T>(
            masm,
            make_iterator_range::<transform_view___iterator<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>(
                transform_view::<VarargsNodeTMixin_args_from_to_Lambda<4, T>>::begin(&raw mut arg),
                transform_view::<VarargsNodeTMixin_args_from_to_Lambda<4, T>>::end(&raw mut arg),
            ),
            args,
        );
    }
}

impl detail_PushAllHelper_623dd<iterator_range<RepeatIterator_Register>> {
    #[inline]
    pub unsafe fn PushReverse_iterator_range_RepeatIterator_Register(
        masm: *mut MaglevAssembler,
        arg: iterator_range<RepeatIterator_Register>,
    ) {
        PushIteratorReverse_RepeatIterator_Register(masm, arg);
    }
}

impl PushAllHelper_7f3a {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut MaglevAssembler,
        arg: Handle<FeedbackVector>,
        args: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        detail_PushAllHelper_623dd::<transform_view<CallBuiltin_stack_args_Lambda>>::detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_cb24b(masm, args);
        MaglevAssembler::Push::<FeedbackVector>(masm, arg);
    }
}

impl detail_PushAllHelper_623dd<Handle<FeedbackVector>> {
    #[inline]
    pub unsafe fn PushReverse(masm: *mut MaglevAssembler, arg: Handle<FeedbackVector>) {
        MaglevAssembler::Push::<FeedbackVector>(masm, arg);
    }
}

impl PushAllHelper_Tagged_Smi_d70a {
    #[inline]
    pub unsafe fn PushReverse(
        masm: *mut MaglevAssembler,
        arg: Tagged_Smi,
        args: Handle<FeedbackVector>,
        args_4: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        PushAllHelper_7f3a::PushReverse(masm, args, args_4);
        MaglevAssembler::Push_Tagged_Smi(masm, arg);
    }
}

impl PushAllHelper_b6a4 {
    #[inline]
    pub unsafe fn PushReverse_Tagged_TaggedIndex(
        masm: *mut MaglevAssembler,
        arg: Tagged_TaggedIndex,
        args: Handle<FeedbackVector>,
        args_4: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        PushAllHelper_7f3a::PushReverse(masm, args, args_4);
        MaglevAssembler::Push_Tagged_TaggedIndex(masm, arg);
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn Push_2d29(this: *mut Self, vals: transform_view<CallBuiltin_stack_args_Lambda>) {
        detail_PushAllHelper_623dd::<transform_view<CallBuiltin_stack_args_Lambda>>::detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_fcb7f(this, vals);
    }

    #[inline]
    pub unsafe fn Push_7490(this: *mut Self, vals: transform_view<CallWithSpread_args_no_spread_Lambda>) {
        detail_PushAllHelper_623dd::<transform_view<CallWithSpread_args_no_spread_Lambda>>::detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_98a68(this, vals);
    }

    #[inline]
    pub unsafe fn Push_4a04(this: *mut Self, vals: transform_view<ConstructWithSpread_args_no_spread_Lambda>) {
        detail_PushAllHelper_623dd::<transform_view<ConstructWithSpread_args_no_spread_Lambda>>::detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_b70bb(this, vals);
    }

    #[inline]
    pub unsafe fn Push_transform_view_iota_view_i32_i32_Lambda<const N: usize, T: Copy, const M: usize>(
        this: *mut Self,
        vals: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
    ) {
        detail_PushAllHelper_623dd::<transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>::detail_Push_MaglevAssembler_ptr_transform_view_iota_view_i3_f43a5::<M>(this, vals);
    }

    #[inline]
    pub unsafe fn Push<T: Copy>(this: *mut Self, vals: Handle<T>) {
        detail_PushAllHelper_623dd::<Handle<T>>::Push(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse<const N: usize, T: Copy, const M: usize>(
        this: *mut Self,
        vals: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
    ) {
        detail_PushAllHelper_623dd::<transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>::detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_14027::<M>(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_Input_transform_view_iota_view_i32_i32_Lambda_i<T: Copy>(
        this: *mut Self,
        vals: Input,
        vals_2: transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>,
        vals_3: iterator_range<RepeatIterator_Register>,
    ) {
        detail_PushAllHelper_bb16d::<transform_view<VarargsNodeTMixin_args_from_to_Lambda<4, T>>>::PushReverse(
            this, vals, vals_2, vals_3,
        );
    }

    #[inline]
    pub unsafe fn PushReverse_Input_transform_view_iota_view_i32_i32_Lambda_2<
        const N: usize,
        T: Copy,
        const M: usize,
    >(
        this: *mut Self,
        vals: Input,
        vals_2: transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>,
    ) {
        detail_PushAllHelper_8c20d::<transform_view<VarargsNodeTMixin_args_from_to_Lambda<N, T>>>::PushReverse::<M>(
            this, vals, vals_2,
        );
    }

    #[inline]
    pub unsafe fn Push_efe1(
        this: *mut Self,
        vals: Handle<FunctionTemplateInfo>,
        vals_2: Register,
        vals_3: Register,
        vals_4: Register,
    ) {
        PushAllHelper_65b1::Push(this, vals, vals_2, vals_3, vals_4);
    }

    #[inline]
    pub unsafe fn Push_7faa(this: *mut Self, vals: Handle<SharedFunctionInfo>, vals_2: Handle<FeedbackCell>) {
        PushAllHelper_984d::Push_Handle_SharedFunctionInfo(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn Push_Operand(this: *mut Self, vals: Operand) {
        detail_PushAllHelper_623dd::<Operand>::Push_Operand(this, vals);
    }

    #[inline]
    pub unsafe fn Push_Register_Handle_Map(this: *mut Self, vals: Register, vals_2: Handle<Map>) {
        PushAllHelper_Register_Handle_Map::Push_Handle_Map(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn Push_Register_Register(this: *mut Self, vals: Register, vals_2: Register) {
        detail_PushAllHelper_b89b3::<Register, Register>::Push(this, vals, vals_2);
    }

    #[inline]
    pub unsafe fn Push_Register(this: *mut Self, vals: Register) {
        detail_PushAllHelper_623dd::<Register>::Push_Register(this, vals);
    }

    #[inline]
    pub unsafe fn Push_Tagged_Smi(this: *mut Self, vals: Tagged_Smi) {
        detail_PushAllHelper_623dd::<Tagged_Smi>::Push_Tagged_Smi(this, vals);
    }

    #[inline]
    pub unsafe fn Push_Tagged_TaggedIndex(this: *mut Self, vals: Tagged_TaggedIndex) {
        detail_PushAllHelper_623dd::<Tagged_TaggedIndex>::Push_Tagged_TaggedIndex(this, vals);
    }

    #[inline]
    pub unsafe fn Push_Input(this: *mut Self, vals: Input) { PushAllHelper_Input::Push(this, vals); }

    #[inline]
    pub unsafe fn PushReverse_d677(this: *mut Self, vals: transform_view<CallBuiltin_stack_args_Lambda>) {
        detail_PushAllHelper_623dd::<transform_view<CallBuiltin_stack_args_Lambda>>::detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_cb24b(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_32ab(this: *mut Self, vals: transform_view<CallWithSpread_args_no_spread_Lambda>) {
        detail_PushAllHelper_623dd::<transform_view<CallWithSpread_args_no_spread_Lambda>>::detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_a4aaf(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_9676(this: *mut Self, vals: transform_view<ConstructWithSpread_args_no_spread_Lambda>) {
        detail_PushAllHelper_623dd::<transform_view<ConstructWithSpread_args_no_spread_Lambda>>::detail_PushReverse_MaglevAssembler_ptr_transform_view_iota_view_i3_cbc8f(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_Handle_FeedbackVector(this: *mut Self, vals: Handle<FeedbackVector>) {
        detail_PushAllHelper_623dd::<Handle<FeedbackVector>>::PushReverse(this, vals);
    }

    #[inline]
    pub unsafe fn PushReverse_Tagged_Smi_a75c(
        this: *mut Self,
        vals: Tagged_Smi,
        vals_2: Handle<FeedbackVector>,
        vals_3: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        PushAllHelper_Tagged_Smi_d70a::PushReverse(this, vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn PushReverse_ee47(
        this: *mut Self,
        vals: Tagged_TaggedIndex,
        vals_2: Handle<FeedbackVector>,
        vals_3: transform_view<CallBuiltin_stack_args_Lambda>,
    ) {
        PushAllHelper_b6a4::PushReverse_Tagged_TaggedIndex(this, vals, vals_2, vals_3);
    }

    #[inline]
    pub unsafe fn BindJumpTarget(this: *mut Self, label: *mut Label) {
        MacroAssembler::BindJumpTarget(this as *mut MacroAssembler, label);
    }

    #[inline]
    pub unsafe fn BindBlock(this: *mut Self, block: *mut BasicBlock) {
        Assembler::bind(this as *mut Assembler, BasicBlock::label(block));
    }

    /// Returns the condition code satisfied if tagging is successful. Only use
    /// this when SmiValuesAre31Bits(); otherwise use SmiTag(dst, src).
    #[inline]
    pub unsafe fn TrySmiTagInt32(this: *mut Self, dst: Register, src: Register) -> Condition {
        rt::check!(!SmiValuesAre32Bits(), V8_Fatal, c"!SmiValuesAre32Bits()");
        Self::Move_Register(this, dst, src);
        Assembler::addl_Register_Register(this as *mut Assembler, dst, dst);
        kNoOverflow
    }

    /// Try to smi-tag {obj}. Result is thrown away. Only use this when
    /// SmiValuesAre31Bits().
    #[inline]
    pub unsafe fn CheckInt32IsSmi(this: *mut Self, obj: Register, fail: *mut Label, mut scratch: Register) {
        rt::check!(!SmiValuesAre32Bits(), V8_Fatal, c"!SmiValuesAre32Bits()");
        if scratch.base.op_eq(RegisterBase::<Register>::internal_no_reg_c6fc0().base) {
            scratch = kScratchRegister;
        }
        Assembler::movl_Register_Register(this as *mut Assembler, scratch, obj);
        Assembler::addl_Register_Register(this as *mut Assembler, scratch, scratch);
        Self::JumpIf(this, kOverflow, fail, Label::kFar);
    }

    /// Add/Subtract a constant (not smi tagged) to a smi. Jump to {fail} if the
    /// result doesn't fit.
    #[inline]
    pub unsafe fn SmiAddConstant_Register(
        this: *mut Self,
        dst: Register,
        src: Register,
        value: i32,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        Self::Move_Register(this, dst, src);
        if value != 0 {
            if SmiValuesAre31Bits() {
                Assembler::addl_Register_Immediate(
                    this as *mut Assembler,
                    dst,
                    Immediate::new_Tagged_Smi(Smi::FromInt(value)),
                );
            } else {
                Self::Move_Tagged_Smi(this, kScratchRegister, Smi::FromInt(value));
                Assembler::addq_Register_Register(this as *mut Assembler, dst, kScratchRegister);
            }
            Self::JumpIf(this, kOverflow, fail, distance);
        }
    }

    #[inline]
    pub unsafe fn SmiSubConstant_Register(
        this: *mut Self,
        dst: Register,
        src: Register,
        value: i32,
        fail: *mut Label,
        distance: Label_Distance,
    ) {
        Self::Move_Register(this, dst, src);
        if value != 0 {
            if SmiValuesAre31Bits() {
                Assembler::subl_Register_Immediate(
                    this as *mut Assembler,
                    dst,
                    Immediate::new_Tagged_Smi(Smi::FromInt(value)),
                );
            } else {
                Self::Move_Tagged_Smi(this, kScratchRegister, Smi::FromInt(value));
                Assembler::subq_Register_Register(this as *mut Assembler, dst, kScratchRegister);
            }
            Self::JumpIf(this, kOverflow, fail, distance);
        }
    }

    #[inline]
    pub unsafe fn MoveHeapNumber(this: *mut Self, dst: Register, value: f64) {
        Assembler::movq_heap_number(this as *mut Assembler, dst, value);
    }

    #[inline]
    pub unsafe fn IsRootConstant(this: *mut Self, input: Input, root_index: RootIndex) -> Condition {
        if InstructionOperand::IsRegister(input.operand()) {
            MacroAssembler::CompareRoot_Register(
                this as *mut MacroAssembler,
                ToRegister_InstructionOperand_ref(input.operand()),
                root_index,
                comparison_mode::kDefault,
            );
        } else {
            MacroAssembler::CompareRoot(
                this as *mut MacroAssembler,
                Self::ToMemOperand(this, input.operand()),
                root_index,
            );
        }
        equal
    }

    #[inline]
    pub unsafe fn GetFramePointer(this: *mut Self) -> Register { rbp }

    #[inline]
    pub unsafe fn GetStackSlot(this: *mut Self, operand: AllocatedOperand) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(
            v_1,
            rbp,
            Self::GetFramePointerOffsetForStackSlot_AllocatedOperand_ref(this, operand),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn ToMemOperand(this: *mut Self, operand: *const InstructionOperand) -> Operand {
        Self::GetStackSlot(this, AllocatedOperand::cast_InstructionOperand_ref(operand))
    }

    #[inline]
    pub unsafe fn BuildTypedArrayDataPointer(this: *mut Self, data_pointer: Register, object: Register) {
        Self::LoadExternalPointerField(
            this,
            data_pointer,
            FieldOperand(object, offset_of!(JSTypedArray, external_pointer_) as i32),
        );
        if JSTypedArray::kMaxSizeInHeap == 0 {
            return;
        }
        let base = kScratchRegister;
        Assembler::movl_Register_Operand(
            this as *mut Assembler,
            base,
            FieldOperand(object, offset_of!(JSTypedArray, base_pointer_) as i32),
        );
        Assembler::addq_Register_Register(this as *mut Assembler, data_pointer, base);
    }

    #[inline]
    pub unsafe fn TypedArrayElementOperand(
        this: *mut Self,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(v_1, data_pointer, index, ScaleFactorFromInt(element_size), 0);
        *v_1
    }

    #[inline]
    pub unsafe fn StoreDataViewElement(
        this: *mut Self,
        value: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(element_address, data_pointer, index, times_1, 0);
        Self::StoreField(this, *element_address, value, element_size);
    }

    #[inline]
    pub unsafe fn LoadDataViewElement(
        this: *mut Self,
        result: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(element_address, data_pointer, index, times_1, 0);
        Self::LoadSignedField(this, result, *element_address, element_size);
    }

    #[inline]
    pub unsafe fn LoadUnsignedDataViewElement(
        this: *mut Self,
        result: Register,
        data_pointer: Register,
        index: Register,
        element_size: i32,
    ) {
        rt::local!(element_address, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(element_address, data_pointer, index, times_1, 0);
        Self::LoadUnsignedField(this, result, *element_address, element_size);
    }

    #[inline]
    pub unsafe fn LoadTaggedFieldByIndex(
        this: *mut Self,
        result: Register,
        object: Register,
        index: Register,
        scale: i32,
        offset: i32,
    ) {
        Self::LoadTaggedField(this, result, FieldOperand_Register(object, index, ScaleFactorFromInt(scale), offset));
    }

    #[inline]
    pub unsafe fn LoadBoundedSizeFromObject(this: *mut Self, result: Register, object: Register, offset: i32) {
        Assembler::movq_Register_Operand(this as *mut Assembler, result, FieldOperand(object, offset));
        Assembler::shrq_Register(this as *mut Assembler, result, Immediate::new(kBoundedSizeShift as i32));
    }

    #[inline]
    pub unsafe fn LoadExternalPointerField(this: *mut Self, result: Register, operand: Operand) {
        MacroAssembler::LoadSandboxedPointerField(this as *mut MacroAssembler, result, operand);
    }

    #[inline]
    pub unsafe fn LoadFixedArrayElement(this: *mut Self, result: Register, array: Register, index: Register) {
        if FlagValues::debug_code.to_bool() {
            Self::AssertObjectTypeInRange(
                this,
                array,
                instance_types::FIRST_FIXED_ARRAY_TYPE,
                instance_types::LAST_FIXED_ARRAY_TYPE,
                abort_reason::kUnexpectedValue,
            );
            Self::CompareInt32AndAssert(
                this,
                index,
                0,
                kUnsignedGreaterThanEqual,
                abort_reason::kUnexpectedNegativeValue,
            );
        }
        Self::LoadTaggedFieldByIndex(
            this,
            result,
            array,
            index,
            kTaggedSize,
            FixedArray::OffsetOfDataStart_FixedArray(),
        );
    }

    #[inline]
    pub unsafe fn LoadTaggedFieldWithoutDecompressing(
        this: *mut Self,
        result: Register,
        object: Register,
        offset: i32,
    ) {
        MacroAssembler::LoadTaggedFieldWithoutDecompressing(
            this as *mut MacroAssembler,
            result,
            FieldMemOperand(object, offset),
        );
    }

    #[inline]
    pub unsafe fn LoadFixedArrayElementWithoutDecompressing(
        this: *mut Self,
        result: Register,
        array: Register,
        index: Register,
    ) {
        if FlagValues::debug_code.to_bool() {
            Self::AssertObjectTypeInRange(
                this,
                array,
                instance_types::FIRST_FIXED_ARRAY_TYPE,
                instance_types::LAST_FIXED_ARRAY_TYPE,
                abort_reason::kUnexpectedValue,
            );
            Self::CompareInt32AndAssert(
                this,
                index,
                0,
                kUnsignedGreaterThanEqual,
                abort_reason::kUnexpectedNegativeValue,
            );
        }
        MacroAssembler::LoadTaggedFieldWithoutDecompressing(
            this as *mut MacroAssembler,
            result,
            FieldOperand_Register(array, index, times_tagged_size, FixedArray::OffsetOfDataStart_FixedArray()),
        );
    }

    #[inline]
    pub unsafe fn LoadFixedDoubleArrayElement(this: *mut Self, result: XMMRegister, array: Register, index: Register) {
        if FlagValues::debug_code.to_bool() {
            Self::AssertObjectType(
                this,
                array,
                instance_types::FIXED_DOUBLE_ARRAY_TYPE,
                abort_reason::kUnexpectedValue,
            );
            Self::CompareInt32AndAssert(
                this,
                index,
                0,
                kUnsignedGreaterThanEqual,
                abort_reason::kUnexpectedNegativeValue,
            );
        }
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            result,
            FieldOperand_Register(array, index, times_8, FixedDoubleArray::OffsetOfDataStart_FixedDoubleArray()),
        );
    }

    #[inline]
    pub unsafe fn StoreFixedDoubleArrayElement(this: *mut Self, array: Register, index: Register, value: XMMRegister) {
        SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            FieldOperand_Register(array, index, times_8, FixedDoubleArray::OffsetOfDataStart_FixedDoubleArray()),
            value,
        );
    }

    #[inline]
    pub unsafe fn LoadSignedField(this: *mut Self, result: Register, operand: Operand, size: i32) {
        if size == 1 {
            Assembler::movsxbl(this as *mut Assembler, result, operand);
        } else if size == 2 {
            Assembler::movsxwl(this as *mut Assembler, result, operand);
        } else {
            Assembler::movl_Register_Operand(this as *mut Assembler, result, operand);
        }
    }

    #[inline]
    pub unsafe fn LoadUnsignedField(this: *mut Self, result: Register, operand: Operand, size: i32) {
        if size == 1 {
            Assembler::movzxbl_Register_Operand(this as *mut Assembler, result, operand);
        } else if size == 2 {
            Assembler::movzxwl_Register_Operand(this as *mut Assembler, result, operand);
        } else {
            Assembler::movl_Register_Operand(this as *mut Assembler, result, operand);
        }
    }

    #[inline]
    pub unsafe fn SetSlotAddressForTaggedField(this: *mut Self, slot_reg: Register, object: Register, offset: i32) {
        Assembler::leaq_Register_Operand(this as *mut Assembler, slot_reg, FieldOperand(object, offset));
    }

    #[inline]
    pub unsafe fn SetSlotAddressForFixedArrayElement(
        this: *mut Self,
        slot_reg: Register,
        object: Register,
        index: Register,
    ) {
        Assembler::leaq_Register_Operand(
            this as *mut Assembler,
            slot_reg,
            FieldOperand_Register(object, index, times_tagged_size, FixedArray::OffsetOfDataStart_FixedArray()),
        );
    }

    #[inline]
    pub unsafe fn StoreTaggedFieldNoWriteBarrier(this: *mut Self, object: Register, offset: i32, value: Register) {
        MacroAssembler::StoreTaggedField(this as *mut MacroAssembler, FieldOperand(object, offset), value);
    }

    #[inline]
    pub unsafe fn StoreTaggedFieldNoWriteBarrier_ValueNode_ptr(
        this: *mut Self,
        object: Register,
        offset: i32,
        constant: *mut ValueNode,
    ) {
        match NodeBase::opcode(&raw const (*constant).base.base) {
            opcode::kSmiConstant => {
                MacroAssembler::StoreTaggedField_Immediate(
                    this as *mut MacroAssembler,
                    FieldOperand(object, offset),
                    Immediate::new_Tagged_Smi(SmiConstant::value(NodeBase::Cast::<SmiConstant>(
                        &raw mut (*constant).base.base,
                    ))),
                );
            }
            opcode::kRootConstant => {
                MacroAssembler::StoreTaggedField_Immediate(
                    this as *mut MacroAssembler,
                    FieldOperand(object, offset),
                    Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(
                        this as *mut MacroAssemblerBase,
                        RootConstant::index(NodeBase::Cast::<RootConstant>(&raw mut (*constant).base.base)),
                    ) as i32),
                );
            }
            opcode::kHeapConstant => {
                Self::StoreTaggedFieldNoWriteBarrier_Handle_HeapObject(
                    this,
                    object,
                    offset,
                    HeapObjectRef::object(&HeapConstant::object(NodeBase::Cast::<HeapConstant>(
                        &raw mut (*constant).base.base,
                    ))),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn StoreTaggedFieldNoWriteBarrier_Handle_HeapObject(
        this: *mut Self,
        object: Register,
        offset: i32,
        constant: Handle<HeapObject>,
    ) {
        let mut root_index: RootIndex = 0;
        if RootsTable::IsRootHandle_HeapObject(
            Isolate::roots_table(MacroAssemblerBase::isolate(this as *const MacroAssemblerBase)),
            constant,
            &raw mut root_index,
        ) && MacroAssemblerBase::CanBeImmediate(root_index)
        {
            MacroAssembler::StoreTaggedField_Immediate(
                this as *mut MacroAssembler,
                FieldOperand(object, offset),
                Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, root_index) as i32),
            );
            return;
        }
        // Embed the compressed object as a relocatable immediate, like
        // {MacroAssembler::Move(Register, Handle<HeapObject>, RelocInfo::Mode)} does
        // for the register form. Maglev code is never isolate-independent, so no
        // root-relative load is needed.
        let index = AssemblerBase::AddEmbeddedObject(this as *mut AssemblerBase, constant);
        MacroAssembler::StoreTaggedField_Immediate(
            this as *mut MacroAssembler,
            FieldOperand(object, offset),
            Immediate::new_Mode(index as i32, RelocInfo::COMPRESSED_EMBEDDED_OBJECT),
        );
    }

    #[inline]
    pub unsafe fn StoreFixedArrayElementNoWriteBarrier(
        this: *mut Self,
        array: Register,
        index: Register,
        value: Register,
    ) {
        MacroAssembler::StoreTaggedField(
            this as *mut MacroAssembler,
            FieldOperand_Register(array, index, times_tagged_size, FixedArray::OffsetOfDataStart_FixedArray()),
            value,
        );
    }

    #[inline]
    pub unsafe fn StoreTaggedSignedField(this: *mut Self, object: Register, offset: i32, value: Register) {
        MacroAssembler::StoreTaggedField(this as *mut MacroAssembler, FieldOperand(object, offset), value);
    }

    #[inline]
    pub unsafe fn StoreTaggedSignedField_Tagged_Smi(this: *mut Self, object: Register, offset: i32, value: Tagged_Smi) {
        MacroAssembler::StoreTaggedSignedField(this as *mut MacroAssembler, FieldOperand(object, offset), value);
    }

    #[inline]
    pub unsafe fn StoreInt32Field(this: *mut Self, object: Register, offset: i32, value: i32) {
        Assembler::movl_Operand_Immediate(this as *mut Assembler, FieldOperand(object, offset), Immediate::new(value));
    }

    #[inline]
    pub unsafe fn StoreField(this: *mut Self, operand: Operand, value: Register, size: i32) {
        if size == 1 {
            Assembler::movb(this as *mut Assembler, operand, value);
        } else if size == 2 {
            Assembler::movw(this as *mut Assembler, operand, value);
        } else {
            Assembler::movl_Operand_Register(this as *mut Assembler, operand, value);
        }
    }

    #[inline]
    pub unsafe fn StoreTrustedPointerFieldNoWriteBarrier(
        this: *mut Self,
        object: Register,
        offset: i32,
        value: Register,
    ) {
        MacroAssembler::StoreTrustedPointerField(this as *mut MacroAssembler, FieldOperand(object, offset), value);
    }

    #[inline]
    pub unsafe fn ReverseByteOrder(this: *mut Self, value: Register, size: i32) {
        if size == 2 {
            Assembler::bswapl(this as *mut Assembler, value);
            Assembler::sarl_Register(this as *mut Assembler, value, Immediate::new(16));
        } else if size == 4 {
            Assembler::bswapl(this as *mut Assembler, value);
        }
    }

    #[inline]
    pub unsafe fn ReverseByteOrderUnsigned(this: *mut Self, value: Register, size: i32) {
        if size == 2 {
            Assembler::bswapl(this as *mut Assembler, value);
            Assembler::shrl_Register(this as *mut Assembler, value, Immediate::new(16));
        } else if size == 4 {
            Assembler::bswapl(this as *mut Assembler, value);
        }
    }

    #[inline]
    pub unsafe fn StackSlotOperand(this: *mut Self, stack_slot: StackSlot) -> Operand {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rbp, stack_slot.index);
        *v_1
    }

    #[inline]
    pub unsafe fn IncrementInt32(this: *mut Self, reg: Register) {
        Assembler::incl_Register(this as *mut Assembler, reg);
    }

    #[inline]
    pub unsafe fn DecrementInt32(this: *mut Self, reg: Register) {
        Assembler::decl_Register(this as *mut Assembler, reg);
    }

    #[inline]
    pub unsafe fn AddInt32(this: *mut Self, reg: Register, amount: i32) {
        Assembler::addl_Register_Immediate(this as *mut Assembler, reg, Immediate::new(amount));
    }

    #[inline]
    pub unsafe fn AddInt32_Register_Register(this: *mut Self, reg: Register, other: Register) {
        Assembler::addl_Register_Register(this as *mut Assembler, reg, other);
    }

    #[inline]
    pub unsafe fn AddInt32_Register_Register_i32(this: *mut Self, dst: Register, src: Register, amount: i32) {
        if dst.base.op_eq(src.base) {
            Self::AddInt32(this, dst, amount);
        } else {
            Assembler::leal_Register_Operand(this as *mut Assembler, dst, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, src, amount);
                *v_1
            });
        }
    }

    #[inline]
    pub unsafe fn AndInt32(this: *mut Self, reg: Register, mask: i32) {
        Assembler::andl_Register_Immediate(this as *mut Assembler, reg, Immediate::new(mask));
    }

    #[inline]
    pub unsafe fn AndInt32_Register(this: *mut Self, dst: Register, src: Register, mask: i32) {
        if dst.base.op_ne(src.base) {
            Self::Move_Register(this, dst, src);
        }
        Self::AndInt32(this, dst, mask);
    }

    #[inline]
    pub unsafe fn OrInt32(this: *mut Self, reg: Register, mask: i32) {
        Assembler::orl_Register_Immediate(this as *mut Assembler, reg, Immediate::new(mask));
    }

    #[inline]
    pub unsafe fn OrInt32_Register(this: *mut Self, reg: Register, other: Register) {
        Assembler::orl_Register_Register(this as *mut Assembler, reg, other);
    }

    #[inline]
    pub unsafe fn ShiftLeft(this: *mut Self, reg: Register, amount: i32) {
        Assembler::shll_Register(this as *mut Assembler, reg, Immediate::new(amount));
    }

    #[inline]
    pub unsafe fn LoadAddress(this: *mut Self, dst: Register, location: Operand) {
        Assembler::leaq_Register_Operand(this as *mut Assembler, dst, location);
    }

    #[inline]
    pub unsafe fn MakeWeak(this: *mut Self, dst: Register, src: Register) {
        if dst.base.op_ne(src.base) {
            Self::Move_Register(this, dst, src);
        }
        Assembler::orq_Register_Immediate(this as *mut Assembler, dst, Immediate::new(kWeakHeapObjectTag));
    }

    #[inline]
    pub unsafe fn EmitEnterExitFrame(
        this: *mut Self,
        extra_slots: i32,
        frame_type: StackFrame_Type,
        scratch: Register,
    ) {
        MacroAssembler::EnterExitFrame(this as *mut MacroAssembler, extra_slots, frame_type);
    }

    #[inline]
    pub unsafe fn Move_StackSlot_Register(this: *mut Self, dst: StackSlot, src: Register) {
        Assembler::movq_Operand_Register(this as *mut Assembler, Self::StackSlotOperand(this, dst), src);
    }

    #[inline]
    pub unsafe fn Move_StackSlot_XMMRegister(this: *mut Self, dst: StackSlot, src: XMMRegister) {
        SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            Self::StackSlotOperand(this, dst),
            src,
        );
    }

    #[inline]
    pub unsafe fn Move_Register_StackSlot(this: *mut Self, dst: Register, src: StackSlot) {
        Assembler::movq_Register_Operand(this as *mut Assembler, dst, Self::StackSlotOperand(this, src));
    }

    #[inline]
    pub unsafe fn Move_XMMRegister_StackSlot(this: *mut Self, dst: XMMRegister, src: StackSlot) {
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            dst,
            Self::StackSlotOperand(this, src),
        );
    }

    #[inline]
    pub unsafe fn Move_Operand_Register(this: *mut Self, dst: Operand, src: Register) {
        Assembler::movq_Operand_Register(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn Move_Tagged_TaggedIndex(this: *mut Self, dst: Register, i: Tagged_TaggedIndex) {
        MacroAssembler::Move_Register_Tagged_TaggedIndex(this as *mut MacroAssembler, dst, i);
    }

    #[inline]
    pub unsafe fn Move_XMMRegister_XMMRegister(this: *mut Self, dst: XMMRegister, src: XMMRegister) {
        MacroAssembler::Move_XMMRegister_XMMRegister(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn Move_Tagged_Smi(this: *mut Self, dst: Register, src: Tagged_Smi) {
        MacroAssembler::Move_Register_Tagged_Smi(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn Move_Register_ExternalReference(this: *mut Self, dst: Register, src: ExternalReference) {
        MacroAssembler::Move_Register_ExternalReference(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn Move_Register_Operand(this: *mut Self, dst: Register, src: Operand) {
        MacroAssembler::Move_Register_Operand(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn Move_Register(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::Move_Register_Register(this as *mut MacroAssembler, dst, src);
    }

    #[inline]
    pub unsafe fn Move(this: *mut Self, dst: Register, i: i32) {
        // Move as a uint32 to avoid sign extension.
        MacroAssembler::Move_Register_isize(this as *mut MacroAssembler, dst, i as u32 as isize);
    }

    #[inline]
    pub unsafe fn Move_u32(this: *mut Self, dst: Register, i: u32) {
        // Move as a uint32 to avoid sign extension.
        MacroAssembler::Move_Register_isize(this as *mut MacroAssembler, dst, i as isize);
    }

    #[inline]
    pub unsafe fn Move_TrustedPointerTag(this: *mut Self, dst: Register, i: TrustedPointerTag) {
        MacroAssembler::Move_Register_isize(this as *mut MacroAssembler, dst, i as isize);
    }

    #[inline]
    pub unsafe fn Move_XMMRegister_f64(this: *mut Self, dst: XMMRegister, n: f64) {
        MacroAssembler::Move_XMMRegister_f64(this as *mut MacroAssembler, dst, n);
    }

    #[inline]
    pub unsafe fn Move_XMMRegister_Float64(this: *mut Self, dst: XMMRegister, n: Float64) {
        MacroAssembler::Move_XMMRegister_usize(this as *mut MacroAssembler, dst, n.get_bits());
    }

    #[inline]
    pub unsafe fn Move_Handle_HeapObject(this: *mut Self, dst: Register, obj: Handle<HeapObject>) {
        if Self::TryLoadRoot(this, dst, obj) {
            return;
        }
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            this as *mut MacroAssembler,
            dst,
            obj,
            RelocInfo::FULL_EMBEDDED_OBJECT,
        );
    }

    #[inline]
    pub unsafe fn MoveTagged(this: *mut Self, dst: Register, obj: Handle<HeapObject>) {
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            this as *mut MacroAssembler,
            dst,
            obj,
            RelocInfo::COMPRESSED_EMBEDDED_OBJECT,
        );
    }

    #[inline]
    pub unsafe fn Move_isize(this: *mut Self, dst: Register, p: isize) {
        MacroAssembler::Move_Register_isize(this as *mut MacroAssembler, dst, p);
    }

    #[inline]
    pub unsafe fn LoadInt32(this: *mut Self, dst: Register, src: Operand) {
        Assembler::movl_Register_Operand(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn StoreInt32(this: *mut Self, dst: Operand, src: Register) {
        Assembler::movl_Operand_Register(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn LoadFloat32(this: *mut Self, dst: XMMRegister, src: Operand) {
        SharedMacroAssemblerBase::Movss_XMMRegister_Operand(this as *mut SharedMacroAssemblerBase, dst, src);
        MacroAssembler::Cvtss2sd_XMMRegister(this as *mut MacroAssembler, dst, dst);
    }

    #[inline]
    pub unsafe fn StoreFloat32(this: *mut Self, dst: Operand, src: XMMRegister) {
        MacroAssembler::Cvtsd2ss_XMMRegister(this as *mut MacroAssembler, kScratchDoubleReg, src);
        SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            dst,
            kScratchDoubleReg,
        );
    }

    #[inline]
    pub unsafe fn LoadFloat64(this: *mut Self, dst: XMMRegister, src: Operand) {
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(this as *mut SharedMacroAssemblerBase, dst, src);
    }

    #[inline]
    pub unsafe fn StoreFloat64(this: *mut Self, dst: Operand, src: XMMRegister) {
        SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(this as *mut SharedMacroAssemblerBase, dst, src);
    }

    #[inline]
    pub unsafe fn LoadUnalignedFloat32(this: *mut Self, dst: XMMRegister, base: Register, index: Register) {
        Self::LoadFloat32(this, dst, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
            *v_1
        });
    }

    #[inline]
    pub unsafe fn LoadUnalignedFloat32AndReverseByteOrder(
        this: *mut Self,
        dst: XMMRegister,
        base: Register,
        index: Register,
    ) {
        Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
            *v_1
        });
        Assembler::bswapl(this as *mut Assembler, kScratchRegister);
        SharedMacroAssemblerBase::Movd_XMMRegister_Register(
            this as *mut SharedMacroAssemblerBase,
            dst,
            kScratchRegister,
        );
        MacroAssembler::Cvtss2sd_XMMRegister(this as *mut MacroAssembler, dst, dst);
    }

    #[inline]
    pub unsafe fn StoreUnalignedFloat32(this: *mut Self, base: Register, index: Register, src: XMMRegister) {
        Self::StoreFloat32(
            this,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
                *v_1
            },
            src,
        );
    }

    #[inline]
    pub unsafe fn ReverseByteOrderAndStoreUnalignedFloat32(
        this: *mut Self,
        base: Register,
        index: Register,
        src: XMMRegister,
    ) {
        MacroAssembler::Cvtsd2ss_XMMRegister(this as *mut MacroAssembler, kScratchDoubleReg, src);
        SharedMacroAssemblerBase::Movd_Register_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchRegister,
            kScratchDoubleReg,
        );
        Assembler::bswapl(this as *mut Assembler, kScratchRegister);
        Assembler::movl_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
                *v_1
            },
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn LoadUnalignedFloat64(this: *mut Self, dst: XMMRegister, base: Register, index: Register) {
        Self::LoadFloat64(this, dst, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
            *v_1
        });
    }

    #[inline]
    pub unsafe fn LoadUnalignedFloat64AndReverseByteOrder(
        this: *mut Self,
        dst: XMMRegister,
        base: Register,
        index: Register,
    ) {
        Assembler::movq_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
            *v_1
        });
        Assembler::bswapq(this as *mut Assembler, kScratchRegister);
        MacroAssembler::Movq_XMMRegister(this as *mut MacroAssembler, dst, kScratchRegister);
    }

    #[inline]
    pub unsafe fn StoreUnalignedFloat64(this: *mut Self, base: Register, index: Register, src: XMMRegister) {
        Self::StoreFloat64(
            this,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
                *v_1
            },
            src,
        );
    }

    #[inline]
    pub unsafe fn ReverseByteOrderAndStoreUnalignedFloat64(
        this: *mut Self,
        base: Register,
        index: Register,
        src: XMMRegister,
    ) {
        MacroAssembler::Movq(this as *mut MacroAssembler, kScratchRegister, src);
        Assembler::bswapq(this as *mut Assembler, kScratchRegister);
        Assembler::movq_Operand_Register(
            this as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, base, index, times_1, 0);
                *v_1
            },
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn SignExtend32To64Bits(this: *mut Self, dst: Register, src: Register) {
        Assembler::movsxlq_Register(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn NegateInt32(this: *mut Self, val: Register) { Assembler::negl_Register(this as *mut Assembler, val); }

    #[inline]
    pub unsafe fn ToUint8Clamped(
        this: *mut Self,
        result: Register,
        value: XMMRegister,
        min: *mut Label,
        max: *mut Label,
        done: *mut Label,
    ) {
        Self::Move_XMMRegister_f64(this, kScratchDoubleReg, 0.0);
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            value,
        );
        // Set to 0 if NaN.
        Assembler::j_Label_ptr(this as *mut Assembler, parity_even, min, Label::kFar);
        Assembler::j_Label_ptr(this as *mut Assembler, above_equal, min, Label::kFar);
        Self::Move_XMMRegister_f64(this, kScratchDoubleReg, 255.0);
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            value,
            kScratchDoubleReg,
        );
        Assembler::j_Label_ptr(this as *mut Assembler, above_equal, max, Label::kFar);
        // if value in [0, 255], then round up to the nearest.
        SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            value,
            kRoundToNearest,
        );
        Self::TruncateDoubleToInt32(this, result, kScratchDoubleReg);
        Assembler::jmp_Label_ptr(this as *mut Assembler, done, Label::kFar);
    }

    #[inline]
    pub unsafe fn DeoptIfBufferNotValid_CheckTypedArrayValid(
        this: *mut Self,
        array: Register,
        scratch: Register,
        mode: TypedArrayAccessMode,
        node: *mut CheckTypedArrayValid,
    ) {
        // A detached buffer leads to megamorphic feedback, so we won't have a deopt
        // loop if we deopt here.
        Self::LoadTaggedField(this, scratch, FieldOperand(array, offset_of!(JSArrayBufferView, buffer_) as i32));
        Self::LoadTaggedField(this, scratch, FieldOperand(scratch, offset_of!(JSArrayBuffer, bit_field_) as i32));
        Assembler::testl_Register_Immediate(
            this as *mut Assembler,
            scratch,
            Immediate::new(JSArrayBuffer::NotValidMask(mode) as i32),
        );
        Self::EmitEagerDeoptIf_CheckTypedArrayValid(this, not_zero, deoptimize_reason::kArrayBufferWasDetached, node);
    }

    #[inline]
    pub unsafe fn LoadByte(this: *mut Self, dst: Register, src: Operand) {
        Assembler::movzxbl_Register_Operand(this as *mut Assembler, dst, src);
    }

    #[inline]
    pub unsafe fn IsCallableAndNotUndetectable(this: *mut Self, map: Register, scratch: Register) -> Condition {
        Assembler::movb_Register_Operand(
            this as *mut Assembler,
            scratch,
            FieldOperand(map, offset_of!(Map, bit_field_) as i32),
        );
        Assembler::andl_Register_Immediate(
            this as *mut Assembler,
            scratch,
            Immediate::new(
                BitField_bool_1_1_u8::base_kMask_66d35 as i32 | BitField_bool_0_1_u8::base_kMask_b9260 as i32,
            ),
        );
        Assembler::cmpl_Register_Immediate(
            this as *mut Assembler,
            scratch,
            Immediate::new(BitField_bool_0_1_u8::base_kMask_b9260 as i32),
        );
        kEqual
    }

    #[inline]
    pub unsafe fn IsNotCallableNorUndetactable(this: *mut Self, map: Register, scratch: Register) -> Condition {
        Assembler::testb_Immediate(
            this as *mut Assembler,
            FieldOperand(map, offset_of!(Map, bit_field_) as i32),
            Immediate::new(
                BitField_bool_1_1_u8::base_kMask_66d35 as i32 | BitField_bool_0_1_u8::base_kMask_b9260 as i32,
            ),
        );
        kEqual
    }

    #[inline]
    pub unsafe fn LoadInstanceType(this: *mut Self, instance_type: Register, heap_object: Register) {
        MacroAssembler::LoadMap(this as *mut MacroAssembler, instance_type, heap_object);
        Assembler::movzxwl_Register_Operand(
            this as *mut Assembler,
            instance_type,
            FieldOperand(instance_type, offset_of!(Map, instance_type_) as i32),
        );
    }

    #[inline]
    pub unsafe fn JumpIfObjectType(
        this: *mut Self,
        heap_object: Register,
        type_: InstanceType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::IsObjectType(this as *mut MacroAssembler, heap_object, type_, kScratchRegister);
        Self::JumpIf(this, kEqual, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotObjectType(
        this: *mut Self,
        heap_object: Register,
        type_: InstanceType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::IsObjectType(this as *mut MacroAssembler, heap_object, type_, kScratchRegister);
        Self::JumpIf(this, kNotEqual, target, distance);
    }

    #[inline]
    pub unsafe fn AssertObjectType(this: *mut Self, heap_object: Register, type_: InstanceType, reason: AbortReason) {
        MacroAssembler::IsObjectType(this as *mut MacroAssembler, heap_object, type_, kScratchRegister);
    }

    #[inline]
    pub unsafe fn BranchOnObjectType(
        this: *mut Self,
        heap_object: Register,
        type_: InstanceType,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::IsObjectType(this as *mut MacroAssembler, heap_object, type_, kScratchRegister);
        Self::Branch_Label_ptr(
            this,
            kEqual,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn JumpIfObjectTypeNotInRange(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::IsObjectTypeInRange(
            this as *mut MacroAssembler,
            heap_object,
            lower_limit,
            higher_limit,
            kScratchRegister,
        );
        Self::JumpIf(this, kUnsignedGreaterThan, target, distance);
    }

    #[inline]
    pub unsafe fn AssertObjectTypeInRange(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        reason: AbortReason,
    ) {
        MacroAssembler::IsObjectTypeInRange(
            this as *mut MacroAssembler,
            heap_object,
            lower_limit,
            higher_limit,
            kScratchRegister,
        );
    }

    #[inline]
    pub unsafe fn BranchOnObjectTypeInRange(
        this: *mut Self,
        heap_object: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::IsObjectTypeInRange(
            this as *mut MacroAssembler,
            heap_object,
            lower_limit,
            higher_limit,
            kScratchRegister,
        );
        Self::Branch_Label_ptr(
            this,
            kUnsignedLessThanEqual,
            if_true,
            true_distance,
            fallthrough_when_true,
            if_false,
            false_distance,
            fallthrough_when_false,
        );
    }

    #[inline]
    pub unsafe fn JumpIfJSAnyIsNotPrimitive(
        this: *mut Self,
        heap_object: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::JumpIfJSAnyIsNotPrimitive(
            this as *mut MacroAssembler,
            heap_object,
            kScratchRegister,
            target,
            distance,
            kUnsignedGreaterThanEqual,
        );
    }

    #[inline]
    pub unsafe fn JumpIfObjectNotInRange(
        this: *mut Self,
        heap_object: Register,
        lower_limit: u32,
        higher_limit: u32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        // Only allowed for comparisons against RORoots.
        MacroAssembler::CompareRange(this as *mut MacroAssembler, heap_object, lower_limit, higher_limit);
        Self::JumpIf(this, kUnsignedGreaterThan, target, distance);
    }

    #[inline]
    pub unsafe fn AssertObjectInRange(
        this: *mut Self,
        heap_object: Register,
        lower_limit: u32,
        higher_limit: u32,
        reason: AbortReason,
    ) {
        // Only allowed for comparisons against RORoots.
        MacroAssembler::CompareRange(this as *mut MacroAssembler, heap_object, lower_limit, higher_limit);
    }

    #[inline]
    pub unsafe fn CompareMapWithRoot(this: *mut Self, object: Register, index: RootIndex, scratch: Register) {
        if MacroAssemblerBase::CanBeImmediate(index) {
            Assembler::cmp_tagged_Operand_Immediate(
                this as *mut Assembler,
                FieldOperand(object, offset_of!(HeapObject, map_) as i32),
                Immediate::new(MacroAssemblerBase::ReadOnlyRootPtr(this as *mut MacroAssemblerBase, index) as i32),
            );
            return;
        }
        MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, object);
        MacroAssembler::CompareRoot_Register(this as *mut MacroAssembler, scratch, index, comparison_mode::kDefault);
    }

    #[inline]
    pub unsafe fn CompareInstanceType(this: *mut Self, map: Register, instance_type: InstanceType) {
        MacroAssembler::CmpInstanceType(this as *mut MacroAssembler, map, instance_type);
    }

    #[inline]
    pub unsafe fn CompareInstanceTypeRange(
        this: *mut Self,
        map: Register,
        instance_type_out: Register,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> Condition {
        MacroAssembler::CmpInstanceTypeRange(
            this as *mut MacroAssembler,
            map,
            instance_type_out,
            lower_limit,
            higher_limit,
        );
        kUnsignedLessThanEqual
    }

    #[inline]
    pub unsafe fn CompareFloat64AndJumpIf(
        this: *mut Self,
        src1: XMMRegister,
        src2: XMMRegister,
        cond: Condition,
        target: *mut Label,
        nan_failed: *mut Label,
        distance: Label_Distance,
    ) {
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, src1, src2);
        // Ucomisd sets these flags accordingly:
        //   UNORDERED(one of the operands is a NaN): ZF,PF,CF := 111;
        //   GREATER_THAN: ZF,PF,CF := 000;
        //   LESS_THAN: ZF,PF,CF := 001;
        //   EQUAL: ZF,PF,CF := 100;
        // Since ZF can be set by NaN or EQUAL, we check for NaN first.
        Self::JumpIf(this, ConditionForNaN(), nan_failed, Label::kFar);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareFloat64AndBranch(
        this: *mut Self,
        src1: XMMRegister,
        src2: XMMRegister,
        cond: Condition,
        if_true: *mut BasicBlock,
        if_false: *mut BasicBlock,
        next_block: *mut BasicBlock,
        nan_failed: *mut BasicBlock,
    ) {
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, src1, src2);
        Self::JumpIf(this, ConditionForNaN(), BasicBlock::label(nan_failed), Label::kFar);
        Self::Branch(this, cond, if_true, if_false, next_block);
    }

    #[inline]
    pub unsafe fn PrepareCallCFunction(this: *mut Self, num_reg_arguments: i32, num_double_registers: i32) {
        MacroAssembler::PrepareCallCFunction(
            this as *mut MacroAssembler,
            num_reg_arguments.wrapping_add(num_double_registers),
        );
    }

    #[inline]
    pub unsafe fn CallSelf(this: *mut Self) {
        MacroAssembler::Call_Label_ptr(
            this as *mut MacroAssembler,
            MaglevCodeGenState::entry_label(Self::code_gen_state(this)),
        );
    }

    #[inline]
    pub unsafe fn Jump(this: *mut Self, target: *mut Label, distance: Label_Distance) {
        // Any eager deopts should go through JumpIf to enable us to support the
        // `--deopt-every-n-times` stress mode. See EmitEagerDeoptStress.
        Assembler::jmp_Label_ptr(this as *mut Assembler, target, distance);
    }

    #[inline]
    pub unsafe fn JumpToDeopt(this: *mut Self, target: *mut Label) {
        Assembler::jmp_Label_ptr(this as *mut Assembler, target, Label::kFar);
    }

    #[inline]
    pub unsafe fn EmitEagerDeoptStress(this: *mut Self, target: *mut Label) {
        if (*v8_flags.p()).deopt_every_n_times.to_i32() <= 0 {
            return;
        }
        let counter = ExternalReference::Create_IsolateFieldId(isolate_field_id::kStressDeoptCount);
        let mut fallthrough = Label::new();
        // pushfq / popfq to avoid modifying flags.
        Assembler::pushfq(this as *mut Assembler);
        Assembler::decl_Operand(
            this as *mut Assembler,
            MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
                this as *mut MacroAssembler,
                counter,
                kScratchRegister,
            ),
        );
        Self::JumpIf(this, not_zero, &raw mut fallthrough, Label::kNear);
        AssemblerBase::RecordComment(
            this as *mut AssemblerBase,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"--deopt-every-n-times hit, jump to eager deopt".as_ptr(),
                __size_: 46,
                _of: std::marker::PhantomData,
            },
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47706.p() }),
        );
        // mov and jmp do not modify flags.
        Assembler::popfq(this as *mut Assembler);
        Assembler::movl_Operand_Immediate(
            this as *mut Assembler,
            MacroAssembler::ExternalReferenceAsOperand_ExternalReference(
                this as *mut MacroAssembler,
                counter,
                kScratchRegister,
            ),
            Immediate::new((*v8_flags.p()).deopt_every_n_times.value()),
        );
        Self::JumpToDeopt(this, target);
        Assembler::bind(this as *mut Assembler, &raw mut fallthrough);
        Assembler::popfq(this as *mut Assembler);
    }

    #[inline]
    pub unsafe fn JumpIf(this: *mut Self, cond: Condition, target: *mut Label, distance: Label_Distance) {
        // The least common denominator of all eager deopts is that they eventually
        // (should) bottom out in `JumpIf`. We use the opportunity here to trigger
        // extra eager deoptimizations with the `--deopt-every-n-times` stress mode.
        // Since `IsDeoptLabel` is slow we duplicate the test for the flag here.
        if (*v8_flags.p()).deopt_every_n_times.to_i32() > 0 {
            if Self::IsDeoptLabel(this, target) {
                Self::EmitEagerDeoptStress(this, target);
            }
        }
        Assembler::j_Label_ptr(this as *mut Assembler, cond, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfRoot(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_equal: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::JumpIfRoot(this as *mut MacroAssembler, with, index, if_equal, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotRoot(
        this: *mut Self,
        with: Register,
        index: RootIndex,
        if_not_equal: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::JumpIfNotRoot(this as *mut MacroAssembler, with, index, if_not_equal, distance);
    }

    #[inline]
    pub unsafe fn JumpIfSmi(this: *mut Self, src: Register, on_smi: *mut Label, distance: Label_Distance) {
        MacroAssembler::JumpIfSmi(this as *mut MacroAssembler, src, on_smi, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotSmi(this: *mut Self, src: Register, on_not_smi: *mut Label, distance: Label_Distance) {
        MacroAssembler::JumpIfNotSmi_Register(this as *mut MacroAssembler, src, on_not_smi, distance);
    }

    #[inline]
    pub unsafe fn JumpIfByte(
        this: *mut Self,
        cc: Condition,
        value: Register,
        byte: i32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmpb(this as *mut MacroAssembler, value, byte);
        Assembler::j_Label_ptr(this as *mut Assembler, cc, target, distance);
    }

    #[inline]
    pub unsafe fn Float64SilenceNan(this: *mut Self, value: XMMRegister) {
        MacroAssembler::CanonicalizeNaN(this as *mut MacroAssembler, value);
    }

    #[inline]
    pub unsafe fn Float64ExtractHighWord32(this: *mut Self, dst: Register, src: XMMRegister) {
        SharedMacroAssembler_MacroAssembler::Pextrd(this as *mut SharedMacroAssembler_MacroAssembler, dst, src, 1);
    }

    #[inline]
    pub unsafe fn JumpIfUndefinedNan_XMMRegister(
        this: *mut Self,
        mut value: XMMRegister,
        mut scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        // TODO(leszeks): Right now this only accepts Zone-allocated target labels.
        // This works because all callsites are jumping to either a deopt, deferred
        // code, or a basic block. If we ever need to jump to an on-stack label, we
        // have to add support for it here change the caller to pass a ZoneLabelRef.
        let mut is_undefined = ZoneLabelRef::UnsafeFromLabelPointer(target);
        let mut is_not_undefined = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, value, value);
        Self::JumpIf(
            this,
            ConditionForNaN(),
            Self::MakeDeferredCode_Lambda_97d5(
                this,
                &mut MaglevAssembler_JumpIfUndefinedNan_Lambda { _empty: 0 },
                &raw mut value,
                &raw mut scratch,
                &raw mut is_undefined,
                &raw mut is_not_undefined,
            ),
            Label::kFar,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut is_not_undefined));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_JumpIfUndefinedNan_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_JumpIfUndefinedNan_Lambda {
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
        SharedMacroAssembler_MacroAssembler::Pextrd(
            masm as *mut SharedMacroAssembler_MacroAssembler,
            scratch,
            value,
            1,
        );
        MaglevAssembler::CompareInt32AndJumpIf(
            masm,
            scratch,
            kUndefinedNanUpper32 as i32,
            kEqual,
            ZoneLabelRef::op_deref(&raw mut is_undefined),
            Label::kFar,
        );
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut is_not_undefined), Label::kFar);
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn JumpIfUndefinedNan(this: *mut Self, operand: Operand, target: *mut Label, distance: Label_Distance) {
        Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor(v_1, operand, kDoubleSize / 2);
            *v_1
        });
        Self::CompareInt32AndJumpIf(this, kScratchRegister, kUndefinedNanUpper32 as i32, kEqual, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotUndefinedNan(
        this: *mut Self,
        value: XMMRegister,
        scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Self::JumpIfNotNan(this, value, target, distance);
        SharedMacroAssembler_MacroAssembler::Pextrd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            scratch,
            value,
            1,
        );
        Self::CompareInt32AndJumpIf(this, scratch, kUndefinedNanUpper32 as i32, kNotEqual, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfHoleNan_XMMRegister(
        this: *mut Self,
        mut value: XMMRegister,
        mut scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        // TODO(leszeks): Right now this only accepts Zone-allocated target labels.
        // This works because all callsites are jumping to either a deopt, deferred
        // code, or a basic block. If we ever need to jump to an on-stack label, we
        // have to add support for it here change the caller to pass a ZoneLabelRef.
        let mut is_hole = ZoneLabelRef::UnsafeFromLabelPointer(target);
        let mut is_not_hole = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, value, value);
        Self::JumpIf(
            this,
            ConditionForNaN(),
            Self::MakeDeferredCode_Lambda_062a(
                this,
                &mut MaglevAssembler_JumpIfHoleNan_Lambda { _empty: 0 },
                &raw mut value,
                &raw mut scratch,
                &raw mut is_hole,
                &raw mut is_not_hole,
            ),
            Label::kFar,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut is_not_hole));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_JumpIfHoleNan_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_JumpIfHoleNan_Lambda {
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
        SharedMacroAssembler_MacroAssembler::Pextrd(
            masm as *mut SharedMacroAssembler_MacroAssembler,
            scratch,
            value,
            1,
        );
        MaglevAssembler::CompareInt32AndJumpIf(
            masm,
            scratch,
            kHoleNanUpper32 as i32,
            kEqual,
            ZoneLabelRef::op_deref(&raw mut is_hole),
            Label::kFar,
        );
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut is_not_hole), Label::kFar);
    }
}

impl MaglevAssembler {
    #[inline]
    pub unsafe fn JumpIfHoleNan(this: *mut Self, operand: Operand, target: *mut Label, distance: Label_Distance) {
        Assembler::movl_Register_Operand(this as *mut Assembler, kScratchRegister, {
            rt::local!(v_1, Operand);
            Operand::ctor(v_1, operand, kDoubleSize / 2);
            *v_1
        });
        Self::CompareInt32AndJumpIf(this, kScratchRegister, kHoleNanUpper32 as i32, kEqual, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotHoleNan(
        this: *mut Self,
        value: XMMRegister,
        scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Self::JumpIfNotNan(this, value, target, distance);
        SharedMacroAssembler_MacroAssembler::Pextrd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            scratch,
            value,
            1,
        );
        Self::CompareInt32AndJumpIf(this, scratch, kHoleNanUpper32 as i32, kNotEqual, target, distance);
    }

    #[inline]
    pub unsafe fn JumpIfNotNan(this: *mut Self, value: XMMRegister, target: *mut Label, distance: Label_Distance) {
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(this as *mut SharedMacroAssemblerBase, value, value);
        Self::JumpIf(this, NegateCondition(ConditionForNaN()), target, distance);
    }

    #[inline]
    pub unsafe fn LoadBitsFromWord32(this: *mut Self, dst: Register, src: Register, width: i32, shift: i32) {
        if dst.base.op_ne(src.base) {
            Self::Move_Register(this, dst, src);
        }
        if shift != 0 {
            Assembler::shrl_Register(this as *mut Assembler, dst, Immediate::new(shift));
        }
        if shift.wrapping_add(width) < 32 {
            Assembler::andl_Register_Immediate(
                this as *mut Assembler,
                dst,
                Immediate::new(1i32.wrapping_shl(width as u32).wrapping_sub(1)),
            );
        }
    }

    #[inline]
    pub unsafe fn CompareInt32AndJumpIf_Register(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmpl_Register_Register(this as *mut Assembler, r1, r2);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareIntPtrAndJumpIf_Register(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmpq_Register_Register(this as *mut Assembler, r1, r2);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareInt32AndJumpIf(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmp(this as *mut MacroAssembler, r1, value);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareIntPtrAndJumpIf(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmpq(this as *mut MacroAssembler, r1, value);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareInt32AndBranch_Label_ptr(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::Cmp(this as *mut MacroAssembler, r1, value);
        Self::Branch_Label_ptr(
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
    pub unsafe fn CompareInt32AndBranch_Register_Register_Condition_Label_ptr_Distance_(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        Assembler::cmpl_Register_Register(this as *mut Assembler, r1, r2);
        Self::Branch_Label_ptr(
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
    pub unsafe fn CompareIntPtrAndBranch_Label_ptr(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        if_true: *mut Label,
        true_distance: Label_Distance,
        fallthrough_when_true: bool,
        if_false: *mut Label,
        false_distance: Label_Distance,
        fallthrough_when_false: bool,
    ) {
        MacroAssembler::Cmpq(this as *mut MacroAssembler, r1, value);
        Self::Branch_Label_ptr(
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
    pub unsafe fn CompareInt32AndAssert_Register(
        this: *mut Self,
        r1: Register,
        r2: Register,
        cond: Condition,
        reason: AbortReason,
    ) {
        Assembler::cmpl_Register_Register(this as *mut Assembler, r1, r2);
    }

    #[inline]
    pub unsafe fn CompareInt32AndAssert(
        this: *mut Self,
        r1: Register,
        value: i32,
        cond: Condition,
        reason: AbortReason,
    ) {
        MacroAssembler::Cmp(this as *mut MacroAssembler, r1, value);
    }

    #[inline]
    pub unsafe fn CompareSmiAndJumpIf(
        this: *mut Self,
        r1: Register,
        value: Tagged_Smi,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmp_Tagged_Smi(this as *mut MacroAssembler, r1, value);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareSmiAndAssert(
        this: *mut Self,
        r1: Register,
        value: Tagged_Smi,
        cond: Condition,
        reason: AbortReason,
    ) {
        if !FlagValues::debug_code.to_bool() {
            return;
        }
        MacroAssembler::Cmp_Tagged_Smi(this as *mut MacroAssembler, r1, value);
    }

    #[inline]
    pub unsafe fn CompareByteAndJumpIf(
        this: *mut Self,
        left: Operand,
        right: i8,
        cond: Condition,
        scratch: Register,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmpb_Immediate(this as *mut Assembler, left, Immediate::new(right as i32));
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareTaggedAndJumpIf_Tagged_Smi(
        this: *mut Self,
        r1: Register,
        value: Tagged_Smi,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmp_Tagged_Smi(this as *mut MacroAssembler, r1, value);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareTaggedAndJumpIf_Handle_HeapObject(
        this: *mut Self,
        r1: Register,
        obj: Handle<HeapObject>,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        MacroAssembler::Cmp_Handle_Object(
            this as *mut MacroAssembler,
            r1,
            Handle::<Object>::new_T_172::<HeapObject>(obj),
        );
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareTaggedAndJumpIf(
        this: *mut Self,
        src1: Register,
        src2: Register,
        cond: Condition,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::cmp_tagged_Register_Register(this as *mut Assembler, src1, src2);
        Self::JumpIf(this, cond, target, distance);
    }

    #[inline]
    pub unsafe fn CompareDoubleAndJumpIfZeroOrNaN(
        this: *mut Self,
        operand: Operand,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        // Sets scratch register to 0.0.
        SharedMacroAssemblerBase::Xorpd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        // Sets ZF if equal to 0.0, -0.0 or NaN.
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            operand,
        );
        Self::JumpIf(this, kZero, target, distance);
    }

    #[inline]
    pub unsafe fn TestInt32AndJumpIfAnySet_Register(
        this: *mut Self,
        r1: Register,
        mask: i32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::testl_Register_Immediate(this as *mut Assembler, r1, Immediate::new(mask));
        Self::JumpIf(this, kNotZero, target, distance);
    }

    #[inline]
    pub unsafe fn TestInt32AndJumpIfAnySet(
        this: *mut Self,
        operand: Operand,
        mask: i32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::testl_Operand_Immediate(this as *mut Assembler, operand, Immediate::new(mask));
        Self::JumpIf(this, kNotZero, target, distance);
    }

    #[inline]
    pub unsafe fn TestUint8AndJumpIfAnySet(
        this: *mut Self,
        operand: Operand,
        mask: u8,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::testb_Immediate(this as *mut Assembler, operand, Immediate::new(mask as i32));
        Self::JumpIf(this, kNotZero, target, distance);
    }

    #[inline]
    pub unsafe fn TestInt32AndJumpIfAllClear_Register(
        this: *mut Self,
        r1: Register,
        mask: i32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::testl_Register_Immediate(this as *mut Assembler, r1, Immediate::new(mask));
        Self::JumpIf(this, kZero, target, distance);
    }

    #[inline]
    pub unsafe fn TestInt32AndJumpIfAllClear(
        this: *mut Self,
        operand: Operand,
        mask: i32,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::testl_Operand_Immediate(this as *mut Assembler, operand, Immediate::new(mask));
        Self::JumpIf(this, kZero, target, distance);
    }

    #[inline]
    pub unsafe fn TestUint8AndJumpIfAllClear(
        this: *mut Self,
        operand: Operand,
        mask: u8,
        target: *mut Label,
        distance: Label_Distance,
    ) {
        Assembler::testb_Immediate(this as *mut Assembler, operand, Immediate::new(mask as i32));
        Self::JumpIf(this, kZero, target, distance);
    }

    #[inline]
    pub unsafe fn LoadContextCellState(this: *mut Self, state: Register, cell: Register) {
        Assembler::movl_Register_Operand(
            this as *mut Assembler,
            state,
            FieldMemOperand(cell, offset_of!(ContextCell, state_) as i32),
        );
    }

    #[inline]
    pub unsafe fn LoadContextCellInt32Value(this: *mut Self, value: Register, cell: Register) {
        Self::AssertContextCellState(this, cell, ContextCell::kInt32, kEqual);
        Assembler::movl_Register_Operand(
            this as *mut Assembler,
            value,
            FieldMemOperand(cell, offset_of!(ContextCell, double_value_) as i32),
        );
    }

    #[inline]
    pub unsafe fn LoadContextCellFloat64Value(this: *mut Self, value: XMMRegister, cell: Register) {
        Self::AssertContextCellState(this, cell, ContextCell::kFloat64, kEqual);
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            value,
            FieldOperand(cell, offset_of!(ContextCell, double_value_) as i32),
        );
    }

    #[inline]
    pub unsafe fn LoadHeapNumberValue(this: *mut Self, result: XMMRegister, heap_number: Register) {
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            this as *mut SharedMacroAssemblerBase,
            result,
            FieldOperand(heap_number, offset_of!(HeapNumber, value_) as i32),
        );
    }

    #[inline]
    pub unsafe fn Int32ToDouble(this: *mut Self, result: XMMRegister, src: Register) {
        MacroAssembler::Cvtlsi2sd_Register(this as *mut MacroAssembler, result, src);
    }

    #[inline]
    pub unsafe fn Uint32ToDouble(this: *mut Self, result: XMMRegister, src: Register) {
        // TODO(leszeks): Cvtlui2sd does a manual movl to clear the top bits of the
        // input register. We could eliminate this movl by ensuring that word32
        // registers are always written with 32-bit ops and not 64-bit ones.
        MacroAssembler::Cvtlui2sd_Register(this as *mut MacroAssembler, result, src);
    }

    #[inline]
    pub unsafe fn IntPtrToDouble(this: *mut Self, result: XMMRegister, src: Register) {
        MacroAssembler::Cvtqsi2sd_Register(this as *mut MacroAssembler, result, src);
    }

    /// TODO(victorgomes): Import baseline Pop(T...) methods.
    #[inline]
    pub unsafe fn Pop(this: *mut Self, dst: Register) {
        MacroAssembler::Pop_Register(this as *mut MacroAssembler, dst);
    }

    #[inline]
    pub unsafe fn AssertStackSizeCorrect(this: *mut Self) {
        if FlagValues::slow_debug_code.to_bool() {
            Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, rbp);
            Assembler::subq_Register_Register(this as *mut Assembler, kScratchRegister, rsp);
            Assembler::cmpq_Register_Immediate(
                this as *mut Assembler,
                kScratchRegister,
                Immediate::new(
                    MaglevCodeGenState::stack_slots(Self::code_gen_state(this))
                        .wrapping_mul(kSystemPointerSize)
                        .wrapping_add(StandardFrameConstants::kFixedFrameSizeFromFp),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn FunctionEntryStackCheck(this: *mut Self, stack_check_offset: i32) -> Condition {
        let mut stack_cmp_reg = rsp;
        if stack_check_offset > kStackLimitSlackForDeoptimizationInBytes {
            stack_cmp_reg = kScratchRegister;
            Assembler::leaq_Register_Operand(this as *mut Assembler, stack_cmp_reg, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, stack_check_offset.wrapping_neg());
                *v_1
            });
        }
        Assembler::cmpq_Register_Operand(
            this as *mut Assembler,
            stack_cmp_reg,
            MacroAssembler::StackLimitAsOperand(this as *mut MacroAssembler, stack_limit_kind::kInterruptStackLimit),
        );
        kUnsignedGreaterThanEqual
    }

    #[inline]
    pub unsafe fn MoveRepr_Operand_Register(this: *mut Self, repr: MachineRepresentation, dst: Operand, src: Register) {
        match repr {
            machine_representation::kWord32 => {
                Assembler::movl_Operand_Register(this as *mut Assembler, dst, src);
            }
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned
            | machine_representation::kWord64 => {
                Assembler::movq_Operand_Register(this as *mut Assembler, dst, src);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn MoveRepr_Register_Operand(this: *mut Self, repr: MachineRepresentation, dst: Register, src: Operand) {
        match repr {
            machine_representation::kWord32 => {
                Assembler::movl_Register_Operand(this as *mut Assembler, dst, src);
            }
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned
            | machine_representation::kWord64 => {
                Assembler::movq_Register_Operand(this as *mut Assembler, dst, src);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn MoveRepr_Register_Register(
        this: *mut Self,
        repr: MachineRepresentation,
        dst: Register,
        src: Register,
    ) {
        match repr {
            machine_representation::kWord32 => {
                Assembler::movl_Register_Register(this as *mut Assembler, dst, src);
            }
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned
            | machine_representation::kWord64 => {
                Assembler::movq_Register_Register(this as *mut Assembler, dst, src);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    #[inline]
    pub unsafe fn MoveRepr_Operand_Operand(this: *mut Self, repr: MachineRepresentation, dst: Operand, src: Operand) {
        Self::MoveRepr_Register_Operand(this, repr, kScratchRegister, src);
        Self::MoveRepr_Operand_Register(this, repr, dst, kScratchRegister);
    }

    #[inline]
    pub unsafe fn MaybeEmitPlaceHolderForDeopt(this: *mut Self) {
        if FlagValues::cet_compatible.to_bool() {
            Assembler::Nop(this as *mut Assembler, Assembler::kIntraSegmentJmpInstrSize);
        }
    }
}

pub unsafe fn LoadNewAllocationTop(
    masm: *mut MaglevAssembler,
    new_top: Register,
    object: Register,
    size_in_bytes: i32,
) {
    Assembler::leaq_Register_Operand(masm as *mut Assembler, new_top, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, object, size_in_bytes);
        *v_1
    });
}

pub unsafe fn LoadNewAllocationTop_Register(
    masm: *mut MaglevAssembler,
    new_top: Register,
    object: Register,
    size_in_bytes: Register,
) {
    MaglevAssembler::Move_Register(masm, new_top, object);
    Assembler::addq_Register_Register(masm as *mut Assembler, new_top, size_in_bytes);
}

pub unsafe fn AllocateRaw_i32(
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
    if FlagValues::single_generation.to_bool() {
        alloc_type = allocation_type::kOld;
    }
    let top = SpaceAllocationTopAddress(alloc_type);
    let limit = SpaceAllocationLimitAddress(alloc_type);
    let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
    let new_top = kScratchRegister;
    // Check if there is enough space.
    MaglevAssembler::Move_Register_Operand(
        masm,
        object,
        MacroAssembler::ExternalReferenceAsOperand(masm as *mut MacroAssembler, top),
    );
    LoadNewAllocationTop(masm, new_top, object, size_in_bytes);
    Assembler::cmpq_Register_Operand(
        masm as *mut Assembler,
        new_top,
        MacroAssembler::ExternalReferenceAsOperand(masm as *mut MacroAssembler, limit),
    );
    // Otherwise call runtime.
    MaglevAssembler::JumpToDeferredIf_fn_ref_5b0e(
        masm,
        kUnsignedGreaterThanEqual,
        Some(AllocateSlow_i32_plain),
        &raw mut register_snapshot,
        &raw mut object,
        &mut AllocateBuiltin(alloc_type),
        &raw mut size_in_bytes,
        &raw mut done,
    );
    // Store new top and tag object.
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        MacroAssembler::ExternalReferenceAsOperand(masm as *mut MacroAssembler, top),
        new_top,
    );
    Assembler::addq_Register_Immediate(masm as *mut Assembler, object, Immediate::new(kHeapObjectTag));
    Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
}

pub unsafe fn AllocateRaw_Register(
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
    if FlagValues::single_generation.to_bool() {
        alloc_type = allocation_type::kOld;
    }
    let top = SpaceAllocationTopAddress(alloc_type);
    let limit = SpaceAllocationLimitAddress(alloc_type);
    let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
    let new_top = kScratchRegister;
    // Check if there is enough space.
    MaglevAssembler::Move_Register_Operand(
        masm,
        object,
        MacroAssembler::ExternalReferenceAsOperand(masm as *mut MacroAssembler, top),
    );
    LoadNewAllocationTop_Register(masm, new_top, object, size_in_bytes);
    Assembler::cmpq_Register_Operand(
        masm as *mut Assembler,
        new_top,
        MacroAssembler::ExternalReferenceAsOperand(masm as *mut MacroAssembler, limit),
    );
    // Otherwise call runtime.
    MaglevAssembler::JumpToDeferredIf_fn_ref_2ee0(
        masm,
        kUnsignedGreaterThanEqual,
        Some(AllocateSlow_Register_plain),
        &raw mut register_snapshot,
        &raw mut object,
        &mut AllocateBuiltin(alloc_type),
        &raw mut size_in_bytes,
        &raw mut done,
    );
    // Store new top and tag object.
    Assembler::movq_Operand_Register(
        masm as *mut Assembler,
        MacroAssembler::ExternalReferenceAsOperand(masm as *mut MacroAssembler, top),
        new_top,
    );
    Assembler::addq_Register_Immediate(masm as *mut Assembler, object, Immediate::new(kHeapObjectTag));
    Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
}

impl MaglevAssembler {
    pub unsafe fn Allocate(
        this: *mut Self,
        register_snapshot: RegisterSnapshot,
        object: Register,
        size_in_bytes: i32,
        alloc_type: AllocationType,
        alignment: AllocationAlignment,
    ) {
        AllocateRaw_i32(
            this,
            (*(this as *mut MacroAssemblerBase)).isolate_,
            register_snapshot,
            object,
            size_in_bytes,
            alloc_type,
            alignment,
        );
    }

    pub unsafe fn Allocate_Register(
        this: *mut Self,
        register_snapshot: RegisterSnapshot,
        object: Register,
        size_in_bytes: Register,
        alloc_type: AllocationType,
        alignment: AllocationAlignment,
    ) {
        AllocateRaw_Register(
            this,
            (*(this as *mut MacroAssemblerBase)).isolate_,
            register_snapshot,
            object,
            size_in_bytes,
            alloc_type,
            alignment,
        );
    }

    pub unsafe fn LoadSingleCharacterString_Register(
        this: *mut Self,
        result: Register,
        char_code: Register,
        scratch: Register,
    ) {
        if FlagValues::debug_code.to_bool() {
            Assembler::cmpq_Register_Immediate(
                this as *mut Assembler,
                char_code,
                Immediate::new(String_::kMaxOneByteCharCode),
            );
        }
        Assembler::movq_Register_Operand(this as *mut Assembler, result, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(
                v_1,
                kRootRegister,
                char_code,
                times_system_pointer_size,
                MacroAssemblerBase::RootRegisterOffsetForRootIndex(root_index::kFirstSingleCharacterString),
            );
            *v_1
        });
    }

    /// Warning: Input {char_code} will be scratched.
    pub unsafe fn StringFromCharCode(
        this: *mut Self,
        mut register_snapshot: RegisterSnapshot,
        char_code_fits_one_byte: *mut Label,
        mut result: Register,
        mut char_code: Register,
        mut scratch: Register,
        mask_mode: MaglevAssembler_CharCodeMaskMode,
    ) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        if mask_mode == maglev_assembler_char_code_mask_mode::kMustApplyMask {
            Assembler::andl_Register_Immediate(this as *mut Assembler, char_code, Immediate::new(0xFFFF));
        }
        Assembler::cmpl_Register_Immediate(
            this as *mut Assembler,
            char_code,
            Immediate::new(String_::kMaxOneByteCharCode),
        );
        Self::JumpToDeferredIf_Lambda_697a(
            this,
            above,
            &mut MaglevAssembler_StringFromCharCode_Lambda { _empty: 0 },
            &raw mut register_snapshot,
            &raw mut done,
            &raw mut result,
            &raw mut char_code,
            &raw mut scratch,
        );
        if !char_code_fits_one_byte.is_null() {
            Assembler::bind(this as *mut Assembler, char_code_fits_one_byte);
        }
        Self::LoadSingleCharacterString_Register(this, result, char_code, scratch);
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_StringFromCharCode_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_StringFromCharCode_Lambda {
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
        if char_code.base.op_eq(result.base) {
            // This is guaranteed to be true since we've already checked
            // char_code != scratch.
            MaglevAssembler::Move_Register(masm, scratch, char_code);
            char_code = scratch;
        }
        RegListBase::<Register>::set(&raw mut register_snapshot.live_registers, char_code);
        MaglevAssembler::AllocateTwoByteString(masm, register_snapshot, result, 1);
        Assembler::movw(
            masm as *mut Assembler,
            FieldOperand(result, SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString()),
            char_code,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler {
    /// Warning: Input registers {string} and {index} will be scratched.
    /// {result} is allowed to alias with one the other 3 input registers.
    /// {result} is an int32.
    pub unsafe fn StringCharCodeOrCodePointAt(
        this: *mut Self,
        mut mode: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        register_snapshot: *mut RegisterSnapshot,
        mut result: Register,
        mut string: Register,
        mut index: Register,
        scratch1: Register,
        scratch2: Register,
        result_fits_one_byte: *mut Label,
    ) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        let mut seq_string = Label::new();
        let mut cons_string = Label::new();
        let mut sliced_string = Label::new();
        let deferred_runtime_call = Self::MakeDeferredCode_Lambda_Mode_ref_9697(
            this,
            &mut MaglevAssembler_StringCharCodeOrCodePointAt_Lambda { _empty: 0 },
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
        if FlagValues::debug_code.to_bool() {
            // Check if {string} is a string.
            MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch1, string);
            MacroAssembler::CmpInstanceTypeRange(
                this as *mut MacroAssembler,
                scratch1,
                scratch1,
                instance_types::FIRST_STRING_TYPE,
                LAST_STRING_TYPE,
            );
            MacroAssembler::Check(this as *mut MacroAssembler, below_equal, abort_reason::kUnexpectedValue);
            Assembler::movl_Register_Operand(
                this as *mut Assembler,
                scratch1,
                FieldOperand(string, offset_of!(String_, length_) as i32),
            );
            Assembler::cmpl_Register_Register(this as *mut Assembler, index, scratch1);
            MacroAssembler::Check(this as *mut MacroAssembler, below, abort_reason::kUnexpectedValue);
        }
        let map = scratch1;
        Self::LoadMapForCompare(this, map, string);
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound.
        Self::CompareInt32AndJumpIf(
            this,
            map,
            kUniqueMapRangeOfStringType::kSeqString.second as i32,
            kUnsignedLessThanEqual,
            &raw mut seq_string,
            Label::kNear,
        );
        Self::CompareInt32AndJumpIf(
            this,
            map,
            kUniqueMapRangeOfStringType::kExternalString.second as i32,
            kUnsignedLessThanEqual,
            deferred_runtime_call,
            Label::kFar,
        );
        // TODO(victorgomes): Add fast path for external strings.

        Self::CompareInt32AndJumpIf(
            this,
            map,
            kUniqueMapRangeOfStringType::kConsString.second as i32,
            kUnsignedLessThanEqual,
            &raw mut cons_string,
            Label::kNear,
        );
        Self::CompareInt32AndJumpIf(
            this,
            map,
            kUniqueMapRangeOfStringType::kSlicedString.second as i32,
            kUnsignedLessThanEqual,
            &raw mut sliced_string,
            Label::kNear,
        );
        // No need to check for thin strings, they're the last string map.
        // Fallthrough to thin string.
        // Is a thin string.
        Self::LoadTaggedField_Register(this, string, string, offset_of!(ThinString, actual_) as i32);
        Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut loop_, Label::kNear);
        Assembler::bind(this as *mut Assembler, &raw mut sliced_string);
        let offset = scratch1;
        Self::LoadAndUntagTaggedSignedField(this, offset, string, offset_of!(SlicedString, offset_) as i32);
        Self::LoadTaggedField_Register(this, string, string, offset_of!(SlicedString, parent_) as i32);
        Assembler::addl_Register_Register(this as *mut Assembler, index, offset);
        Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut loop_, Label::kNear);
        Assembler::bind(this as *mut Assembler, &raw mut cons_string);
        MacroAssembler::CompareRoot(
            this as *mut MacroAssembler,
            FieldOperand(string, offset_of!(ConsString, second_) as i32),
            root_index::kempty_string,
        );
        Assembler::j_Label_ptr(this as *mut Assembler, not_equal, deferred_runtime_call, Label::kFar);
        Self::LoadTaggedField_Register(this, string, string, offset_of!(ConsString, first_) as i32);
        Assembler::jmp_Label_ptr(this as *mut Assembler, &raw mut loop_, Label::kNear); // Try again with first string.
        Assembler::bind(this as *mut Assembler, &raw mut seq_string);
        let mut two_byte_string = Label::new();
        if kTwoByteStringMapBit == 0 {
            Self::TestInt32AndJumpIfAllClear_Register(
                this,
                map,
                kStringMapEncodingMask as i32,
                &raw mut two_byte_string,
                Label::kNear,
            );
        } else {
            Self::TestInt32AndJumpIfAnySet_Register(
                this,
                map,
                kStringMapEncodingMask as i32,
                &raw mut two_byte_string,
                Label::kNear,
            );
        }
        // The result of one-byte string will be the same for both modes
        // (CharCodeAt/CodePointAt), since it cannot be the first half of a
        // surrogate pair.
        Self::SeqOneByteStringCharCodeAt(this, result, string, index);
        Assembler::jmp_Label_ptr(this as *mut Assembler, result_fits_one_byte, Label::kFar);
        Assembler::bind(this as *mut Assembler, &raw mut two_byte_string);
        if mode == BuiltinStringPrototypeCharCodeOrCodePointAt::kCharCodeAt {
            Assembler::movzxwl_Register_Operand(
                this as *mut Assembler,
                result,
                FieldOperand_Register(string, index, times_2, SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString()),
            );
        } else {
            let mut string_backup = string;
            if result.base.op_eq(string.base) {
                string_backup = scratch2;
                Assembler::movq_Register_Register(this as *mut Assembler, string_backup, string);
            }
            Assembler::movzxwl_Register_Operand(
                this as *mut Assembler,
                result,
                FieldOperand_Register(string, index, times_2, SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString()),
            );
            let first_code_point = scratch1;
            Assembler::movl_Register_Register(this as *mut Assembler, first_code_point, result);
            Assembler::andl_Register_Immediate(this as *mut Assembler, first_code_point, Immediate::new(0xfc00));
            Assembler::cmpl_Register_Immediate(this as *mut Assembler, first_code_point, Immediate::new(0xd800));
            Assembler::j_Label_ptr(
                this as *mut Assembler,
                not_equal,
                ZoneLabelRef::op_deref(&raw mut done),
                Label::kFar,
            );
            let length = scratch1;
            Self::StringLength(this, length, string_backup);
            Assembler::incl_Register(this as *mut Assembler, index);
            Assembler::cmpl_Register_Register(this as *mut Assembler, index, length);
            Assembler::j_Label_ptr(
                this as *mut Assembler,
                greater_equal,
                ZoneLabelRef::op_deref(&raw mut done),
                Label::kFar,
            );
            let second_code_point = scratch1;
            Assembler::movzxwl_Register_Operand(
                this as *mut Assembler,
                second_code_point,
                FieldOperand_Register(
                    string_backup,
                    index,
                    times_2,
                    SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString(),
                ),
            );
            Assembler::movl_Register_Register(this as *mut Assembler, scratch2, second_code_point);
            Assembler::andl_Register_Immediate(this as *mut Assembler, scratch2, Immediate::new(0xfc00));
            Assembler::cmpl_Register_Immediate(this as *mut Assembler, scratch2, Immediate::new(0xdc00));
            Assembler::j_Label_ptr(
                this as *mut Assembler,
                not_equal,
                ZoneLabelRef::op_deref(&raw mut done),
                Label::kFar,
            );
            let surrogate_offset: i32 = 0x10000 - (0xd800 << 10) - 0xdc00;
            Assembler::addl_Register_Immediate(
                this as *mut Assembler,
                second_code_point,
                Immediate::new(surrogate_offset),
            );
            Assembler::shll_Register(this as *mut Assembler, result, Immediate::new(10));
            Assembler::addl_Register_Register(this as *mut Assembler, result, second_code_point);
        }
        // Fallthrough.
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
        if FlagValues::debug_code.to_bool() {
            // We make sure that the user of this macro is not relying in string and
            // index to not be clobbered.
            if result.base.op_ne(string.base) {
                Assembler::movl_Register_Immediate(this as *mut Assembler, string, Immediate::new(-559038737));
            }
            if result.base.op_ne(index.base) {
                Assembler::movl_Register_Immediate(this as *mut Assembler, index, Immediate::new(-559038737));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_StringCharCodeOrCodePointAt_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_StringCharCodeOrCodePointAt_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        mode: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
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
        p1: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        p2: RegisterSnapshot,
        p3: usize,
        p4: u8,
        p5: u8,
        p6: u8,
    ) {
        Self::__invoke(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4), rt::same_bytes(p5), rt::same_bytes(p6))
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<
        unsafe fn(
            *mut MaglevAssembler,
            BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
            RegisterSnapshot,
            usize,
            u8,
            u8,
            u8,
        ),
    > {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mode: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
        register_snapshot: RegisterSnapshot,
        mut done: ZoneLabelRef,
        result: Register,
        string: Register,
        index: Register,
    ) {
        {
            let mut save_register_state = SaveRegisterStateForCall::new(masm, register_snapshot);
            let _save_register_state = rt::guard(&raw mut save_register_state);
            MaglevAssembler::Push_Register(masm, string);
            MacroAssembler::SmiTag(masm as *mut MacroAssembler, index);
            MaglevAssembler::Push_Register(masm, index);
            MaglevAssembler::Move_Handle_HeapObject(
                masm,
                kContextRegister,
                Handle::<HeapObject>::new_T_172::<NativeContext>(NativeContextRef::object(
                    &MaglevAssembler::native_context(masm),
                )),
            );
            // This call does not throw nor can deopt.
            if mode == BuiltinStringPrototypeCharCodeOrCodePointAt::kCodePointAt {
                MaglevAssembler::CallRuntime(masm, Runtime::kStringCodePointAt);
            } else {
                MaglevAssembler::CallRuntime(masm, Runtime::kStringCharCodeAt);
            }
            SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
            MacroAssembler::SmiUntag(masm as *mut MacroAssembler, kReturnRegister0);
            MaglevAssembler::Move_Register(masm, result, kReturnRegister0);
        }
        Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler {
    pub unsafe fn SeqOneByteStringCharCodeAt(this: *mut Self, result: Register, string: Register, index: Register) {
        if FlagValues::debug_code.to_bool() {
            rt::local!(scope, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(scope, this);
            let _scope = rt::guard(scope);
            let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(scope);
            // Check if {string} is a string.
            MacroAssembler::LoadMap(this as *mut MacroAssembler, scratch, string);
            Self::CompareInstanceTypeRange(this, scratch, scratch, instance_types::FIRST_STRING_TYPE, LAST_STRING_TYPE);
            MacroAssembler::Check(this as *mut MacroAssembler, kUnsignedLessThanEqual, abort_reason::kUnexpectedValue);
            // Check if {string} is a sequential one-byte string.
            Self::AndInt32(this, scratch, kStringRepresentationAndEncodingMask as i32);
            Self::CompareInt32AndAssert(
                this,
                scratch,
                kSeqOneByteStringTag as i32,
                kEqual,
                abort_reason::kUnexpectedValue,
            );
            Self::LoadInt32(this, scratch, FieldMemOperand(string, offset_of!(String_, length_) as i32));
            Self::CompareInt32AndAssert_Register(
                this,
                index,
                scratch,
                kUnsignedLessThan,
                abort_reason::kUnexpectedValue,
            );
        }
        Assembler::movzxbl_Register_Operand(
            this as *mut Assembler,
            result,
            FieldOperand_Register(string, index, times_1, SeqOneByteString::OffsetOfDataStart_SeqOneByteString()),
        );
    }

    pub unsafe fn CountLeadingZerosInt32(this: *mut Self, dst: Register, src: Register) {
        MacroAssembler::Lzcntl_Register(this as *mut MacroAssembler, dst, src);
    }

    pub unsafe fn TruncateDoubleToInt32(this: *mut Self, mut dst: Register, mut src: XMMRegister) {
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(this);
        MacroAssembler::Cvttsd2siq_XMMRegister(this as *mut MacroAssembler, dst, src);
        // Check whether the Cvt overflowed.
        Assembler::cmpq_Register_Immediate(this as *mut Assembler, dst, Immediate::new(1));
        Self::JumpToDeferredIf_Lambda_14ae(
            this,
            overflow,
            &mut MaglevAssembler_TruncateDoubleToInt32_Lambda { _empty: 0 },
            &raw mut src,
            &raw mut dst,
            &raw mut done,
        );
        Assembler::bind(this as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
        // Zero extend the converted value to complete the truncation.
        Assembler::movl_Register_Register(this as *mut Assembler, dst, dst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevAssembler_TruncateDoubleToInt32_Lambda {
    pub _empty: u8,
}

impl MaglevAssembler_TruncateDoubleToInt32_Lambda {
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
        let kScratchSize = kDoubleSize;
        MacroAssembler::AllocateStackSpace(masm as *mut MacroAssembler, kScratchSize);
        SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
            masm as *mut SharedMacroAssemblerBase,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            src,
        );
        MaglevAssembler::CallBuiltin(masm, builtin::DoubleToI);
        // DoubleToI sets the result on the stack, pop the result off the stack.
        // Avoid using `pop` to not mix implicit and explicit rsp updates.
        Assembler::movl_Register_Operand(masm as *mut Assembler, dst, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kScratchSize));
        Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl MaglevAssembler {
    pub unsafe fn TryTruncateDoubleToInt32(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        // Truncating conversion of the input float64 value to an int32.
        SharedMacroAssemblerBase::Cvttpd2dq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            src,
        );
        // Convert that int32 value back to float64.
        SharedMacroAssemblerBase::Cvtdq2pd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        // Check that the result of the float64->int32->float64 is equal to the input
        // (i.e. that the conversion didn't truncate).
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            src,
        );
        Self::JumpIf(this, parity_even, fail, Label::kFar);
        Self::JumpIf(this, not_equal, fail, Label::kFar);
        // Move to general purpose register.
        MacroAssembler::Cvttsd2si_XMMRegister(this as *mut MacroAssembler, dst, src);
        // Check if {input} is -0.
        let mut check_done = Label::new();
        MacroAssembler::Cmp(this as *mut MacroAssembler, dst, 0);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut check_done, Label::kFar);
        // In case of 0, we need to check the high bits for the IEEE -0 pattern.
        let high_word32_of_input = kScratchRegister;
        SharedMacroAssembler_MacroAssembler::Pextrd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            high_word32_of_input,
            src,
            1,
        );
        MacroAssembler::Cmp(this as *mut MacroAssembler, high_word32_of_input, 0);
        Self::JumpIf(this, negative, fail, Label::kFar);
        Assembler::bind(this as *mut Assembler, &raw mut check_done);
    }

    pub unsafe fn TryTruncateDoubleToUint32(this: *mut Self, dst: Register, src: XMMRegister, fail: *mut Label) {
        let converted_back = kScratchDoubleReg;
        // Convert the input float64 value to int64.
        MacroAssembler::Cvttsd2siq_XMMRegister(this as *mut MacroAssembler, dst, src);
        // Truncate and zero extend to uint32.
        Assembler::movl_Register_Register(this as *mut Assembler, dst, dst);
        // Convert that value back to float64.
        MacroAssembler::Cvtqsi2sd_Register(this as *mut MacroAssembler, converted_back, dst);
        // Check that the result of the float64->uint32->float64 is equal to the input
        // (i.e. that the conversion didn't truncate.
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            src,
            converted_back,
        );
        Self::JumpIf(this, parity_even, fail, Label::kFar);
        Self::JumpIf(this, not_equal, fail, Label::kFar);
        // Check if {input} is -0.
        let mut check_done = Label::new();
        MacroAssembler::Cmp(this as *mut MacroAssembler, dst, 0);
        Assembler::j_Label_ptr(this as *mut Assembler, not_zero, &raw mut check_done, Label::kFar);
        // In case of 0, we need to check the high bits for the IEEE -0 pattern.
        let high_word32_of_input = kScratchRegister;
        SharedMacroAssembler_MacroAssembler::Pextrd(
            this as *mut SharedMacroAssembler_MacroAssembler,
            high_word32_of_input,
            src,
            1,
        );
        MacroAssembler::Cmp(this as *mut MacroAssembler, high_word32_of_input, 0);
        Self::JumpIf(this, negative, fail, Label::kFar);
        Assembler::bind(this as *mut Assembler, &raw mut check_done);
    }

    pub unsafe fn TryChangeFloat64ToIndex(
        this: *mut Self,
        result: Register,
        value: XMMRegister,
        success: *mut Label,
        fail: *mut Label,
    ) {
        // Truncating conversion of the input float64 value to an int32.
        SharedMacroAssemblerBase::Cvttpd2dq_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            value,
        );
        // Convert that int32 value back to float64.
        SharedMacroAssemblerBase::Cvtdq2pd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            kScratchDoubleReg,
            kScratchDoubleReg,
        );
        // Check that the result of the float64->int32->float64 is equal to
        // the input (i.e. that the conversion didn't truncate).
        SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
            this as *mut SharedMacroAssemblerBase,
            value,
            kScratchDoubleReg,
        );
        Self::JumpIf(this, parity_even, fail, Label::kFar);
        Self::JumpIf(this, kNotEqual, fail, Label::kFar);
        // Move to general purpose register.
        MacroAssembler::Cvttsd2si_XMMRegister(this as *mut MacroAssembler, result, value);
        Self::Jump(this, success, Label::kFar);
    }

    pub unsafe fn OSRPrologue(this: *mut Self, graph: *mut Graph) {
        rt::check!(!Graph::has_recursive_calls(graph), V8_Fatal, c"!graph->has_recursive_calls()");
        let source_frame_size = Graph::min_maglev_stackslots_for_unoptimized_frame_size(graph);
        Assembler::movq_Register_Register(this as *mut Assembler, kScratchRegister, rbp);
        Assembler::subq_Register_Register(this as *mut Assembler, kScratchRegister, rsp);
        Assembler::cmpq_Register_Immediate(
            this as *mut Assembler,
            kScratchRegister,
            Immediate::new(
                (source_frame_size as i32)
                    .wrapping_mul(kSystemPointerSize)
                    .wrapping_add(StandardFrameConstants::kFixedFrameSizeFromFp),
            ),
        );
        MacroAssembler::SbxCheck(this as *mut MacroAssembler, equal, abort_reason::kOsrUnexpectedStackSize);
        let target_frame_size = Graph::tagged_stack_slots(graph).wrapping_add(Graph::untagged_stack_slots(graph));
        let _cmp = CmpLEImpl_u32_u32(source_frame_size, target_frame_size);
        rt::check!(_cmp, V8_Fatal, c"source_frame_size <= target_frame_size");
        if source_frame_size < target_frame_size {
            Self::Move(this, kScratchRegister, 0);
            let additional_tagged: u32 = if source_frame_size < Graph::tagged_stack_slots(graph) {
                Graph::tagged_stack_slots(graph).wrapping_sub(source_frame_size)
            } else {
                0
            };
            for _ in 0..additional_tagged as usize {
                Assembler::pushq_Register(this as *mut Assembler, kScratchRegister);
            }
            let size_so_far = source_frame_size.wrapping_add(additional_tagged);
            let _cmp = CmpLEImpl_u32_u32(size_so_far, target_frame_size);
            rt::check!(_cmp, V8_Fatal, c"size_so_far <= target_frame_size");
            if size_so_far < target_frame_size {
                Assembler::subq_Register_Immediate(
                    this as *mut Assembler,
                    rsp,
                    Immediate::new(
                        target_frame_size.wrapping_sub(size_so_far).wrapping_mul(kSystemPointerSize as u32) as i32
                    ),
                );
            }
        }
    }

    pub unsafe fn Prologue(this: *mut Self, graph: *mut Graph) {
        MacroAssembler::CodeEntry(this as *mut MacroAssembler);
        if FlagValues::debug_code.to_bool() {
            MacroAssembler::AssertNotDeoptimized(this as *mut MacroAssembler, rbx);
        }
        if Graph::has_recursive_calls(graph) {
            Self::BindJumpTarget(this, MaglevCodeGenState::entry_label(Self::code_gen_state(this)));
        }
        MacroAssembler::EnterFrame(this as *mut MacroAssembler, StackFrame::MAGLEV);
        // Save arguments in frame.
        // TODO(leszeks): Consider eliding this frame if we don't make any calls
        // that could clobber these registers.
        Self::Push_Register(this, kContextRegister);
        Self::Push_Register(this, kJSFunctionRegister); // Callee's JS function.
        Self::Push_Register(this, kJavaScriptCallArgCountRegister); // Actual argument count.
        // Initialize stack slots.
        if Graph::tagged_stack_slots(graph) > 0 {
            // TODO(leszeks): Consider filling with xmm + movdqa instead.
            Self::Move(this, rax, 0);
            // Magic value. Experimentally, an unroll size of 8 doesn't seem any
            // worse than fully unrolled pushes.
            let kLoopUnrollSize: i32 = 8;
            let tagged_slots = Graph::tagged_stack_slots(graph) as i32;
            if tagged_slots < 2i32.wrapping_mul(kLoopUnrollSize) {
                // If the frame is small enough, just unroll the frame fill
                // completely.
                for _ in 0..tagged_slots {
                    Assembler::pushq_Register(this as *mut Assembler, rax);
                }
            } else {
                // Extract the first few slots to round to the unroll size.
                let first_slots = tagged_slots % kLoopUnrollSize;
                for _ in 0..first_slots {
                    Assembler::pushq_Register(this as *mut Assembler, rax);
                }
                Self::Move(this, rbx, tagged_slots / kLoopUnrollSize);
                // We enter the loop unconditionally, so make sure we need to loop at
                // least once.
                let mut loop_ = Label::new();
                Assembler::bind(this as *mut Assembler, &raw mut loop_);
                for _ in 0..kLoopUnrollSize {
                    Assembler::pushq_Register(this as *mut Assembler, rax);
                }
                Assembler::decl_Register(this as *mut Assembler, rbx);
                Assembler::j_Label_ptr(this as *mut Assembler, greater, &raw mut loop_, Label::kFar);
            }
        }
        if Graph::untagged_stack_slots(graph) > 0 {
            // Extend rsp by the size of the remaining untagged part of the frame,
            // no need to initialise these.
            Assembler::subq_Register_Immediate(
                this as *mut Assembler,
                rsp,
                Immediate::new((Graph::untagged_stack_slots(graph) as i32).wrapping_mul(kSystemPointerSize)),
            );
        }
    }

    pub unsafe fn MaybeEmitDeoptBuiltinsCall(
        this: *mut Self,
        eager_deopt_count: usize,
        eager_deopt_entry: *mut Label,
        lazy_deopt_count: usize,
        lazy_deopt_entry: *mut Label,
    ) {
    }

    pub unsafe fn Move_ExternalReference_i32(this: *mut Self, dst: ExternalReference, imm: i32) {
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, this);
        let _temps = rt::guard(temps);
        let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
        Assembler::movq_Operand_Immediate(
            this as *mut Assembler,
            MacroAssembler::ExternalReferenceAsOperand_ExternalReference(this as *mut MacroAssembler, dst, scratch),
            Immediate::new(imm),
        );
    }
}
