// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/x64/maglev-ir-x64.cc

use crate::instance_types;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::bit_field::{BitField_DisposableStackState_0_1, base_kShift_185f4};
use crate::src::codegen::cpu_features::{CpuFeatures, SAHF};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{AllocateDescriptor, StaticCallInterfaceDescriptor};
use crate::src::codegen::label::Label;
use crate::src::codegen::macro_assembler::{AllowExternalCallThatCantCauseGC, set_isolate_data_slots};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, SharedMacroAssembler_MacroAssembler,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Immediate, Operand, above, above_equal, below, below_equal, equal, greater, greater_equal, kEqual,
    kNotEqual, kRoundDown, kRoundToNearest, kRoundToZero, kRoundUp, less, less_equal, negative, not_equal, not_zero,
    overflow, parity_even, zero,
};
use crate::src::codegen::x64::macro_assembler_x64::{FieldOperand, MacroAssembler};
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kContextRegister, kReturnRegister0, kScratchDoubleReg, kScratchRegister, r8, r9, rax, rbp,
    rcx, rdx, rsp, xmm0, xmm1,
};
use crate::src::common::globals::{kDoubleSize, kMinInt, kSystemPointerSize};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::ExternalArrayElementSize;
use crate::src::compiler::heap_refs::{NameRef, NativeContextRef};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::{
    MaglevAssembler, MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope, SaveRegisterStateForCall,
    ZoneLabelRef, maglev_assembler_char_code_mask_mode,
};
use crate::src::maglev::maglev_code_gen_state::{
    ToDoubleRegister, ToDoubleRegister_ValueLocation_ref, ToRegister, ToRegister_ValueLocation_ref,
};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_processor::ProcessingState;
use crate::src::maglev::maglev_ir::{
    ArgumentsLength, BuiltinStringFromCharCode, ChangeFloat64ToHoleyFloat64, CheckFloat64SameValue,
    CheckJSDataViewBounds, CheckedIntPtrToInt32, CheckedObjectToIndex, DefineAsFixed, DefineAsRegister,
    DefineSameAsFirst, Float64Abs, Float64Add, Float64BinaryNode, Float64BinaryNodeWithCall_Float64Exponentiate_5,
    Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min,
    Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64Sqrt, Float64Subtract,
    Float64ToSilencedFloat64, InlinedAllocation, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BinaryNode,
    Int32BinaryWithOverflowNode, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Constant,
    Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32Unary, Int32UnaryWithOverflowNode, LoadDictionaryField,
    LoadTypedArrayLength, Node, NodeBase, ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RestLength,
    Return, UnsafeFloat64ToHoleyFloat64, UseAndClobberRegister, UseAny, UseFixed, UseFixed_XMMRegister, UseRegister,
    float64_round_kind, maglev_kRightIndex_2cc28, maglev_kRightIndex_64f41,
};
use crate::src::maglev::x64::maglev_assembler_x64::MaglevAssembler_TemporaryRegisterScope;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKindToShiftSize;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, kEntryKeyIndex};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::property_kind;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String_};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::runtime::runtime::Runtime;
use crate::src::utils::boxed_float::Float64;
use rt::offset_of;

impl InlinedAllocation {
    // ---
    // Nodes
    // ---

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::AllocationBlockInput(this));
        if Self::offset(this) == 0 {
            DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
        } else {
            DefineAsRegister(&raw mut (*this).base.base.base.base.base);
        }
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        if Self::offset(this) != 0 {
            Assembler::leaq_Register_Operand(
                masm as *mut Assembler,
                ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base)),
                {
                    rt::local!(v_1, Operand);
                    Operand::ctor_Register_i32(v_1, ToRegister(Self::AllocationBlockInput(this)), Self::offset(this));
                    *v_1
                },
            );
        }
    }
}

impl ArgumentsLength {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        DefineAsRegister(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        Assembler::movq_Register_Operand(
            masm as *mut Assembler,
            ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base)),
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kArgCOffset);
                *v_1
            },
        );
        Assembler::decl_Register(
            masm as *mut Assembler,
            ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base)),
        ); // Remove receiver.
    }
}

impl RestLength {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) { DefineAsRegister(this as *mut Node); }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let length = ToRegister_ValueLocation_ref(Node::result(this as *mut Node));
        let mut done = Label::new();
        Assembler::movq_Register_Operand(masm as *mut Assembler, length, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kArgCOffset);
            *v_1
        });
        Assembler::subl_Register_Immediate(
            masm as *mut Assembler,
            length,
            Immediate::new(Self::formal_parameter_count(this).wrapping_add(1)),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, &raw mut done, Label::kNear);
        MaglevAssembler::Move(masm, length, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        MaglevAssembler::UncheckedSmiTagInt32(masm, length);
    }
}

impl LoadTypedArrayLength {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineAsRegister(this as *mut Node);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let object = ToRegister(Self::ValueInput(this));
        let result_register = ToRegister_ValueLocation_ref(Node::result(this as *mut Node));
        if FlagValues::debug_code.to_bool() {
            MacroAssembler::CmpObjectType(
                masm as *mut MacroAssembler,
                object,
                instance_types::JS_TYPED_ARRAY_TYPE,
                kScratchRegister,
            );
        }
        MaglevAssembler::LoadBoundedSizeFromObject(
            masm,
            result_register,
            object,
            offset_of!(JSArrayBufferView, raw_byte_length_) as i32,
        );
        let shift_size = ElementsKindToShiftSize((*this).elements_kind_);
        if shift_size > 0 {
            // TODO(leszeks): Merge this shift with the one in LoadBoundedSize.
            Assembler::shrq_Register(masm as *mut Assembler, result_register, Immediate::new(shift_size));
        }
    }
}

impl CheckJSDataViewBounds {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::IndexInput(this));
        let element_size = ExternalArrayElementSize((*this).element_type_);
        if element_size > 1 {
            UseAndClobberRegister(Self::ByteLengthInput(this));
        } else {
            UseRegister(Self::ByteLengthInput(this));
        }
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let index = ToRegister(Self::IndexInput(this));
        let byte_length = ToRegister(Self::ByteLengthInput(this));
        let element_size = ExternalArrayElementSize((*this).element_type_);
        if element_size > 1 {
            Assembler::subq_Register_Immediate(
                masm as *mut Assembler,
                byte_length,
                Immediate::new(element_size.wrapping_sub(1)),
            );
            MaglevAssembler::EmitEagerDeoptIf_CheckJSDataViewBounds(
                masm,
                negative,
                deoptimize_reason::kOutOfBounds,
                this,
            );
        }
        MaglevAssembler::SignExtend32To64Bits(masm, index, index);
        Assembler::cmpq_Register_Register(masm as *mut Assembler, index, byte_length);
        MaglevAssembler::EmitEagerDeoptIf_CheckJSDataViewBounds(
            masm,
            above_equal,
            deoptimize_reason::kOutOfBounds,
            this,
        );
    }
}

impl CheckedObjectToIndex {
    pub unsafe fn MaxCallStackArgs(this: *const Self) -> i32 { MacroAssembler::ArgumentStackSlotsForCFunctionCall(1) }
}

impl CheckedIntPtrToInt32 {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let input_reg = ToRegister(Self::ValueInput(this));
        // Copy input(32 bit signed) to scratch. Is input equal(64 bit) to scratch?
        Assembler::movsxlq_Register(masm as *mut Assembler, kScratchRegister, input_reg);
        Assembler::cmpq_Register_Register(masm as *mut Assembler, kScratchRegister, input_reg);
        MaglevAssembler::EmitEagerDeoptIf_CheckedIntPtrToInt32(masm, not_equal, deoptimize_reason::kNotInt32, this);
    }
}

impl CheckFloat64SameValue {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) { UseRegister(Self::ValueInput(this)); }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let fail = MaglevAssembler::GetDeoptLabel::<Self>(masm, this, Self::deoptimize_reason(this));
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
        let _temps = rt::guard(temps);
        let double_scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratchDouble(temps);
        let target = ToDoubleRegister(Self::ValueInput(this));
        if Float64::is_nan(&Self::value(this)) {
            MaglevAssembler::JumpIfNotNan(masm, target, fail, Label::kFar);
        } else {
            MaglevAssembler::Move_XMMRegister_Float64(masm, double_scratch, Self::value(this));
            MaglevAssembler::CompareFloat64AndJumpIf(masm, double_scratch, target, kNotEqual, fail, fail, Label::kFar);
            if Float64::get_scalar(&Self::value(this)) == 0.0 {
                // If value is +0.0 or -0.0.
                let scratch = MaglevAssembler_TemporaryRegisterScope::AcquireScratch(temps);
                Assembler::movq_Register_XMMRegister(masm as *mut Assembler, scratch, target);
                Assembler::testq_Register_Register(masm as *mut Assembler, scratch, scratch);
                MaglevAssembler::JumpIf(
                    masm,
                    if Self::value(this).get_bits() == 0 { kNotEqual } else { kEqual },
                    fail,
                    Label::kFar,
                );
            }
        }
    }
}

impl BuiltinStringFromCharCode {
    pub unsafe fn MaxCallStackArgs(this: *const Self) -> i32 {
        StaticCallInterfaceDescriptor::<AllocateDescriptor>::internal_GetStackParameterCount_311bc()
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        if NodeBase::Is::<{ NodeBase::opcode_of_Int32Constant }>(
            &raw const (*Self::CharCodeInput(this).node()).base.base,
        ) {
            UseAny(Self::CharCodeInput(this));
        } else {
            UseAndClobberRegister(Self::CharCodeInput(this));
            NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base.base, 1);
        }
        DefineAsRegister(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let result_string = ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base));
        let constant = NodeBase::TryCast::<Int32Constant, { NodeBase::opcode_of_Int32Constant }>(
            &raw mut (*Self::CharCodeInput(this).node()).base.base,
        );
        if !constant.is_null() {
            let char_code = (Int32Constant::value(constant) & 0xFFFF) as u32;
            if char_code <= String_::kMaxOneByteCharCode as u32 {
                MaglevAssembler::LoadSingleCharacterString(masm, result_string, char_code as i32);
            } else {
                MaglevAssembler::AllocateTwoByteString(
                    masm,
                    *NodeBase::register_snapshot(&raw const (*this).base.base.base.base.base.base),
                    result_string,
                    1,
                );
                Assembler::movw_Immediate(
                    masm as *mut Assembler,
                    FieldOperand(result_string, SeqTwoByteString::OffsetOfDataStart_SeqTwoByteString()),
                    Immediate::new(char_code as i32),
                );
            }
        } else {
            rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
            let _temps = rt::guard(temps);
            let scratch = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
                temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
            );
            let char_code = ToRegister(Self::CharCodeInput(this));
            MaglevAssembler::StringFromCharCode(
                masm,
                *NodeBase::register_snapshot(&raw const (*this).base.base.base.base.base.base),
                std::ptr::null_mut::<Label>(),
                result_string,
                char_code,
                scratch,
                maglev_assembler_char_code_mask_mode::kMustApplyMask,
            );
        }
    }
}

impl Int32Add {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 0>::LeftInput(this as *mut Int32BinaryNode<Self, 0>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 0>::RightInput(this as *mut Int32BinaryNode<Self, 0>));
        } else {
            UseRegister(Int32BinaryNode::<Self, 0>::RightInput(this as *mut Int32BinaryNode<Self, 0>));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 0>::LeftInput(this as *mut Int32BinaryNode<Self, 0>));
        if !InstructionOperand::IsRegister(
            Int32BinaryNode::<Self, 0>::RightInput(this as *mut Int32BinaryNode<Self, 0>).operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_2cc28,
            );
            Assembler::addl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryNode::<Self, 0>::RightInput(this as *mut Int32BinaryNode<Self, 0>));
            Assembler::addl_Register_Register(masm as *mut Assembler, left, right);
        }
    }
}

impl Int32Subtract {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 1>::LeftInput(this as *mut Int32BinaryNode<Self, 1>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 1>::RightInput(this as *mut Int32BinaryNode<Self, 1>));
        } else {
            UseRegister(Int32BinaryNode::<Self, 1>::RightInput(this as *mut Int32BinaryNode<Self, 1>));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 1>::LeftInput(this as *mut Int32BinaryNode<Self, 1>));
        if !InstructionOperand::IsRegister(
            Int32BinaryNode::<Self, 1>::RightInput(this as *mut Int32BinaryNode<Self, 1>).operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_2cc28,
            );
            Assembler::subl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryNode::<Self, 1>::RightInput(this as *mut Int32BinaryNode<Self, 1>));
            Assembler::subl_Register_Register(masm as *mut Assembler, left, right);
        }
    }
}

impl Int32Multiply {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 2>::LeftInput(this as *mut Int32BinaryNode<Self, 2>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 2>::RightInput(this as *mut Int32BinaryNode<Self, 2>));
            DefineAsRegister(&raw mut (*this).base.base.base.base.base.base);
        } else {
            UseRegister(Int32BinaryNode::<Self, 2>::RightInput(this as *mut Int32BinaryNode<Self, 2>));
            DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
        }
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 2>::LeftInput(this as *mut Int32BinaryNode<Self, 2>));
        let result = ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base.base));
        let mut right_const = NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        );
        if right_const.__Cr_to_bool_const_b2e93() {
            Assembler::imull_Register_Register_Immediate(
                masm as *mut Assembler,
                result,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryNode::<Self, 2>::RightInput(this as *mut Int32BinaryNode<Self, 2>));
            Assembler::imull_Register_Register(masm as *mut Assembler, left, right);
        }
    }
}

impl Int32MultiplyOverflownBits {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::LeftInput(this));
        // TODO(victorgomes): Ideally we would like to have UseFixedAndClobber(rax),
        // but we don't support that yet.
        if NodeBase::TryGetInt32ConstantInput(&raw mut (*this).base.base.base.base.base.base, Self::kRightIndex)
            .__Cr_to_bool_const_b2e93()
        {
            UseAny(Self::RightInput(this));
        } else {
            UseRegister(Self::RightInput(this));
        }
        DefineAsFixed(&raw mut (*this).base.base.base.base.base, rdx); // imull returns high bits in rdx.
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base, rax);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Self::LeftInput(this));
        let mut right_const =
            NodeBase::TryGetInt32ConstantInput(&raw mut (*this).base.base.base.base.base.base, Self::kRightIndex);
        if right_const.__Cr_to_bool_const_b2e93() {
            Assembler::movl_Register_Immediate(
                masm as *mut Assembler,
                rax,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            Assembler::movl_Register_Register(masm as *mut Assembler, rax, ToRegister(Self::RightInput(this)));
        }
        Assembler::imull_Register(masm as *mut Assembler, left);
    }
}

impl Int32Divide {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 3>::LeftInput(this as *mut Int32BinaryNode<Self, 3>));
        UseRegister(Int32BinaryNode::<Self, 3>::RightInput(this as *mut Int32BinaryNode<Self, 3>));
        DefineAsFixed(&raw mut (*this).base.base.base.base.base.base, rax);
        // rax,rdx are clobbered by idiv.
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rax);
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rdx);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 3>::LeftInput(this as *mut Int32BinaryNode<Self, 3>));
        let mut right = ToRegister(Int32BinaryNode::<Self, 3>::RightInput(this as *mut Int32BinaryNode<Self, 3>));
        let mut do_division = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
        // TODO(leszeks): peephole optimise division by a constant.

        Assembler::movl_Register_Register(masm as *mut Assembler, rax, left);
        Assembler::testl_Register_Register(masm as *mut Assembler, right, right);
        MaglevAssembler::JumpToDeferredIf_Lambda_1a00(
            masm,
            less_equal,
            &mut Int32Divide_GenerateCode_Lambda { _empty: 0 },
            &raw mut do_division,
            &raw mut done,
            &raw mut right,
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut do_division));
        Assembler::cdq(masm as *mut Assembler); // Sign extend eax into edx.
        Assembler::idivl_Register(masm as *mut Assembler, right);
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32Divide_GenerateCode_Lambda {
    pub _empty: u8,
}

impl Int32Divide_GenerateCode_Lambda {
    #[inline]
    pub unsafe fn __invoke(masm: *mut MaglevAssembler, do_division: ZoneLabelRef, done: ZoneLabelRef, right: Register) {
        Self::call(std::ptr::null::<Self>(), masm, do_division, done, right);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: usize, p2: usize, p3: u8) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut do_division: ZoneLabelRef,
        mut done: ZoneLabelRef,
        right: Register,
    ) {
        let mut right_is_neg = Label::new();
        // Truncated value of anything divided by 0 is 0.
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut right_is_neg, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        // Return -left if right = -1.
        // This avoids a hardware exception if left = INT32_MIN.
        // Int32Divide returns a truncated value and according to
        // ecma262#sec-toint32, the truncated value of INT32_MIN
        // is INT32_MIN.
        Assembler::bind(masm as *mut Assembler, &raw mut right_is_neg);
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, right, Immediate::new(-1));
        Assembler::j_Label_ptr(
            masm as *mut Assembler,
            not_equal,
            ZoneLabelRef::op_deref(&raw mut do_division),
            Label::kFar,
        );
        Assembler::negl_Register(masm as *mut Assembler, rax);
        Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}

impl Int32AddWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryWithOverflowNode::<Self, 0>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 0>,
        ));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_64f41,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryWithOverflowNode::<Self, 0>::RightInput(
                this as *mut Int32BinaryWithOverflowNode<Self, 0>,
            ));
        } else {
            UseRegister(Int32BinaryWithOverflowNode::<Self, 0>::RightInput(
                this as *mut Int32BinaryWithOverflowNode<Self, 0>,
            ));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryWithOverflowNode::<Self, 0>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 0>,
        ));
        if !InstructionOperand::IsRegister(
            Int32BinaryWithOverflowNode::<Self, 0>::RightInput(this as *mut Int32BinaryWithOverflowNode<Self, 0>)
                .operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_64f41,
            );
            Assembler::addl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryWithOverflowNode::<Self, 0>::RightInput(
                this as *mut Int32BinaryWithOverflowNode<Self, 0>,
            ));
            Assembler::addl_Register_Register(masm as *mut Assembler, left, right);
        }
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::EmitEagerDeoptIf_Int32AddWithOverflow(masm, overflow, deoptimize_reason::kOverflow, this);
    }
}

impl Int32SubtractWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryWithOverflowNode::<Self, 1>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 1>,
        ));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_64f41,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryWithOverflowNode::<Self, 1>::RightInput(
                this as *mut Int32BinaryWithOverflowNode<Self, 1>,
            ));
        } else {
            UseRegister(Int32BinaryWithOverflowNode::<Self, 1>::RightInput(
                this as *mut Int32BinaryWithOverflowNode<Self, 1>,
            ));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryWithOverflowNode::<Self, 1>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 1>,
        ));
        if !InstructionOperand::IsRegister(
            Int32BinaryWithOverflowNode::<Self, 1>::RightInput(this as *mut Int32BinaryWithOverflowNode<Self, 1>)
                .operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_64f41,
            );
            Assembler::subl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryWithOverflowNode::<Self, 1>::RightInput(
                this as *mut Int32BinaryWithOverflowNode<Self, 1>,
            ));
            Assembler::subl_Register_Register(masm as *mut Assembler, left, right);
        }
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::EmitEagerDeoptIf_Int32SubtractWithOverflow(masm, overflow, deoptimize_reason::kOverflow, this);
    }
}

impl Int32MultiplyWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryWithOverflowNode::<Self, 2>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 2>,
        ));
        UseRegister(Int32BinaryWithOverflowNode::<Self, 2>::RightInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 2>,
        ));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
        NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base.base.base, 1);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let result = ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base.base));
        let right = ToRegister(Int32BinaryWithOverflowNode::<Self, 2>::RightInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 2>,
        ));
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
        let _temps = rt::guard(temps);
        let saved_left = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        Assembler::movl_Register_Register(masm as *mut Assembler, saved_left, result);
        // TODO(leszeks): peephole optimise multiplication by a constant.
        Assembler::imull_Register_Register(masm as *mut Assembler, result, right);
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::EmitEagerDeoptIf_Int32MultiplyWithOverflow(masm, overflow, deoptimize_reason::kOverflow, this);
        // If the result is zero, check if either lhs or rhs is negative.
        let mut end = Label::new();
        MacroAssembler::Cmp(masm as *mut MacroAssembler, result, 0);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut end, Label::kFar);
        Assembler::orl_Register_Register(masm as *mut Assembler, saved_left, right);
        MacroAssembler::Cmp(masm as *mut MacroAssembler, saved_left, 0);
        // If one of them is negative, we must have a -0 result, which is non-int32,
        // so deopt.
        // TODO(leszeks): Consider splitting these deopts to have distinct deopt
        // reasons. Otherwise, the reason has to match the above.
        MaglevAssembler::EmitEagerDeoptIf_Int32MultiplyWithOverflow(masm, negative, deoptimize_reason::kOverflow, this);
        Assembler::bind(masm as *mut Assembler, &raw mut end);
    }
}

impl Int32ModulusWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryWithOverflowNode::<Self, 4>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 4>,
        ));
        UseAndClobberRegister(Int32BinaryWithOverflowNode::<Self, 4>::RightInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 4>,
        ));
        DefineAsFixed(&raw mut (*this).base.base.base.base.base.base, rdx);
        // rax,rdx are clobbered by div.
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rax);
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rdx);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // If AreAliased(lhs, rhs):
        //   deopt if lhs < 0  // Minus zero.
        //   0
        //
        // Otherwise, use the same algorithm as in MachineLoweringReducer:
        //   if rhs <= 0 then
        //     rhs = -rhs
        //     deopt if rhs == 0
        //   if lhs < 0 then
        //     let lhs_abs = -lhs in
        //     let res = lhs_abs % rhs in
        //     deopt if res == 0
        //     -res
        //   else
        //     let msk = rhs - 1 in
        //     if rhs & msk == 0 then
        //       lhs & msk
        //     else
        //       lhs % rhs

        let mut lhs = ToRegister(Int32BinaryWithOverflowNode::<Self, 4>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 4>,
        ));
        let mut rhs = ToRegister(Int32BinaryWithOverflowNode::<Self, 4>::RightInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 4>,
        ));
        if lhs.base.op_eq(rhs.base) {
            // For the modulus algorithm described above, lhs and rhs must not alias
            // each other.
            Assembler::testl_Register_Register(masm as *mut Assembler, lhs, lhs);
            // TODO(victorgomes): This ideally should be kMinusZero, but Maglev only
            // allows one deopt reason per IR.
            MaglevAssembler::EmitEagerDeoptIf_Int32ModulusWithOverflow(
                masm,
                negative,
                Int32ModulusWithOverflow_GenerateCode_deopt_reason,
                this,
            );
            MaglevAssembler::Move(
                masm,
                ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base.base)),
                0,
            );
            return;
        }
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
        let mut rhs_checked = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
        MacroAssembler::Cmp(masm as *mut MacroAssembler, rhs, 0);
        MaglevAssembler::JumpToDeferredIf_Lambda_d446(
            masm,
            less_equal,
            &mut Int32ModulusWithOverflow_GenerateCode_Lambda_495 { _empty: 0 },
            &raw mut rhs_checked,
            &raw mut rhs,
            &mut { this },
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut rhs_checked));
        MacroAssembler::Cmp(masm as *mut MacroAssembler, lhs, 0);
        MaglevAssembler::JumpToDeferredIf_Lambda_a54c(
            masm,
            less,
            &mut Int32ModulusWithOverflow_GenerateCode_Lambda_507 { _empty: 0 },
            &raw mut done,
            &raw mut lhs,
            &raw mut rhs,
            &mut { this },
        );
        let mut rhs_not_power_of_2 = Label::new();
        let mask = rax;
        Assembler::leal_Register_Operand(masm as *mut Assembler, mask, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rhs, -1);
            *v_1
        });
        Assembler::testl_Register_Register(masm as *mut Assembler, rhs, mask);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut rhs_not_power_of_2, Label::kNear);
        // {rhs} is power of 2.
        Assembler::andl_Register_Register(masm as *mut Assembler, mask, lhs);
        Assembler::movl_Register_Register(
            masm as *mut Assembler,
            ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base.base)),
            mask,
        );
        Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kNear);
        Assembler::bind(masm as *mut Assembler, &raw mut rhs_not_power_of_2);
        // `divl(divisor)` divides rdx:rax by the divisor and stores the
        // quotient in rax, the remainder in rdx.
        Assembler::movl_Register_Register(masm as *mut Assembler, rax, lhs);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rdx, rdx);
        Assembler::divl_Register(masm as *mut Assembler, rhs);
        // Result is implicitly written to rdx.
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

pub const Int32ModulusWithOverflow_GenerateCode_deopt_reason: DeoptimizeReason = deoptimize_reason::kDivisionByZero;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ModulusWithOverflow_GenerateCode_Lambda_495 {
    pub _empty: u8,
}

impl Int32ModulusWithOverflow_GenerateCode_Lambda_495 {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        rhs_checked: ZoneLabelRef,
        rhs: Register,
        node: *mut Int32ModulusWithOverflow,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, rhs_checked, rhs, node);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: usize, p2: u8, p3: *mut Int32ModulusWithOverflow) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut rhs_checked: ZoneLabelRef,
        rhs: Register,
        node: *mut Int32ModulusWithOverflow,
    ) {
        Assembler::negl_Register(masm as *mut Assembler, rhs);
        Assembler::j_Label_ptr(
            masm as *mut Assembler,
            not_zero,
            ZoneLabelRef::op_deref(&raw mut rhs_checked),
            Label::kFar,
        );
        MaglevAssembler::EmitEagerDeopt_Int32ModulusWithOverflow(
            masm,
            node,
            Int32ModulusWithOverflow_GenerateCode_deopt_reason,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ModulusWithOverflow_GenerateCode_Lambda_507 {
    pub _empty: u8,
}

impl Int32ModulusWithOverflow_GenerateCode_Lambda_507 {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        lhs: Register,
        rhs: Register,
        node: *mut Int32ModulusWithOverflow,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, lhs, rhs, node);
    }

    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: u8,
        p3: u8,
        p4: *mut Int32ModulusWithOverflow,
    ) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        lhs: Register,
        rhs: Register,
        node: *mut Int32ModulusWithOverflow,
    ) {
        // `divl(divisor)` divides rdx:rax by the divisor and stores the
        // quotient in rax, the remainder in rdx.
        Assembler::movl_Register_Register(masm as *mut Assembler, rax, lhs);
        Assembler::negl_Register(masm as *mut Assembler, rax);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rdx, rdx);
        Assembler::divl_Register(masm as *mut Assembler, rhs);
        Assembler::negl_Register(masm as *mut Assembler, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        // TODO(victorgomes): This ideally should be kMinusZero, but Maglev only
        // allows one deopt reason per IR.
        MaglevAssembler::EmitEagerDeopt_Int32ModulusWithOverflow(
            masm,
            node,
            Int32ModulusWithOverflow_GenerateCode_deopt_reason,
        );
    }
}

impl Int32DivideWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryWithOverflowNode::<Self, 3>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 3>,
        ));
        UseRegister(Int32BinaryWithOverflowNode::<Self, 3>::RightInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 3>,
        ));
        DefineAsFixed(&raw mut (*this).base.base.base.base.base.base, rax);
        // rax,rdx are clobbered by idiv.
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rax);
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rdx);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryWithOverflowNode::<Self, 3>::LeftInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 3>,
        ));
        let mut right = ToRegister(Int32BinaryWithOverflowNode::<Self, 3>::RightInput(
            this as *mut Int32BinaryWithOverflowNode<Self, 3>,
        ));
        Assembler::movl_Register_Register(masm as *mut Assembler, rax, left);
        // TODO(leszeks): peephole optimise division by a constant.

        // Sign extend eax into edx.
        Assembler::cdq(masm as *mut Assembler);
        // Pre-check for overflow, since idiv throws a division exception on overflow
        // rather than setting the overflow flag. Logic is identical to
        // REDUCE(WordBinopDeoptOnOverflow) in machine-lowering-reducer-inl.h

        // Check if {right} is positive (and not zero).
        MacroAssembler::Cmp(masm as *mut MacroAssembler, right, 0);
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
        MaglevAssembler::JumpToDeferredIf_Lambda_dce0(
            masm,
            less_equal,
            &mut Int32DivideWithOverflow_GenerateCode_Lambda { _empty: 0 },
            &raw mut done,
            &raw mut right,
            &mut { this },
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
        // Perform the actual integer division.
        Assembler::idivl_Register(masm as *mut Assembler, right);
        // Check that the remainder is zero.
        MacroAssembler::Cmp(masm as *mut MacroAssembler, rdx, 0);
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::EmitEagerDeoptIf_Int32DivideWithOverflow(masm, not_zero, deoptimize_reason::kNotInt32, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32DivideWithOverflow_GenerateCode_Lambda {
    pub _empty: u8,
}

impl Int32DivideWithOverflow_GenerateCode_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        right: Register,
        node: *mut Int32DivideWithOverflow,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, right, node);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: usize, p2: u8, p3: *mut Int32DivideWithOverflow) {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        right: Register,
        node: *mut Int32DivideWithOverflow,
    ) {
        // {right} is negative or zero.

        // Check if {right} is zero.
        // We've already done the compare and flags won't be cleared yet.
        // TODO(leszeks): Using kNotInt32 here, but kDivisionByZero would be
        // better. Right now all eager deopts in a node have to be the same --
        // we should allow a node to emit multiple eager deopts with different
        // reasons.
        MaglevAssembler::EmitEagerDeoptIf_Int32DivideWithOverflow(masm, equal, deoptimize_reason::kNotInt32, node);
        // Check if {left} is zero, as that would produce minus zero. Left is in
        // rax already.
        MacroAssembler::Cmp(masm as *mut MacroAssembler, rax, 0);
        // TODO(leszeks): Better DeoptimizeReason = kMinusZero.
        MaglevAssembler::EmitEagerDeoptIf_Int32DivideWithOverflow(masm, zero, deoptimize_reason::kNotInt32, node);
        // Check if {left} is kMinInt and {right} is -1, in which case we'd have
        // to return -kMinInt, which is not representable as Int32.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(kMinInt));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, right, Immediate::new(-1));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
        // TODO(leszeks): Better DeoptimizeReason = kOverflow, but
        // eager_deopt_info is already configured as kNotInt32.
        MaglevAssembler::EmitEagerDeopt_Int32DivideWithOverflow(masm, node, deoptimize_reason::kNotInt32);
    }
}

impl Int32BitwiseAnd {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 6>::LeftInput(this as *mut Int32BinaryNode<Self, 6>));
        if !InstructionOperand::IsRegister(
            Int32BinaryNode::<Self, 6>::RightInput(this as *mut Int32BinaryNode<Self, 6>).operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_2cc28,
            );
            Assembler::andl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryNode::<Self, 6>::RightInput(this as *mut Int32BinaryNode<Self, 6>));
            Assembler::andl_Register_Register(masm as *mut Assembler, left, right);
        }
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 6>::LeftInput(this as *mut Int32BinaryNode<Self, 6>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 6>::RightInput(this as *mut Int32BinaryNode<Self, 6>));
        } else {
            UseRegister(Int32BinaryNode::<Self, 6>::RightInput(this as *mut Int32BinaryNode<Self, 6>));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }
}

impl Int32BitwiseOr {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 7>::LeftInput(this as *mut Int32BinaryNode<Self, 7>));
        if !InstructionOperand::IsRegister(
            Int32BinaryNode::<Self, 7>::RightInput(this as *mut Int32BinaryNode<Self, 7>).operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_2cc28,
            );
            Assembler::orl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryNode::<Self, 7>::RightInput(this as *mut Int32BinaryNode<Self, 7>));
            Assembler::orl_Register_Register(masm as *mut Assembler, left, right);
        }
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 7>::LeftInput(this as *mut Int32BinaryNode<Self, 7>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 7>::RightInput(this as *mut Int32BinaryNode<Self, 7>));
        } else {
            UseRegister(Int32BinaryNode::<Self, 7>::RightInput(this as *mut Int32BinaryNode<Self, 7>));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }
}

impl Int32BitwiseXor {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 8>::LeftInput(this as *mut Int32BinaryNode<Self, 8>));
        if !InstructionOperand::IsRegister(
            Int32BinaryNode::<Self, 8>::RightInput(this as *mut Int32BinaryNode<Self, 8>).operand(),
        ) {
            let mut right_const = NodeBase::TryGetInt32ConstantInput(
                &raw mut (*this).base.base.base.base.base.base.base,
                maglev_kRightIndex_2cc28,
            );
            Assembler::xorl_Register_Immediate(
                masm as *mut Assembler,
                left,
                Immediate::new(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const)),
            );
        } else {
            let right = ToRegister(Int32BinaryNode::<Self, 8>::RightInput(this as *mut Int32BinaryNode<Self, 8>));
            Assembler::xorl_Register_Register(masm as *mut Assembler, left, right);
        }
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 8>::LeftInput(this as *mut Int32BinaryNode<Self, 8>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 8>::RightInput(this as *mut Int32BinaryNode<Self, 8>));
        } else {
            UseRegister(Int32BinaryNode::<Self, 8>::RightInput(this as *mut Int32BinaryNode<Self, 8>));
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }
}

impl Int32ShiftLeft {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 9>::LeftInput(this as *mut Int32BinaryNode<Self, 9>));
        let mut right_const = NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        );
        if right_const.__Cr_to_bool_const_b2e93() {
            let right = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const) & 31;
            if right != 0 {
                Assembler::shll_Register(masm as *mut Assembler, left, Immediate::new(right));
            }
        } else {
            Assembler::shll_cl_Register(masm as *mut Assembler, left);
        }
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 9>::LeftInput(this as *mut Int32BinaryNode<Self, 9>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 9>::RightInput(this as *mut Int32BinaryNode<Self, 9>));
        } else {
            UseFixed(Int32BinaryNode::<Self, 9>::RightInput(this as *mut Int32BinaryNode<Self, 9>), rcx);
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }
}

impl Int32ShiftRight {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Int32BinaryNode::<Self, 10>::LeftInput(this as *mut Int32BinaryNode<Self, 10>));
        let mut right_const = NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        );
        if right_const.__Cr_to_bool_const_b2e93() {
            let right = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const) & 31;
            if right != 0 {
                Assembler::sarl_Register(masm as *mut Assembler, left, Immediate::new(right));
            }
        } else {
            Assembler::sarl_cl_Register(masm as *mut Assembler, left);
        }
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32BinaryNode::<Self, 10>::LeftInput(this as *mut Int32BinaryNode<Self, 10>));
        if NodeBase::TryGetInt32ConstantInput(
            &raw mut (*this).base.base.base.base.base.base.base,
            maglev_kRightIndex_2cc28,
        )
        .__Cr_to_bool_const_b2e93()
        {
            UseAny(Int32BinaryNode::<Self, 10>::RightInput(this as *mut Int32BinaryNode<Self, 10>));
        } else {
            UseFixed(Int32BinaryNode::<Self, 10>::RightInput(this as *mut Int32BinaryNode<Self, 10>), rcx);
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }
}

impl Int32ShiftRightLogical {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToRegister(Self::LeftInput(this));
        let mut right_const =
            NodeBase::TryGetInt32ConstantInput(&raw mut (*this).base.base.base.base.base.base, Self::kRightIndex);
        if right_const.__Cr_to_bool_const_b2e93() {
            let right = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut right_const) & 31;
            if right != 0 {
                Assembler::shrl_Register(masm as *mut Assembler, left, Immediate::new(right));
            }
        } else {
            Assembler::shrl_cl_Register(masm as *mut Assembler, left);
        }
    }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::LeftInput(this));
        if NodeBase::TryGetInt32ConstantInput(&raw mut (*this).base.base.base.base.base.base, Self::kRightIndex)
            .__Cr_to_bool_const_b2e93()
        {
            UseAny(Self::RightInput(this));
        } else {
            UseFixed(Self::RightInput(this), rcx);
        }
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }
}

impl Int32Increment {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32Unary::<Self, 14>::ValueInput(this as *mut Int32Unary<Self, 14>));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        Assembler::incl_Register(
            masm as *mut Assembler,
            ToRegister(Int32Unary::<Self, 14>::ValueInput(this as *mut Int32Unary<Self, 14>)),
        );
    }
}

impl Int32Decrement {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32Unary::<Self, 15>::ValueInput(this as *mut Int32Unary<Self, 15>));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        Assembler::decl_Register(
            masm as *mut Assembler,
            ToRegister(Int32Unary::<Self, 15>::ValueInput(this as *mut Int32Unary<Self, 15>)),
        );
    }
}

impl Int32IncrementWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32UnaryWithOverflowNode::<Self, 14>::ValueInput(
            this as *mut Int32UnaryWithOverflowNode<Self, 14>,
        ));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToRegister(Int32UnaryWithOverflowNode::<Self, 14>::ValueInput(
            this as *mut Int32UnaryWithOverflowNode<Self, 14>,
        ));
        Assembler::incl_Register(masm as *mut Assembler, value);
        MaglevAssembler::EmitEagerDeoptIf_Int32IncrementWithOverflow(
            masm,
            overflow,
            deoptimize_reason::kOverflow,
            this,
        );
    }
}

impl Int32DecrementWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32UnaryWithOverflowNode::<Self, 15>::ValueInput(
            this as *mut Int32UnaryWithOverflowNode<Self, 15>,
        ));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToRegister(Int32UnaryWithOverflowNode::<Self, 15>::ValueInput(
            this as *mut Int32UnaryWithOverflowNode<Self, 15>,
        ));
        Assembler::decl_Register(masm as *mut Assembler, value);
        MaglevAssembler::EmitEagerDeoptIf_Int32DecrementWithOverflow(
            masm,
            overflow,
            deoptimize_reason::kOverflow,
            this,
        );
    }
}

impl Int32NegateWithOverflow {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Int32UnaryWithOverflowNode::<Self, 13>::ValueInput(
            this as *mut Int32UnaryWithOverflowNode<Self, 13>,
        ));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToRegister(Int32UnaryWithOverflowNode::<Self, 13>::ValueInput(
            this as *mut Int32UnaryWithOverflowNode<Self, 13>,
        ));
        // Deopt when the result would be -0.
        Assembler::testl_Register_Register(masm as *mut Assembler, value, value);
        MaglevAssembler::EmitEagerDeoptIf_Int32NegateWithOverflow(masm, zero, deoptimize_reason::kOverflow, this);
        Assembler::negl_Register(masm as *mut Assembler, value);
        MaglevAssembler::EmitEagerDeoptIf_Int32NegateWithOverflow(masm, overflow, deoptimize_reason::kOverflow, this);
    }
}

impl Int32AbsWithOverflow {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base));
        let mut done = Label::new();
        MacroAssembler::Cmp(masm as *mut MacroAssembler, value, 0);
        Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, &raw mut done, Label::kFar);
        Assembler::negl_Register(masm as *mut Assembler, value);
        MaglevAssembler::EmitEagerDeoptIf_Int32AbsWithOverflow(masm, overflow, deoptimize_reason::kOverflow, this);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
    }
}

impl Int32BitwiseNot {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToRegister(Self::ValueInput(this));
        Assembler::notl_Register(masm as *mut Assembler, value);
    }
}

impl Float64Add {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Float64BinaryNode::<Self, 0>::maglev_LeftInput_37d89(this as *mut Float64BinaryNode<Self, 0>));
        UseRegister(Float64BinaryNode::<Self, 0>::maglev_RightInput_9e6d7(this as *mut Float64BinaryNode<Self, 0>));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToDoubleRegister(Float64BinaryNode::<Self, 0>::maglev_LeftInput_37d89(
            this as *mut Float64BinaryNode<Self, 0>,
        ));
        let right = ToDoubleRegister(Float64BinaryNode::<Self, 0>::maglev_RightInput_9e6d7(
            this as *mut Float64BinaryNode<Self, 0>,
        ));
        SharedMacroAssemblerBase::Addsd_XMMRegister_XMMRegister(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

impl Float64Subtract {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Float64BinaryNode::<Self, 1>::maglev_LeftInput_37d89(this as *mut Float64BinaryNode<Self, 1>));
        UseRegister(Float64BinaryNode::<Self, 1>::maglev_RightInput_9e6d7(this as *mut Float64BinaryNode<Self, 1>));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToDoubleRegister(Float64BinaryNode::<Self, 1>::maglev_LeftInput_37d89(
            this as *mut Float64BinaryNode<Self, 1>,
        ));
        let right = ToDoubleRegister(Float64BinaryNode::<Self, 1>::maglev_RightInput_9e6d7(
            this as *mut Float64BinaryNode<Self, 1>,
        ));
        SharedMacroAssemblerBase::Subsd_XMMRegister_XMMRegister(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

impl Float64Multiply {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Float64BinaryNode::<Self, 2>::maglev_LeftInput_37d89(this as *mut Float64BinaryNode<Self, 2>));
        UseRegister(Float64BinaryNode::<Self, 2>::maglev_RightInput_9e6d7(this as *mut Float64BinaryNode<Self, 2>));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToDoubleRegister(Float64BinaryNode::<Self, 2>::maglev_LeftInput_37d89(
            this as *mut Float64BinaryNode<Self, 2>,
        ));
        let right = ToDoubleRegister(Float64BinaryNode::<Self, 2>::maglev_RightInput_9e6d7(
            this as *mut Float64BinaryNode<Self, 2>,
        ));
        SharedMacroAssemblerBase::Mulsd_XMMRegister_XMMRegister(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

impl Float64Divide {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Float64BinaryNode::<Self, 3>::maglev_LeftInput_37d89(this as *mut Float64BinaryNode<Self, 3>));
        UseRegister(Float64BinaryNode::<Self, 3>::maglev_RightInput_9e6d7(this as *mut Float64BinaryNode<Self, 3>));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = ToDoubleRegister(Float64BinaryNode::<Self, 3>::maglev_LeftInput_37d89(
            this as *mut Float64BinaryNode<Self, 3>,
        ));
        let right = ToDoubleRegister(Float64BinaryNode::<Self, 3>::maglev_RightInput_9e6d7(
            this as *mut Float64BinaryNode<Self, 3>,
        ));
        SharedMacroAssemblerBase::Divsd_XMMRegister_XMMRegister(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

impl Float64Modulus {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Float64BinaryNode::<Self, 4>::maglev_LeftInput_37d89(this as *mut Float64BinaryNode<Self, 4>));
        UseRegister(Float64BinaryNode::<Self, 4>::maglev_RightInput_9e6d7(this as *mut Float64BinaryNode<Self, 4>));
        NodeBase::RequireSpecificTemporary(&raw mut (*this).base.base.base.base.base.base.base, rax);
        DefineAsRegister(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // Approach copied from code-generator-x64.cc
        // Allocate space to use fld to move the value to the FPU stack.
        MacroAssembler::AllocateStackSpace(masm as *mut MacroAssembler, kDoubleSize);
        rt::local!(scratch_stack_space, Operand);
        Operand::ctor_Register_i32(scratch_stack_space, rsp, 0);
        SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
            masm as *mut SharedMacroAssemblerBase,
            *scratch_stack_space,
            ToDoubleRegister(Float64BinaryNode::<Self, 4>::maglev_RightInput_9e6d7(
                this as *mut Float64BinaryNode<Self, 4>,
            )),
        );
        Assembler::fld_d(masm as *mut Assembler, *scratch_stack_space);
        SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
            masm as *mut SharedMacroAssemblerBase,
            *scratch_stack_space,
            ToDoubleRegister(Float64BinaryNode::<Self, 4>::maglev_LeftInput_37d89(
                this as *mut Float64BinaryNode<Self, 4>,
            )),
        );
        Assembler::fld_d(masm as *mut Assembler, *scratch_stack_space);
        // Loop while fprem isn't done.
        let mut mod_loop = Label::new();
        Assembler::bind(masm as *mut Assembler, &raw mut mod_loop);
        // This instructions traps on all kinds inputs, but we are assuming the
        // floating point control word is set to ignore them all.
        Assembler::fprem(masm as *mut Assembler);
        // The following 2 instruction implicitly use rax.
        Assembler::fnstsw_ax(masm as *mut Assembler);
        if CpuFeatures::IsSupported(SAHF) {
            Assembler::sahf(masm as *mut Assembler);
        } else {
            Assembler::shrl_Register(masm as *mut Assembler, rax, Immediate::new(8));
            Assembler::andl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(0xFF));
            Assembler::pushq_Register(masm as *mut Assembler, rax);
            Assembler::popfq(masm as *mut Assembler);
        }
        Assembler::j_Label_ptr(masm as *mut Assembler, parity_even, &raw mut mod_loop, Label::kFar);
        // Move output to stack and clean up.
        Assembler::fstp(masm as *mut Assembler, 1);
        Assembler::fstp_d(masm as *mut Assembler, *scratch_stack_space);
        SharedMacroAssemblerBase::Movsd_XMMRegister_Operand(
            masm as *mut SharedMacroAssemblerBase,
            ToDoubleRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base.base)),
            *scratch_stack_space,
        );
        Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kDoubleSize));
    }
}

impl Float64Negate {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToDoubleRegister(Self::ValueInput(this));
        SharedMacroAssembler_MacroAssembler::Negpd(
            masm as *mut SharedMacroAssembler_MacroAssembler,
            value,
            value,
            kScratchRegister,
        );
    }
}

impl Float64Abs {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let out = ToDoubleRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base));
        SharedMacroAssembler_MacroAssembler::Abspd(
            masm as *mut SharedMacroAssembler_MacroAssembler,
            out,
            out,
            kScratchRegister,
        );
    }
}

impl Float64RoundToFloat32 {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let input = ToDoubleRegister(Self::ValueInput(this));
        let result = ToDoubleRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base));
        Assembler::cvtsd2ss_XMMRegister(masm as *mut Assembler, result, input);
        Assembler::cvtss2sd_XMMRegister(masm as *mut Assembler, result, result);
    }
}

impl Float64Round {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let in_ = ToDoubleRegister(Self::ValueInput(this));
        let out = ToDoubleRegister_ValueLocation_ref(Node::result(this as *mut Node));
        if (*this).kind_ == float64_round_kind::kNearest {
            rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
            MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
            let _temps = rt::guard(temps);
            let temp = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::AcquireDouble(
                temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
            );
            MaglevAssembler::Move_XMMRegister_XMMRegister(masm, temp, in_);
            SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                kRoundToNearest,
            );
            // RoundToNearest rounds to even on tie, while JS expects it to round
            // towards +Infinity. Fix the difference by checking if we rounded down by
            // exactly 0.5, and if so, round to the other side.
            SharedMacroAssemblerBase::Subsd_XMMRegister_XMMRegister(masm as *mut SharedMacroAssemblerBase, temp, out);
            MaglevAssembler::Move_XMMRegister_f64(masm, kScratchDoubleReg, 0.5);
            let mut done = Label::new();
            SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
                masm as *mut SharedMacroAssemblerBase,
                temp,
                kScratchDoubleReg,
            );
            MaglevAssembler::JumpIf(masm, not_equal, &raw mut done, Label::kNear);
            // Fix wrong tie-to-even by adding 0.5 twice.
            SharedMacroAssemblerBase::Addsd_XMMRegister_XMMRegister(
                masm as *mut SharedMacroAssemblerBase,
                out,
                kScratchDoubleReg,
            );
            SharedMacroAssemblerBase::Addsd_XMMRegister_XMMRegister(
                masm as *mut SharedMacroAssemblerBase,
                out,
                kScratchDoubleReg,
            );
            Assembler::bind(masm as *mut Assembler, &raw mut done);
        } else if (*this).kind_ == float64_round_kind::kFloor {
            SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                kRoundDown,
            );
        } else if (*this).kind_ == float64_round_kind::kCeil {
            SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                kRoundUp,
            );
        } else if (*this).kind_ == float64_round_kind::kTrunc {
            SharedMacroAssemblerBase::Roundsd_XMMRegister_038b(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                kRoundToZero,
            );
        }
    }
}

impl Float64Exponentiate {
    pub unsafe fn MaxCallStackArgs(this: *const Self) -> i32 { MacroAssembler::ArgumentStackSlotsForCFunctionCall(2) }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseFixed_XMMRegister(
            Float64BinaryNodeWithCall_Float64Exponentiate_5::LeftInput(
                this as *mut Float64BinaryNodeWithCall_Float64Exponentiate_5,
            ),
            xmm0,
        );
        UseFixed_XMMRegister(
            Float64BinaryNodeWithCall_Float64Exponentiate_5::RightInput(
                this as *mut Float64BinaryNodeWithCall_Float64Exponentiate_5,
            ),
            xmm1,
        );
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm as *mut MacroAssembler));
        MaglevAssembler::PrepareCallCFunction(masm, 2, 0);
        MacroAssembler::CallCFunction(
            masm as *mut MacroAssembler,
            ExternalReference::ieee754_pow_function(),
            2,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }
}

pub unsafe fn local_Float64MinMaxHelper_Lambda_Lambda_MaglevAssembler_ptr_XMMRegister_XMMRegister_Lam_dd89b(
    masm: *mut MaglevAssembler,
    left_and_out: XMMRegister,
    right: XMMRegister,
    left_is_min_code: Float64Min_GenerateCode_Lambda_975,
    right_is_min_code: Float64Min_GenerateCode_Lambda_977,
) {
    let mut left_is_min = Label::new();
    let mut right_is_min = Label::new();
    let mut has_nan = Label::new();
    let mut done = Label::new();
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        left_and_out,
        right,
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, parity_even, &raw mut has_nan, Label::kFar);
    Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut left_is_min, Label::kNear);
    Assembler::j_Label_ptr(masm as *mut Assembler, above, &raw mut right_is_min, Label::kNear);
    // The values are equal. We still need to handle -0 vs 0.
    SharedMacroAssemblerBase::Movmskpd_Register_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        kScratchRegister,
        left_and_out,
    );
    Assembler::testl_Register_Immediate(masm as *mut Assembler, kScratchRegister, Immediate::new(1)); // Sign bit.
    // If left has sign bit 0, right might still have the sign bit set.
    Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut right_is_min, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut left_is_min);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut right_is_min);
    Float64Min_GenerateCode_Lambda_977::call(&raw const right_is_min_code);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut has_nan);
    SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        left_and_out,
        left_and_out,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut done);
}

pub unsafe fn local_Float64MinMaxHelper_Lambda_Lambda_MaglevAssembler_ptr_XMMRegister_XMMRegister_Lam_d5d5f(
    masm: *mut MaglevAssembler,
    left_and_out: XMMRegister,
    right: XMMRegister,
    left_is_min_code: Float64Max_GenerateCode_Lambda_998,
    right_is_min_code: Float64Max_GenerateCode_Lambda_1000,
) {
    let mut left_is_min = Label::new();
    let mut right_is_min = Label::new();
    let mut has_nan = Label::new();
    let mut done = Label::new();
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        left_and_out,
        right,
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, parity_even, &raw mut has_nan, Label::kFar);
    Assembler::j_Label_ptr(masm as *mut Assembler, below, &raw mut left_is_min, Label::kNear);
    Assembler::j_Label_ptr(masm as *mut Assembler, above, &raw mut right_is_min, Label::kNear);
    // The values are equal. We still need to handle -0 vs 0.
    SharedMacroAssemblerBase::Movmskpd_Register_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        kScratchRegister,
        left_and_out,
    );
    Assembler::testl_Register_Immediate(masm as *mut Assembler, kScratchRegister, Immediate::new(1)); // Sign bit.
    // If left has sign bit 0, right might still have the sign bit set.
    Assembler::j_Label_ptr(masm as *mut Assembler, zero, &raw mut right_is_min, Label::kNear);
    Assembler::bind(masm as *mut Assembler, &raw mut left_is_min);
    Float64Max_GenerateCode_Lambda_998::call(&raw const left_is_min_code);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut right_is_min);
    Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
    Assembler::bind(masm as *mut Assembler, &raw mut has_nan);
    SharedMacroAssemblerBase::Pcmpeqd_XMMRegister_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        left_and_out,
        left_and_out,
    );
    Assembler::bind(masm as *mut Assembler, &raw mut done);
}

impl Float64Min {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::LeftInput(this));
        UseRegister(Self::RightInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, mut masm: *mut MaglevAssembler, state: *const ProcessingState) {
        if Self::LeftInput(this).node() == Self::RightInput(this).node() {
            return;
        }
        let mut left_and_out = ToDoubleRegister(Self::LeftInput(this));
        let mut right = ToDoubleRegister(Self::RightInput(this));
        // Left is min
        // Right is min
        local_Float64MinMaxHelper_Lambda_Lambda_MaglevAssembler_ptr_XMMRegister_XMMRegister_Lam_dd89b(
            masm,
            left_and_out,
            right,
            Float64Min_GenerateCode_Lambda_975 { _empty: 0 },
            Float64Min_GenerateCode_Lambda_977 {
                masm: &raw mut masm,
                left_and_out: &raw mut left_and_out,
                right: &raw mut right,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Min_GenerateCode_Lambda_975 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Min_GenerateCode_Lambda_977 {
    pub masm: *mut *mut MaglevAssembler,
    pub left_and_out: *mut XMMRegister,
    pub right: *mut XMMRegister,
}

impl Float64Min_GenerateCode_Lambda_977 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        MaglevAssembler::Move_XMMRegister_XMMRegister(*(*this).masm, *(*this).left_and_out, *(*this).right);
    }
}

impl Float64Max {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::LeftInput(this));
        UseRegister(Self::RightInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, mut masm: *mut MaglevAssembler, state: *const ProcessingState) {
        if Self::LeftInput(this).node() == Self::RightInput(this).node() {
            return;
        }
        let mut left_and_out = ToDoubleRegister(Self::LeftInput(this));
        let mut right = ToDoubleRegister(Self::RightInput(this));
        // Left is min
        // Right is min
        local_Float64MinMaxHelper_Lambda_Lambda_MaglevAssembler_ptr_XMMRegister_XMMRegister_Lam_d5d5f(
            masm,
            left_and_out,
            right,
            Float64Max_GenerateCode_Lambda_998 {
                masm: &raw mut masm,
                left_and_out: &raw mut left_and_out,
                right: &raw mut right,
            },
            Float64Max_GenerateCode_Lambda_1000 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Max_GenerateCode_Lambda_998 {
    pub masm: *mut *mut MaglevAssembler,
    pub left_and_out: *mut XMMRegister,
    pub right: *mut XMMRegister,
}

impl Float64Max_GenerateCode_Lambda_998 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        MaglevAssembler::Move_XMMRegister_XMMRegister(*(*this).masm, *(*this).left_and_out, *(*this).right);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Max_GenerateCode_Lambda_1000 {
    pub _empty: u8,
}

impl Float64Ieee754Unary {
    pub unsafe fn MaxCallStackArgs(this: *const Self) -> i32 { MacroAssembler::ArgumentStackSlotsForCFunctionCall(1) }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseFixed_XMMRegister(Self::ValueInput(this), xmm0);
        DefineSameAsFirst(this as *mut Node);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm as *mut MacroAssembler));
        MaglevAssembler::PrepareCallCFunction(masm, 1, 0);
        MacroAssembler::CallCFunction(
            masm as *mut MacroAssembler,
            Self::ieee_function_ref(this),
            1,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }
}

impl Float64Ieee754Binary {
    pub unsafe fn MaxCallStackArgs(this: *const Self) -> i32 { MacroAssembler::ArgumentStackSlotsForCFunctionCall(2) }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseFixed_XMMRegister(Self::LeftInput(this), xmm0);
        UseFixed_XMMRegister(Self::RightInput(this), xmm1);
        DefineSameAsFirst(this as *mut Node);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm as *mut MacroAssembler));
        MaglevAssembler::PrepareCallCFunction(masm, 2, 0);
        MacroAssembler::CallCFunction(
            masm as *mut MacroAssembler,
            Self::ieee_function_ref(this),
            2,
            set_isolate_data_slots::kYes,
            std::ptr::null_mut::<Label>(),
        );
    }
}

impl Float64Sqrt {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = ToDoubleRegister(Self::ValueInput(this));
        let result_register =
            ToDoubleRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base));
        SharedMacroAssemblerBase::Sqrtsd_XMMRegister_XMMRegister(
            masm as *mut SharedMacroAssemblerBase,
            result_register,
            value,
        );
    }
}

impl ChangeFloat64ToHoleyFloat64 {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // A Float64 value could contain a NaN with the bit pattern that has a special
        // interpretation in the HoleyFloat64 representation, so we need to canicalize
        // those before changing representation.
        MacroAssembler::CanonicalizeNaN_XMMRegister(
            masm as *mut MacroAssembler,
            ToDoubleRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base)),
            ToDoubleRegister(Self::ValueInput(this)),
        );
    }
}

impl Float64ToSilencedFloat64 {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // The hole value is a signalling NaN, so just silence it to get the
        // float64 value.
        MacroAssembler::CanonicalizeNaN_XMMRegister(
            masm as *mut MacroAssembler,
            ToDoubleRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base)),
            ToDoubleRegister(Self::ValueInput(this)),
        );
    }
}

impl UnsafeFloat64ToHoleyFloat64 {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::ValueInput(this));
        DefineSameAsFirst(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {}
}

pub type ReduceInterruptBudgetType = i32;
pub mod reduce_interrupt_budget_type {
    pub const kLoop: i32 = 0;
    pub const kReturn: i32 = 1;
}

pub unsafe fn HandleInterruptsAndTiering(
    masm: *mut MaglevAssembler,
    mut done: ZoneLabelRef,
    node: *mut Node,
    type_: ReduceInterruptBudgetType,
) {
    if FlagValues::verify_write_barriers.to_bool() {
        // The safepoint/interrupt might trigger GC.
        MaglevAssembler::ResetLastYoungAllocation(masm);
    }
    // Call into the TieringManager. For loops, pass the OSR bytecode offset and
    // define a lazy deopt point since they double as interrupt checks.
    if type_ == reduce_interrupt_budget_type::kLoop {
        let mut save_register_state =
            SaveRegisterStateForCall::new(masm, *NodeBase::register_snapshot(node as *const NodeBase));
        let _save_register_state = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Push_Operand(masm, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kFunctionOffset);
            *v_1
        });
        MaglevAssembler::Push_Tagged_Smi(
            masm,
            Smi::FromInt(
                ReduceInterruptBudgetForLoop::osr_offset(NodeBase::Cast::<ReduceInterruptBudgetForLoop>(
                    node as *mut NodeBase,
                ))
                .ToInt(),
            ),
        );
        MaglevAssembler::Move_Handle_HeapObject(
            masm,
            kContextRegister,
            Handle::<HeapObject>::new_T_172::<NativeContext>(NativeContextRef::object(
                &MaglevAssembler::native_context(masm),
            )),
        );
        MaglevAssembler::CallRuntime_i32(masm, Runtime::kBytecodeBudgetLoopInterrupt_Maglev, 2);
        SaveRegisterStateForCall::DefineSafepointWithLazyDeopt(
            &raw mut save_register_state,
            NodeBase::lazy_deopt_info(node as *mut NodeBase),
        );
    } else {
        let mut save_register_state =
            SaveRegisterStateForCall::new(masm, *NodeBase::register_snapshot(node as *const NodeBase));
        let _save_register_state_2 = rt::guard(&raw mut save_register_state);
        MaglevAssembler::Push_Operand(masm, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, StandardFrameConstants::kFunctionOffset);
            *v_2
        });
        MaglevAssembler::Move_Handle_HeapObject(
            masm,
            kContextRegister,
            Handle::<HeapObject>::new_T_172::<NativeContext>(NativeContextRef::object(
                &MaglevAssembler::native_context(masm),
            )),
        );
        // Note: must not cause a lazy deopt!
        MaglevAssembler::CallRuntime_i32(masm, Runtime::kBytecodeBudgetInterrupt_Maglev, 1);
        SaveRegisterStateForCall::DefineSafepoint(&raw mut save_register_state);
    }
    Assembler::jmp_Label_ptr(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
}

pub unsafe fn HandleInterruptsAndTiering_plain(
    p0: *mut MaglevAssembler,
    p1: usize,
    p2: *mut Node,
    p3: ReduceInterruptBudgetType,
) {
    HandleInterruptsAndTiering(p0, rt::same_bytes(p1), p2, p3)
}

pub unsafe fn GenerateReduceInterruptBudget(
    masm: *mut MaglevAssembler,
    mut node: *mut Node,
    feedback_cell: Register,
    mut type_: ReduceInterruptBudgetType,
    amount: i32,
) {
    rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
    MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
    let _temps = rt::guard(temps);
    Assembler::subl_Operand_Immediate(
        masm as *mut Assembler,
        FieldOperand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget_) as i32),
        Immediate::new(amount),
    );
    let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
    MaglevAssembler::JumpToDeferredIf_fn_ref_bc06(
        masm,
        less,
        Some(HandleInterruptsAndTiering_plain),
        &raw mut done,
        &raw mut node,
        &raw mut type_,
    );
    Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
}

impl ReduceInterruptBudgetForLoop {
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::FeedbackCellInput(this));
        if Self::try_osr(this) {
            NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base, 2);
        }
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        GenerateReduceInterruptBudget(
            masm,
            &raw mut (*this).base.base.base.base,
            ToRegister(Self::FeedbackCellInput(this)),
            reduce_interrupt_budget_type::kLoop,
            Self::amount(this),
        );
        if Self::try_osr(this) {
            MaglevAssembler::TryOnStackReplacement(masm, this, Self::feedback_slot(this));
        }
    }
}

impl ReduceInterruptBudgetForReturn {
    pub unsafe fn MaxCallStackArgs(this: *const Self) -> i32 { 1 }

    pub unsafe fn SetValueLocationConstraints(this: *mut Self) {
        UseRegister(Self::FeedbackCellInput(this));
        NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base, 1);
    }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        GenerateReduceInterruptBudget(
            masm,
            &raw mut (*this).base.base.base.base,
            ToRegister(Self::FeedbackCellInput(this)),
            reduce_interrupt_budget_type::kReturn,
            Self::amount(this),
        );
    }
}

impl Return {
    /// ---
    /// Control nodes
    /// ---
    pub unsafe fn SetValueLocationConstraints(this: *mut Self) { UseFixed(Self::ValueInput(this), kReturnRegister0); }

    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // Read the formal number of parameters from the top level compilation unit
        // (i.e. the outermost, non inlined function).
        let formal_params_size = MaglevCompilationUnit::parameter_count(
            MaglevCompilationInfo::toplevel_compilation_unit(MaglevAssembler::compilation_info(masm)),
        ) as i32;
        // We're not going to continue execution, so we can use an arbitrary register
        // here instead of relying on temporaries from the register allocator.
        let actual_params_size = r8;
        // Compute the size of the actual parameters + receiver (in bytes).
        // TODO(leszeks): Consider making this an input into Return to reuse the
        // incoming argc's register (if it's still valid).
        Assembler::movq_Register_Operand(masm as *mut Assembler, actual_params_size, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, StandardFrameConstants::kArgCOffset);
            *v_1
        });
        // Leave the frame.
        MacroAssembler::LeaveFrame(masm as *mut MacroAssembler, StackFrame::MAGLEV);
        // If actual is bigger than formal, then we should use it to free up the stack
        // arguments.
        let mut drop_dynamic_arg_size = Label::new();
        Assembler::cmpq_Register_Immediate(
            masm as *mut Assembler,
            actual_params_size,
            Immediate::new(formal_params_size),
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, greater, &raw mut drop_dynamic_arg_size, Label::kFar);
        // Drop receiver + arguments according to static formal arguments size.
        MacroAssembler::Ret_i32(
            masm as *mut MacroAssembler,
            formal_params_size.wrapping_mul(kSystemPointerSize),
            kScratchRegister,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut drop_dynamic_arg_size);
        // Drop receiver + arguments according to dynamic arguments size.
        MacroAssembler::DropArguments_Register(masm as *mut MacroAssembler, actual_params_size, r9);
        MacroAssembler::Ret(masm as *mut MacroAssembler);
    }
}

impl LoadDictionaryField {
    pub unsafe fn GenerateCode(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let mut object = ToRegister(Self::ObjectInput(this));
        let mut receiver = ToRegister(Self::ReceiverInput(this));
        let mut result_reg = ToRegister_ValueLocation_ref(Node::result(&raw mut (*this).base.base.base.base.base));
        let mut done = ZoneLabelRef::new_MaglevAssembler_ptr(masm);
        let deferred_fallback = MaglevAssembler::MakeDeferredCode_Lambda_bc33(
            masm,
            &mut LoadDictionaryField_GenerateCode_Lambda { _empty: 0 },
            &raw mut done,
            &mut { this },
            &raw mut object,
            &raw mut receiver,
            &raw mut result_reg,
        );
        rt::local!(temps, MaglevAssembler_TemporaryRegisterScope);
        MaglevAssembler_TemporaryRegisterScope::ctor(temps, masm);
        let _temps = rt::guard(temps);
        let properties = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        MaglevAssembler::LoadTaggedField_Register(
            masm,
            properties,
            object,
            offset_of!(JSReceiver, properties_or_hash_) as i32,
        );
        let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd
            .wrapping_add(
                Self::dictionary_index(this)
                    .wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6),
            );
        let max_index = entry_index
            .wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6)
            .wrapping_sub(1);
        let length = MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope::Acquire(
            temps as *mut MaglevAssembler_TemporaryRegisterScopeBase_TemporaryRegisterScope,
        );
        Assembler::movl_Register_Operand(
            masm as *mut Assembler,
            length,
            FieldOperand(properties, FixedArrayBase::kLengthOffset),
        );
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, length, Immediate::new(max_index));
        Assembler::j_Label_ptr(masm as *mut Assembler, below_equal, deferred_fallback, Label::kFar);
        let scratch = length;
        let key_offset = <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
            entry_index.wrapping_add(kEntryKeyIndex),
        );
        MaglevAssembler::LoadTaggedField_Register(masm, scratch, properties, key_offset);
        MaglevAssembler::CompareTaggedAndJumpIf_Handle_HeapObject(
            masm,
            scratch,
            Handle::<HeapObject>::new_T_172::<Name>(NameRef::object(&Self::name(this))),
            kNotEqual,
            deferred_fallback,
            Label::kFar,
        );
        MaglevAssembler::LoadTaggedField_Register(
            masm,
            scratch,
            properties,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                entry_index.wrapping_add(NameDictionary::kEntryDetailsIndex),
            ),
        );
        MacroAssembler::SmiUntag(masm as *mut MacroAssembler, scratch);
        Assembler::andl_Register_Immediate(
            masm as *mut Assembler,
            scratch,
            Immediate::new(BitField_DisposableStackState_0_1::base_kMask_b80cf as i32),
        );
        MacroAssembler::Cmp(
            masm as *mut MacroAssembler,
            scratch,
            BitField_DisposableStackState_0_1::base_encode_T_645d9::<{ base_kShift_185f4 }>(property_kind::kData)
                as i32,
        );
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, deferred_fallback, Label::kFar);
        MaglevAssembler::LoadTaggedField_Register(
            masm,
            result_reg,
            properties,
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
                entry_index.wrapping_add(NameDictionary::kEntryValueIndex),
            ),
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::op_deref(&raw mut done));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadDictionaryField_GenerateCode_Lambda {
    pub _empty: u8,
}

impl LoadDictionaryField_GenerateCode_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        masm: *mut MaglevAssembler,
        done: ZoneLabelRef,
        node: *mut LoadDictionaryField,
        object: Register,
        receiver: Register,
        result_reg: Register,
    ) {
        Self::call(std::ptr::null::<Self>(), masm, done, node, object, receiver, result_reg);
    }

    pub unsafe fn __invoke_plain(
        p0: *mut MaglevAssembler,
        p1: usize,
        p2: *mut LoadDictionaryField,
        p3: u8,
        p4: u8,
        p5: u8,
    ) {
        Self::__invoke(p0, rt::same_bytes(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4), rt::same_bytes(p5))
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        masm: *mut MaglevAssembler,
        mut done: ZoneLabelRef,
        node: *mut LoadDictionaryField,
        mut object: Register,
        mut receiver: Register,
        result_reg: Register,
    ) {
        {
            // Save live registers so the fast path remains register-allocation
            // friendly.
            let mut snapshot = *NodeBase::register_snapshot(&raw const (*node).base.base.base.base.base.base);
            RegListBase::<Register>::clear(&raw mut snapshot.live_registers, result_reg);
            RegListBase::<Register>::clear(&raw mut snapshot.live_tagged_registers, result_reg);
            let mut save_register_state = SaveRegisterStateForCall::new(masm, snapshot);
            let _save_register_state = rt::guard(&raw mut save_register_state);
            if LoadDictionaryField::is_super(node) {
                MaglevAssembler::CallBuiltin_461_Input_65bc(
                    masm,
                    &mut LoadDictionaryField::ContextInput(node),
                    &raw mut receiver,
                    &raw mut object,
                    &mut NameRef::object(&LoadDictionaryField::name(node)),
                    &mut TaggedIndex::FromIntptr(FeedbackSource::index(&LoadDictionaryField::feedback(node)) as isize),
                    &mut LoadDictionaryField::feedback(node).vector,
                );
            } else {
                MaglevAssembler::CallBuiltin_437_Input_5ced(
                    masm,
                    &mut LoadDictionaryField::ContextInput(node),
                    &raw mut object,
                    &mut NameRef::object(&LoadDictionaryField::name(node)),
                    &mut TaggedIndex::FromIntptr(FeedbackSource::index(&LoadDictionaryField::feedback(node)) as isize),
                    &mut LoadDictionaryField::feedback(node).vector,
                );
            }
            MaglevAssembler::DefineExceptionHandlerPoint(masm, &raw mut (*node).base.base.base.base.base.base);
            SaveRegisterStateForCall::DefineSafepointWithLazyDeopt(
                &raw mut save_register_state,
                NodeBase::lazy_deopt_info(&raw mut (*node).base.base.base.base.base.base),
            );
            MaglevAssembler::Move_Register(masm, result_reg, kReturnRegister0);
        }
        MaglevAssembler::Jump(masm, ZoneLabelRef::op_deref(&raw mut done), Label::kFar);
    }
}
