// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/x64/maglev-ir-x64.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::unreachable;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, FirstInvalidRegisterHelper_2, MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{AllowExternalCallThatCantCauseGC, SetIsolateDataSlots};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::SharedMacroAssembler;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand, RoundingMode};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, field_operand};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, R8, R9, RAX, RBP, RCX, RDX, RETURN_REGISTER0, RSP, Register, SCRATCH_DOUBLE_REG,
    SCRATCH_REGISTER, XMM0, XMM1, XMMRegister,
};
use crate::src::common::globals::{DOUBLE_SIZE, MIN_INT, SYSTEM_POINTER_SIZE};
use crate::src::compiler::globals::external_array_element_size;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle_2;
use crate::src::maglev::maglev_assembler::{CharCodeMaskMode, MaglevAssembler, SaveRegisterStateForCall, ZoneLabelRef};
use crate::src::maglev::maglev_code_gen_state::{
    to_double_register_input, to_double_register_value_location, to_register_input, to_register_value_location,
};
use crate::src::maglev::maglev_graph_processor::ProcessingState;
use crate::src::maglev::maglev_ir::{
    ArgumentsLength, BuiltinStringFromCharCode, ChangeFloat64ToHoleyFloat64, CheckFloat64SameValue,
    CheckJSDataViewBounds, CheckedIntPtrToInt32, CheckedObjectToIndex, Float64Abs, Float64Add, Float64Divide,
    Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary, Float64Max, Float64Min, Float64Modulus,
    Float64Multiply, Float64Negate, Float64Round, Float64RoundKind, Float64RoundToFloat32, Float64Sqrt,
    Float64Subtract, Float64ToSilencedFloat64, INT32_BINARY_NODE_RIGHT_INDEX, InlinedAllocation, Int32AbsWithOverflow,
    Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Constant,
    Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, LoadDictionaryField, LoadTypedArrayLength, Node, NodeBase, RIGHT_INDEX,
    ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn, RestLength, Return, UnsafeFloat64ToHoleyFloat64,
    define_as_fixed, define_as_register, define_same_as_first, use_and_clobber_register, use_any, use_fixed,
    use_fixed_xmm_register, use_register,
};
use crate::src::maglev::x64::maglev_assembler_x64::{PushAllHelper, TemporaryRegisterScope};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::elements_kind_to_shift_size;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, HashTable};
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyKind;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl InlinedAllocation {
    // ---
    // Nodes
    // ---

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.allocation_block_input_mut());
        if self.offset() == 0 {
            define_same_as_first(self.base.base.base.base.base.p());
        } else {
            define_as_register(self.base.base.base.base.base.p());
        }
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        if self.offset() != 0 {
            masm.leaq(to_register_value_location(Node::result(self)), {
                rt::local!(v = Operand::construct(to_register_input(self.allocation_block_input_mut()), self.offset()));
                *v
            });
        }
    }
}

impl ArgumentsLength {
    pub unsafe fn set_value_location_constraints(&self) { define_as_register(self.base.base.base.base.base.p()); }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        Assembler::movq::<Register, Operand>(&*masm, to_register_value_location(Node::result(self)), {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        masm.decl::<Register>(to_register_value_location(Node::result(self))); // Remove receiver.
    }
}

impl RestLength {
    pub unsafe fn set_value_location_constraints(&self) { define_as_register(self.p().cast()); }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let length = to_register_value_location(self.result());
        let mut done = Label::new();
        Assembler::movq::<Register, Operand>(&*masm, length, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        masm.subl::<Register, Immediate>(length, Immediate::new(self.formal_parameter_count().wrapping_add(1)));
        masm.j(Condition::GreaterEqual, done.p(), LabelDistance::Near);
        masm.move_register_i32(length, 0);
        masm.bind(done.p());
        masm.unchecked_smi_tag_int32(length);
    }
}

impl LoadTypedArrayLength {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_as_register(self.p().cast());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let object = to_register_input(self.value_input());
        let result_register = to_register_value_location(self.result());
        if FlagValues::DEBUG_CODE.to_value() {
            masm.cmp_object_type(object, instance_types::JS_TYPED_ARRAY_TYPE, SCRATCH_REGISTER);
        }
        masm.load_bounded_size_from_object(
            result_register,
            object,
            offset_of!(JSArrayBufferView, raw_byte_length) as i32,
        );
        let shift_size = elements_kind_to_shift_size(self.elements_kind);
        if shift_size > 0 {
            // TODO(leszeks): Merge this shift with the one in LoadBoundedSize.
            rt::dcheck!(shift_size == 1 || shift_size == 2 || shift_size == 3);
            masm.shrq_register(result_register, Immediate::new(shift_size));
        }
    }
}

impl CheckJSDataViewBounds {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.index_input());
        let element_size = external_array_element_size(self.element_type);
        if element_size > 1 {
            use_and_clobber_register(self.byte_length_input());
        } else {
            use_register(self.byte_length_input());
        }
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let index = to_register_input(self.index_input());
        let byte_length = to_register_input(self.byte_length_input());
        let element_size = external_array_element_size(self.element_type);
        if element_size > 1 {
            masm.subq_ps::<Register, Immediate>(byte_length, Immediate::new(element_size - 1));
            masm.emit_eager_deopt_if(Condition::Negative, DeoptimizeReason::OutOfBounds, self.p());
        }
        masm.sign_extend32_to64_bits(index, index);
        Assembler::cmpq::<Register, Register>(&*masm, index, byte_length);
        masm.emit_eager_deopt_if(Condition::AboveEqual, DeoptimizeReason::OutOfBounds, self.p());
    }
}

impl CheckedObjectToIndex {
    pub unsafe fn max_call_stack_args(&self) -> i32 { MacroAssembler::argument_stack_slots_for_c_function_call(1) }
}

impl CheckedIntPtrToInt32 {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let input_reg = to_register_input(self.value_input());
        // Copy input(32 bit signed) to scratch. Is input equal(64 bit) to scratch?
        masm.movsxlq(SCRATCH_REGISTER, input_reg);
        Assembler::cmpq::<Register, Register>(&*masm, SCRATCH_REGISTER, input_reg);
        masm.emit_eager_deopt_if(Condition::NotEqual, DeoptimizeReason::NotInt32, self.p());
    }
}

impl CheckFloat64SameValue {
    pub unsafe fn set_value_location_constraints(&self) { use_register(self.value_input()); }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let fail = masm.get_deopt_label(self.p(), self.deoptimize_reason());
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        let double_scratch = temps.acquire_scratch_double();
        let target = to_double_register_input(self.value_input());
        if self.value().is_nan() {
            masm.jump_if_not_nan(target, fail, LabelDistance::Far);
        } else {
            masm.move_xmm_register_xmm_register_float64(double_scratch, self.value());
            masm.compare_float64_and_jump_if(
                double_scratch,
                target,
                Condition::NOT_EQUAL,
                fail,
                fail,
                LabelDistance::Far,
            );
            if self.value().get_scalar() == 0.0 {
                // If value is +0.0 or -0.0.
                let scratch = temps.acquire_scratch();
                Assembler::movq_register_xmm_register(&*masm, scratch, target);
                masm.testq_register::<Register>(scratch, scratch);
                masm.jump_if(
                    if self.value().get_bits() == 0 { Condition::NOT_EQUAL } else { Condition::EQUAL },
                    fail,
                    LabelDistance::Far,
                );
            }
        }
    }
}

impl BuiltinStringFromCharCode {
    pub unsafe fn max_call_stack_args(&self) -> i32 {
        StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_stack_parameter_count::<
            1,
            FirstInvalidRegisterHelper_2<1>,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            AllocateDescriptor,
            { MAX_REGISTER_PARAMS },
        >()
    }

    pub unsafe fn set_value_location_constraints(&self) {
        if self.char_code_input().node().is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>() {
            use_any(self.char_code_input());
        } else {
            use_and_clobber_register(self.char_code_input());
            NodeBase::set_temporaries_needed(self, 1);
        }
        define_as_register(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let result_string = to_register_value_location(Node::result(self));
        let constant = self
            .char_code_input()
            .node()
            .try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>();
        if !constant.is_null() {
            let char_code = (constant.value() & 0xFFFF) as u32;
            if char_code <= String::MAX_ONE_BYTE_CHAR_CODE as u32 {
                masm.load_single_character_string(result_string, char_code as i32);
            } else {
                masm.allocate_two_byte_string(*NodeBase::register_snapshot(self), result_string, 1);
                masm.movw_operand_immediate(
                    field_operand(result_string, SeqTwoByteString::offset_of_data_start()),
                    Immediate::new(char_code as i32),
                );
            }
        } else {
            rt::object!(temps = TemporaryRegisterScope::construct(masm));
            let scratch = temps.acquire();
            let char_code = to_register_input(self.char_code_input());
            masm.string_from_char_code(
                *NodeBase::register_snapshot(self),
                Ptr::null(),
                result_string,
                char_code,
                scratch,
                CharCodeMaskMode::MustApplyMask,
            );
        }
    }
}

impl Int32Add {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
            // DCHECK(right_const);
            masm.addl::<Register, Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.addl::<Register, Register>(left, right);
        }
    }
}

impl Int32Subtract {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
            // DCHECK(right_const);
            masm.subl::<Register, Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.subl::<Register, Register>(left, right);
        }
    }
}

impl Int32Multiply {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
            define_as_register(self.base.base.base.base.base.base.p());
        } else {
            use_register(self.right_input());
            define_same_as_first(self.base.base.base.base.base.base.p());
        }
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        let result = to_register_value_location(Node::result(self));
        let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
        if right_const.to_bool() {
            masm.imull_register_with_2_ps_register(result, left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            // DCHECK_EQ(result, left);
            masm.imull_register_with_ps_register(left, right);
        }
    }
}

impl Int32MultiplyOverflownBits {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        // TODO(victorgomes): Ideally we would like to have UseFixedAndClobber(rax),
        // but we don't support that yet.
        if NodeBase::try_get_int32_constant_input(self, Self::RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_as_fixed(self.base.base.base.base.base.p(), RDX); // imull returns high bits in rdx.
        NodeBase::require_specific_temporary(self, RAX);
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        // DCHECK_EQ(to_register(result()), rdx);
        let right_const = NodeBase::try_get_int32_constant_input(self, Self::RIGHT_INDEX);
        if right_const.to_bool() {
            masm.movl::<Register, Immediate>(RAX, Immediate::new(*right_const.deref_mut()));
        } else {
            masm.movl::<Register, Register>(RAX, to_register_input(self.right_input()));
        }
        masm.imull_register(left);
    }
}

impl Int32Divide {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_as_fixed(self.base.base.base.base.base.base.p(), RAX);
        // rax,rdx are clobbered by idiv.
        NodeBase::require_specific_temporary(self, RAX);
        NodeBase::require_specific_temporary(self, RDX);
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        let mut right = to_register_input(self.right_input());
        let mut do_division = ZoneLabelRef::from_maglev_assembler(masm);
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        // TODO(leszeks): peephole optimise division by a constant.

        masm.movl::<Register, Register>(RAX, left);
        masm.testl::<Register, Register>(right, right);
        masm.jump_to_deferred_if::<usize, usize, u8, _, _, _, Register>(
            Condition::LessEqual,
            Some(|masm: *mut MaglevAssembler, do_division: usize, done: usize, right: u8| {
                let masm = Ptr::new(masm);
                let mut do_division: ZoneLabelRef = rt::same_bytes(do_division);
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut right: Register = rt::same_bytes(right);
                let mut right_is_neg = Label::new();
                // Truncated value of anything divided by 0 is 0.
                masm.j(Condition::NotEqual, right_is_neg.p(), LabelDistance::Far);
                masm.xorl_register::<Register>(RAX, RAX);
                masm.jmp(done.deref(), LabelDistance::Far);
                // Return -left if right = -1.
                // This avoids a hardware exception if left = INT32_MIN.
                // Int32Divide returns a truncated value and according to
                // ecma262#sec-toint32, the truncated value of INT32_MIN
                // is INT32_MIN.
                masm.bind(right_is_neg.p());
                masm.cmpl::<Register, Immediate>(right, Immediate::new(-1));
                masm.j(Condition::NotEqual, do_division.deref(), LabelDistance::Far);
                masm.negl(RAX);
                masm.jmp(done.deref(), LabelDistance::Far);
            }),
            do_division.p(),
            done.p(),
            right.p(),
        );
        masm.bind(do_division.deref());
        masm.cdq(); // Sign extend eax into edx.
        masm.idivl(right);
        masm.bind(done.deref());
    }
}

impl Int32AddWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, RIGHT_INDEX);
            // DCHECK(right_const);
            masm.addl::<Register, Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.addl::<Register, Register>(left, right);
        }
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        // DCHECK_REGLIST_EMPTY(RegList{left} & GetGeneralRegistersUsedAsInputs(eager_deopt_info()));
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
    }
}

impl Int32SubtractWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, RIGHT_INDEX);
            // DCHECK(right_const);
            masm.subl::<Register, Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.subl::<Register, Register>(left, right);
        }
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        // DCHECK_REGLIST_EMPTY(RegList{left} & GetGeneralRegistersUsedAsInputs(eager_deopt_info()));
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
    }
}

impl Int32MultiplyWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
        NodeBase::set_temporaries_needed(self, 1);
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let result = to_register_value_location(Node::result(self));
        let right = to_register_input(self.right_input());
        // DCHECK_EQ(result, to_register(left_input()));
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        let saved_left = temps.acquire();
        masm.movl::<Register, Register>(saved_left, result);
        // TODO(leszeks): peephole optimise multiplication by a constant.
        masm.imull_register_with_ps_register(result, right);
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        // DCHECK_REGLIST_EMPTY(RegList{saved_left, result} & GetGeneralRegistersUsedAsInputs(eager_deopt_info()));
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
        // If the result is zero, check if either lhs or rhs is negative.
        let mut end = Label::new();
        masm.cmp(result, 0);
        masm.j(Condition::NOT_ZERO, end.p(), LabelDistance::Far);
        masm.orl_register::<Register>(saved_left, right);
        masm.cmp(saved_left, 0);
        // If one of them is negative, we must have a -0 result, which is non-int32,
        // so deopt.
        // TODO(leszeks): Consider splitting these deopts to have distinct deopt
        // reasons. Otherwise, the reason has to match the above.
        masm.emit_eager_deopt_if(Condition::Negative, DeoptimizeReason::Overflow, self.p());
        masm.bind(end.p());
    }
}

impl Int32ModulusWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_and_clobber_register(self.right_input());
        define_as_fixed(self.base.base.base.base.base.base.p(), RDX);
        // rax,rdx are clobbered by div.
        NodeBase::require_specific_temporary(self, RAX);
        NodeBase::require_specific_temporary(self, RDX);
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        // If are_aliased(lhs, rhs):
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

        let mut lhs = to_register_input(self.left_input());
        let mut rhs = to_register_input(self.right_input());
        if lhs.eq(rhs.base) {
            // For the modulus algorithm described above, lhs and rhs must not alias
            // each other.
            masm.testl::<Register, Register>(lhs, lhs);
            // TODO(victorgomes): This ideally should be kMinusZero, but Maglev only
            // allows one deopt reason per IR.
            masm.emit_eager_deopt_if(Condition::Negative, DEOPT_REASON, self.p());
            masm.move_register_i32(to_register_value_location(Node::result(self)), 0);
            return;
        }
        // DCHECK(!are_aliased(lhs, rhs, rax, rdx));
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        let mut rhs_checked = ZoneLabelRef::from_maglev_assembler(masm);
        masm.cmp(rhs, 0);
        masm.jump_to_deferred_if::<usize, u8, *mut Self, _, _, Ptr<Self>, Self>(
            Condition::LessEqual,
            Some(move |masm: *mut MaglevAssembler, rhs_checked: usize, rhs: u8, node: *mut Self| {
                let masm = Ptr::new(masm);
                let mut rhs_checked: ZoneLabelRef = rt::same_bytes(rhs_checked);
                let mut rhs: Register = rt::same_bytes(rhs);
                let node = Ptr::new(node);
                masm.negl(rhs);
                masm.j(Condition::NOT_ZERO, rhs_checked.deref(), LabelDistance::Far);
                masm.emit_eager_deopt(node, DEOPT_REASON);
            }),
            rhs_checked.p(),
            rhs.p(),
            Ptr::to(&mut { self.p() }),
        );
        masm.bind(rhs_checked.deref());
        masm.cmp(lhs, 0);
        masm.jump_to_deferred_if_condition::<usize, u8, u8, *mut Self, _, _, _, Ptr<Self>, Register, Register, Self>(
            Condition::Less,
            Some(move |masm: *mut MaglevAssembler, done: usize, lhs: u8, rhs: u8, node: *mut Self| {
                let masm = Ptr::new(masm);
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut lhs: Register = rt::same_bytes(lhs);
                let mut rhs: Register = rt::same_bytes(rhs);
                let node = Ptr::new(node);
                // `divl(divisor)` divides rdx:rax by the divisor and stores the
                // quotient in rax, the remainder in rdx.
                masm.movl::<Register, Register>(RAX, lhs);
                masm.negl(RAX);
                masm.xorl_register::<Register>(RDX, RDX);
                masm.divl(rhs);
                masm.negl(RDX);
                masm.j(Condition::NOT_ZERO, done.deref(), LabelDistance::Far);
                // TODO(victorgomes): This ideally should be kMinusZero, but Maglev only
                // allows one deopt reason per IR.
                masm.emit_eager_deopt(node, DEOPT_REASON);
            }),
            done.p(),
            lhs.p(),
            rhs.p(),
            Ptr::to(&mut { self.p() }),
        );
        let mut rhs_not_power_of_2 = Label::new();
        let mask = RAX;
        masm.leal(mask, {
            rt::local!(v = Operand::construct(rhs, -1));
            *v
        });
        masm.testl::<Register, Register>(rhs, mask);
        masm.j(Condition::NOT_ZERO, rhs_not_power_of_2.p(), LabelDistance::Near);
        // {rhs} is power of 2.
        masm.andl_register::<Register>(mask, lhs);
        masm.movl::<Register, Register>(to_register_value_location(Node::result(self)), mask);
        masm.jmp(done.deref(), LabelDistance::Near);
        masm.bind(rhs_not_power_of_2.p());
        // `divl(divisor)` divides rdx:rax by the divisor and stores the
        // quotient in rax, the remainder in rdx.
        masm.movl::<Register, Register>(RAX, lhs);
        masm.xorl_register::<Register>(RDX, RDX);
        masm.divl(rhs);
        // Result is implicitly written to rdx.
        // DCHECK_EQ(to_register(result()), rdx);
        masm.bind(done.deref());
    }
}

pub const DEOPT_REASON: DeoptimizeReason = DeoptimizeReason::DivisionByZero;

impl Int32DivideWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_as_fixed(self.base.base.base.base.base.base.p(), RAX);
        // rax,rdx are clobbered by idiv.
        NodeBase::require_specific_temporary(self, RAX);
        NodeBase::require_specific_temporary(self, RDX);
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        let mut right = to_register_input(self.right_input());
        masm.movl::<Register, Register>(RAX, left);
        // TODO(leszeks): peephole optimise division by a constant.

        // Sign extend eax into edx.
        masm.cdq();
        // Pre-check for overflow, since idiv throws a division exception on overflow
        // rather than setting the overflow flag. Logic is identical to
        // REDUCE(word_binop_deopt_on_overflow) in machine-lowering-reducer-inl.h

        // Check if {right} is positive (and not zero).
        masm.cmp(right, 0);
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        masm.jump_to_deferred_if::<usize, u8, *mut Self, _, _, Ptr<Self>, Self>(
            Condition::LessEqual,
            Some(|masm: *mut MaglevAssembler, done: usize, right: u8, node: *mut Self| {
                let masm = Ptr::new(masm);
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut right: Register = rt::same_bytes(right);
                let node = Ptr::new(node);
                // {right} is negative or zero.

                // Check if {right} is zero.
                // We've already done the compare and flags won't be cleared yet.
                // TODO(leszeks): Using NotInt32 here, but DivisionByZero would be
                // better. Right now all eager deopts in a node have to be the same --
                // we should allow a node to emit multiple eager deopts with different
                // reasons.
                masm.emit_eager_deopt_if(Condition::Equal, DeoptimizeReason::NotInt32, node);
                // Check if {left} is zero, as that would produce minus zero. Left is in
                // rax already.
                masm.cmp(RAX, 0);
                // TODO(leszeks): Better DeoptimizeReason = kMinusZero.
                masm.emit_eager_deopt_if(Condition::ZERO, DeoptimizeReason::NotInt32, node);
                // Check if {left} is MIN_INT and {right} is -1, in which case we'd have
                // to return -kMinInt, which is not representable as Int32.
                masm.cmpl::<Register, Immediate>(RAX, Immediate::new(MIN_INT));
                masm.j(Condition::NotEqual, done.deref(), LabelDistance::Far);
                masm.cmpl::<Register, Immediate>(right, Immediate::new(-1));
                masm.j(Condition::NotEqual, done.deref(), LabelDistance::Far);
                // TODO(leszeks): Better DeoptimizeReason = kOverflow, but
                // eager_deopt_info is already configured as NotInt32.
                masm.emit_eager_deopt(node, DeoptimizeReason::NotInt32);
            }),
            done.p(),
            right.p(),
            Ptr::to(&mut { self.p() }),
        );
        masm.bind(done.deref());
        // Perform the actual integer division.
        masm.idivl(right);
        // Check that the remainder is zero.
        masm.cmp(RDX, 0);
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        // DCHECK_REGLIST_EMPTY(RegList{rax, rdx} & GetGeneralRegistersUsedAsInputs(eager_deopt_info()));
        masm.emit_eager_deopt_if(Condition::NOT_ZERO, DeoptimizeReason::NotInt32, self.p());
        // DCHECK_EQ(to_register(result()), rax);
    }
}

impl Int32BitwiseAnd {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
            // DCHECK(right_const);
            masm.andl_register::<Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.andl_register::<Register>(left, right);
        }
    }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }
}

impl Int32BitwiseOr {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
            // DCHECK(right_const);
            masm.orl_register::<Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.orl_register::<Register>(left, right);
        }
    }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }
}

impl Int32BitwiseXor {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        if !self.right_input().operand().is_register() {
            let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
            // DCHECK(right_const);
            masm.xorl_register::<Immediate>(left, Immediate::new(*right_const.deref_mut()));
        } else {
            let right = to_register_input(self.right_input());
            masm.xorl_register::<Register>(left, right);
        }
    }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_register(self.right_input());
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }
}

impl Int32ShiftLeft {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
        if right_const.to_bool() {
            // DCHECK(right_const);
            let right = *right_const.deref_mut() & 31;
            if right != 0 {
                masm.shll_register(left, Immediate::new(right));
            }
        } else {
            // DCHECK_EQ(rcx, to_register(right_input()));
            masm.shll_cl_register(left);
        }
    }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_fixed(self.right_input(), RCX);
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }
}

impl Int32ShiftRight {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        let right_const = NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX);
        if right_const.to_bool() {
            // DCHECK(right_const);
            let right = *right_const.deref_mut() & 31;
            if right != 0 {
                masm.sarl_register(left, Immediate::new(right));
            }
        } else {
            // DCHECK_EQ(rcx, to_register(right_input()));
            masm.sarl_cl_register(left);
        }
    }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, INT32_BINARY_NODE_RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_fixed(self.right_input(), RCX);
        }
        define_same_as_first(self.base.base.base.base.base.base.p());
    }
}

impl Int32ShiftRightLogical {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_register_input(self.left_input());
        let right_const = NodeBase::try_get_int32_constant_input(self, Self::RIGHT_INDEX);
        if right_const.to_bool() {
            // DCHECK(right_const);
            let right = *right_const.deref_mut() & 31;
            if right != 0 {
                masm.shrl_register(left, Immediate::new(right));
            }
        } else {
            // DCHECK_EQ(rcx, to_register(right_input()));
            masm.shrl_cl_register(left);
        }
    }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        if NodeBase::try_get_int32_constant_input(self, Self::RIGHT_INDEX).to_bool() {
            use_any(self.right_input());
        } else {
            use_fixed(self.right_input(), RCX);
        }
        define_same_as_first(self.base.base.base.base.base.p());
    }
}

impl Int32Increment {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        masm.incl::<Register>(to_register_input(self.value_input()));
    }
}

impl Int32Decrement {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        masm.decl::<Register>(to_register_input(self.value_input()));
    }
}

impl Int32IncrementWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_register_input(self.value_input());
        masm.incl::<Register>(value);
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
    }
}

impl Int32DecrementWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_register_input(self.value_input());
        masm.decl::<Register>(value);
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
    }
}

impl Int32NegateWithOverflow {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_register_input(self.value_input());
        // Deopt when the result would be -0.
        masm.testl::<Register, Register>(value, value);
        masm.emit_eager_deopt_if(Condition::ZERO, DeoptimizeReason::Overflow, self.p());
        masm.negl(value);
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
    }
}

impl Int32AbsWithOverflow {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_register_value_location(Node::result(self));
        let mut done = Label::new();
        masm.cmp(value, 0);
        masm.j(Condition::GreaterEqual, done.p(), LabelDistance::Far);
        masm.negl(value);
        masm.emit_eager_deopt_if(Condition::Overflow, DeoptimizeReason::Overflow, self.p());
        masm.bind(done.p());
    }
}

impl Int32BitwiseNot {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_register_input(self.value_input());
        masm.notl_register(value);
    }
}

impl Float64Add {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_double_register_input(self.left_input());
        let right = to_double_register_input(self.right_input());
        masm.addsd::<XMMRegister>(left, right);
    }
}

impl Float64Subtract {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_double_register_input(self.left_input());
        let right = to_double_register_input(self.right_input());
        masm.subsd(left, right);
    }
}

impl Float64Multiply {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_double_register_input(self.left_input());
        let right = to_double_register_input(self.right_input());
        masm.mulsd(left, right);
    }
}

impl Float64Divide {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let left = to_double_register_input(self.left_input());
        let right = to_double_register_input(self.right_input());
        masm.divsd(left, right);
    }
}

impl Float64Modulus {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        NodeBase::require_specific_temporary(self, RAX);
        NodeBase::set_double_temporaries_needed(self, 1);
        define_as_register(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let mut left = to_double_register_input(self.left_input());
        let mut right = to_double_register_input(self.right_input());
        let mut result_reg = to_double_register_value_location(Node::result(self));
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        let slow = masm.make_deferred_code_xmm_register(
            GenerateCodeClosure { _empty: 0 },
            left.p(),
            right.p(),
            result_reg.p(),
            done.p(),
        );
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            rt::object!(temps = TemporaryRegisterScope::construct(masm));
            masm.float64_mod_or_jump(result_reg, left, right, RAX, temps.acquire_double(), slow);
        } else {
            masm.jmp(slow, LabelDistance::Far);
        }
        masm.bind(done.deref());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCodeClosure {
    pub _empty: u8,
}

impl GenerateCodeClosure {
    #[inline]
    pub unsafe fn __invoke(
        masm: Ptr<MaglevAssembler>,
        left: XMMRegister,
        right: XMMRegister,
        result_reg: XMMRegister,
        done: ZoneLabelRef,
    ) {
        rt::zeroed!(Self).call(masm, left, right, result_reg, done);
    }

    pub unsafe fn __invoke_plain(p0: *mut MaglevAssembler, p1: u8, p2: u8, p3: u8, p4: usize) {
        Self::__invoke(Ptr::new(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3), rt::same_bytes(p4))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize)> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        &self,
        masm: Ptr<MaglevAssembler>,
        left: XMMRegister,
        right: XMMRegister,
        result_reg: XMMRegister,
        done: ZoneLabelRef,
    ) {
        // Approach copied from code-generator-x64.cc
        // Allocate space to use fld to move the value to the FPU stack.
        masm.allocate_stack_space_i32(DOUBLE_SIZE);
        rt::local!(scratch_stack_space = Operand::construct(RSP, 0));
        masm.movsd::<Operand, XMMRegister>(*scratch_stack_space, right);
        masm.fld_d(*scratch_stack_space);
        masm.movsd::<Operand, XMMRegister>(*scratch_stack_space, left);
        masm.fld_d(*scratch_stack_space);
        // Loop while fprem isn't done.
        let mut mod_loop = Label::new();
        masm.bind(mod_loop.p());
        // This instructions traps on all kinds inputs, but we are assuming the
        // floating point control word is set to ignore them all.
        masm.fprem();
        // The following 2 instruction implicitly use rax.
        masm.fnstsw_ax();
        if CpuFeatures::is_supported(CpuFeature::SAHF) {
            masm.sahf();
        } else {
            masm.shrl_register(RAX, Immediate::new(8));
            masm.andl_register::<Immediate>(RAX, Immediate::new(0xFF));
            masm.pushq(RAX);
            masm.popfq();
        }
        masm.j(Condition::ParityEven, mod_loop.p(), LabelDistance::Far);
        // Move output to stack and clean up.
        masm.fstp(1);
        masm.fstp_d(*scratch_stack_space);
        masm.movsd::<XMMRegister, Operand>(result_reg, *scratch_stack_space);
        masm.addq::<Register, Immediate>(RSP, Immediate::new(DOUBLE_SIZE));
        masm.jmp(done.deref(), LabelDistance::Far);
    }
}

impl Float64Negate {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_double_register_input(self.value_input());
        SharedMacroAssembler::negpd(&*masm, value, value, SCRATCH_REGISTER);
    }
}

impl Float64Abs {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let out = to_double_register_value_location(Node::result(self));
        masm.abspd(out, out, SCRATCH_REGISTER);
    }
}

impl Float64RoundToFloat32 {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let input = to_double_register_input(self.value_input());
        let result = to_double_register_value_location(Node::result(self));
        Assembler::cvtsd2ss(&*masm, result, input);
        Assembler::cvtss2sd(&*masm, result, result);
    }
}

impl Float64Round {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let in_ = to_double_register_input(self.value_input());
        let out = to_double_register_value_location(self.result());
        if matches!(self.kind, Float64RoundKind::Nearest) {
            rt::object!(temps = TemporaryRegisterScope::construct(masm));
            let temp = temps.acquire_double();
            masm.move_2_xmm_registers(temp, in_);
            masm.roundsd::<XMMRegister>(out, in_, RoundingMode::RoundToNearest);
            // RoundToNearest rounds to even on tie, while JS expects it to round
            // towards +Infinity. Fix the difference by checking if we rounded down by
            // exactly 0.5, and if so, round to the other side.
            masm.subsd(temp, out);
            masm.move_xmm_register_xmm_register_f64(SCRATCH_DOUBLE_REG, 0.5);
            let mut done = Label::new();
            masm.ucomisd::<XMMRegister>(temp, SCRATCH_DOUBLE_REG);
            masm.jump_if(Condition::NotEqual, done.p(), LabelDistance::Near);
            // Fix wrong tie-to-even by adding 0.5 twice.
            masm.addsd::<XMMRegister>(out, SCRATCH_DOUBLE_REG);
            masm.addsd::<XMMRegister>(out, SCRATCH_DOUBLE_REG);
            masm.bind(done.p());
        } else if matches!(self.kind, Float64RoundKind::Floor) {
            masm.roundsd::<XMMRegister>(out, in_, RoundingMode::RoundDown);
        } else if matches!(self.kind, Float64RoundKind::Ceil) {
            masm.roundsd::<XMMRegister>(out, in_, RoundingMode::RoundUp);
        } else if matches!(self.kind, Float64RoundKind::Trunc) {
            masm.roundsd::<XMMRegister>(out, in_, RoundingMode::RoundToZero);
        }
    }
}

impl Float64Exponentiate {
    pub unsafe fn max_call_stack_args(&self) -> i32 { MacroAssembler::argument_stack_slots_for_c_function_call(2) }

    pub unsafe fn set_value_location_constraints(&self) {
        use_fixed_xmm_register(self.left_input(), XMM0);
        use_fixed_xmm_register(self.right_input(), XMM1);
        define_same_as_first(self.base.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm.cast()));
        masm.prepare_call_c_function(2, 0);
        masm.call_c_function(ExternalReference::ieee754_pow_function(), 2, SetIsolateDataSlots::Yes, Ptr::null());
    }
}

pub unsafe fn float64_min_max_helper(
    masm: Ptr<MaglevAssembler>,
    left_and_out: XMMRegister,
    right: XMMRegister,
    left_is_min_code: impl Fn() + Copy,
    right_is_min_code: impl Fn() + Copy,
) {
    let mut left_is_min = Label::new();
    let mut right_is_min = Label::new();
    let mut has_nan = Label::new();
    let mut done = Label::new();
    masm.ucomisd::<XMMRegister>(left_and_out, right);
    masm.j(Condition::ParityEven, has_nan.p(), LabelDistance::Far);
    masm.j(Condition::Below, left_is_min.p(), LabelDistance::Near);
    masm.j(Condition::Above, right_is_min.p(), LabelDistance::Near);
    // The values are equal. We still need to handle -0 vs 0.
    masm.movmskpd(SCRATCH_REGISTER, left_and_out);
    masm.testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1)); // Sign bit.
    // If left has sign bit 0, right might still have the sign bit set.
    masm.j(Condition::ZERO, right_is_min.p(), LabelDistance::Near);
    masm.bind(left_is_min.p());
    left_is_min_code();
    masm.jmp(done.p(), LabelDistance::Far);
    masm.bind(right_is_min.p());
    masm.jmp(done.p(), LabelDistance::Far);
    masm.bind(has_nan.p());
    masm.pcmpeqd(left_and_out, left_and_out);
    masm.bind(done.p());
}

pub unsafe fn float64_min_max_helper_2(
    masm: Ptr<MaglevAssembler>,
    left_and_out: XMMRegister,
    right: XMMRegister,
    left_is_min_code: impl Fn() + Copy,
    right_is_min_code: impl Fn() + Copy,
) {
    let mut left_is_min = Label::new();
    let mut right_is_min = Label::new();
    let mut has_nan = Label::new();
    let mut done = Label::new();
    masm.ucomisd::<XMMRegister>(left_and_out, right);
    masm.j(Condition::ParityEven, has_nan.p(), LabelDistance::Far);
    masm.j(Condition::Below, left_is_min.p(), LabelDistance::Near);
    masm.j(Condition::Above, right_is_min.p(), LabelDistance::Near);
    // The values are equal. We still need to handle -0 vs 0.
    masm.movmskpd(SCRATCH_REGISTER, left_and_out);
    masm.testl::<Register, Immediate>(SCRATCH_REGISTER, Immediate::new(1)); // Sign bit.
    // If left has sign bit 0, right might still have the sign bit set.
    masm.j(Condition::ZERO, right_is_min.p(), LabelDistance::Near);
    masm.bind(left_is_min.p());
    masm.jmp(done.p(), LabelDistance::Far);
    masm.bind(right_is_min.p());
    right_is_min_code();
    masm.jmp(done.p(), LabelDistance::Far);
    masm.bind(has_nan.p());
    masm.pcmpeqd(left_and_out, left_and_out);
    masm.bind(done.p());
}

impl Float64Min {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        if self.left_input().node() == self.right_input().node() {
            // DCHECK_EQ(to_double_register(result()), to_double_register(left_input()));
            return;
        }
        let left_and_out = to_double_register_input(self.left_input());
        let right = to_double_register_input(self.right_input());
        // Left is min
        // Right is min
        float64_min_max_helper_2(
            masm,
            left_and_out,
            right,
            || {},
            move || {
                masm.move_2_xmm_registers(left_and_out, right);
            },
        );
    }
}

impl Float64Max {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.left_input());
        use_register(self.right_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        if self.left_input().node() == self.right_input().node() {
            // DCHECK_EQ(to_double_register(result()), to_double_register(left_input()));
            return;
        }
        let left_and_out = to_double_register_input(self.left_input());
        let right = to_double_register_input(self.right_input());
        // Left is min
        // Right is min
        float64_min_max_helper(
            masm,
            left_and_out,
            right,
            move || {
                masm.move_2_xmm_registers(left_and_out, right);
            },
            || {},
        );
    }
}

impl Float64Ieee754Unary {
    pub unsafe fn max_call_stack_args(&self) -> i32 { MacroAssembler::argument_stack_slots_for_c_function_call(1) }

    pub unsafe fn set_value_location_constraints(&self) {
        use_fixed_xmm_register(self.value_input(), XMM0);
        define_same_as_first(self.p().cast());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm.cast()));
        masm.prepare_call_c_function(1, 0);
        masm.call_c_function(self.ieee_function_ref(), 1, SetIsolateDataSlots::Yes, Ptr::null());
    }
}

impl Float64Ieee754Binary {
    pub unsafe fn max_call_stack_args(&self) -> i32 { MacroAssembler::argument_stack_slots_for_c_function_call(2) }

    pub unsafe fn set_value_location_constraints(&self) {
        use_fixed_xmm_register(self.left_input(), XMM0);
        use_fixed_xmm_register(self.right_input(), XMM1);
        define_same_as_first(self.p().cast());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm.cast()));
        masm.prepare_call_c_function(2, 0);
        masm.call_c_function(self.ieee_function_ref(), 2, SetIsolateDataSlots::Yes, Ptr::null());
    }
}

impl Float64Sqrt {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let value = to_double_register_input(self.value_input());
        let result_register = to_double_register_value_location(Node::result(self));
        masm.sqrtsd::<XMMRegister>(result_register, value);
    }
}

impl ChangeFloat64ToHoleyFloat64 {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        // A Float64 value could contain a NaN with the bit pattern that has a special
        // interpretation in the holey_float64 representation, so we need to canicalize
        // those before changing representation.
        masm.canonicalize_nan_with_src(
            to_double_register_value_location(Node::result(self)),
            to_double_register_input(self.value_input()),
        );
    }
}

impl Float64ToSilencedFloat64 {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        // The hole value is a signalling NaN, so just silence it to get the
        // float64 value.
        masm.canonicalize_nan_with_src(
            to_double_register_value_location(Node::result(self)),
            to_double_register_input(self.value_input()),
        );
    }
}

impl UnsafeFloat64ToHoleyFloat64 {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.value_input());
        define_same_as_first(self.base.base.base.base.base.p());
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {}
}

impl ReduceInterruptBudgetType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Loop as i32 || number > Self::Return as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReduceInterruptBudgetType {
    Loop,
    Return,
}

pub unsafe fn handle_interrupts_and_tiering(
    masm: Ptr<MaglevAssembler>,
    done: ZoneLabelRef,
    node: Ptr<Node>,
    type_: ReduceInterruptBudgetType,
) {
    if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
        // The safepoint/interrupt might trigger GC.
        masm.reset_last_young_allocation();
    }
    // Call into the TieringManager. For loops, pass the OSR bytecode offset and
    // define a lazy deopt point since they double as interrupt checks.
    if matches!(type_, ReduceInterruptBudgetType::Loop) {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state = SaveRegisterStateForCall::new(masm, *node.register_snapshot())
        );
        masm.push::<Operand, PushAllHelper<Operand>>({
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        masm.push::<_, PushAllHelper<TaggedSmi>>(Smi::from_int(
            (*node).cast_mut::<ReduceInterruptBudgetForLoop>().osr_offset().to_int(),
        ));
        masm.move_register_heap_object(CONTEXT_REGISTER, Handle_2::from_handle(masm.native_context().object()));
        masm.call_runtime_with_num_args(FunctionId::BytecodeBudgetLoopInterrupt_Maglev, 2);
        save_register_state.define_safepoint_with_lazy_deopt(node.lazy_deopt_info_mut());
    } else {
        rt::dcheck!(matches!(type_, ReduceInterruptBudgetType::Return));
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state = SaveRegisterStateForCall::new(masm, *node.register_snapshot())
        );
        masm.push::<Operand, PushAllHelper<Operand>>({
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        masm.move_register_heap_object(CONTEXT_REGISTER, Handle_2::from_handle(masm.native_context().object()));
        // Note: must not cause a lazy deopt!
        masm.call_runtime_with_num_args(FunctionId::BytecodeBudgetInterrupt_Maglev, 1);
        save_register_state.define_safepoint();
    }
    masm.jmp(done.deref(), LabelDistance::Far);
}

pub unsafe fn handle_interrupts_and_tiering_plain(p0: *mut MaglevAssembler, p1: usize, p2: *mut Node, p3: i32) {
    handle_interrupts_and_tiering(
        Ptr::new(p0),
        rt::same_bytes(p1),
        Ptr::new(p2),
        ReduceInterruptBudgetType::from_raw(p3),
    )
}

pub unsafe fn generate_reduce_interrupt_budget(
    masm: Ptr<MaglevAssembler>,
    mut node: Ptr<Node>,
    feedback_cell: Register,
    mut type_: ReduceInterruptBudgetType,
    amount: i32,
) {
    rt::object!(temps = TemporaryRegisterScope::construct(masm));
    masm.subl::<Operand, Immediate>(
        field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
        Immediate::new(amount),
    );
    let mut done = ZoneLabelRef::from_maglev_assembler(masm);
    masm.jump_to_deferred_if::<usize, *mut Node, i32, _, _, _, ReduceInterruptBudgetType>(
        Condition::Less,
        Some(handle_interrupts_and_tiering_plain),
        done.p(),
        node.p(),
        type_.p(),
    );
    masm.bind(done.deref());
}

impl ReduceInterruptBudgetForLoop {
    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.feedback_cell_input());
        if self.try_osr() {
            NodeBase::set_temporaries_needed(self, 2);
        }
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        generate_reduce_interrupt_budget(
            masm,
            self.base.base.base.base.p(),
            to_register_input(self.feedback_cell_input()),
            ReduceInterruptBudgetType::Loop,
            self.amount(),
        );
        if self.try_osr() {
            masm.try_on_stack_replacement(self.p(), self.feedback_slot());
        }
    }
}

impl ReduceInterruptBudgetForReturn {
    pub unsafe fn max_call_stack_args(&self) -> i32 { 1 }

    pub unsafe fn set_value_location_constraints(&self) {
        use_register(self.feedback_cell_input());
        NodeBase::set_temporaries_needed(self, 1);
    }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        generate_reduce_interrupt_budget(
            masm,
            self.base.base.base.base.p(),
            to_register_input(self.feedback_cell_input()),
            ReduceInterruptBudgetType::Return,
            self.amount(),
        );
    }
}

impl Return {
    /// ---
    /// Control nodes
    /// ---
    pub unsafe fn set_value_location_constraints(&self) { use_fixed(self.value_input(), RETURN_REGISTER0); }

    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        // DCHECK_EQ(to_register(value_input()), RETURN_REGISTER0);
        // Read the formal number of parameters from the top level compilation unit
        // (i.e. the outermost, non inlined function).
        let formal_params_size = masm.compilation_info().toplevel_compilation_unit().parameter_count() as i32;
        // If there are more arguments than parameters, then the number of arguments
        // tells what to drop. Compare while the frame still exists, so that the common
        // case doesn't have to load it.
        let mut drop_dynamic_arg_size = Label::new();
        Assembler::cmpq::<Operand, Immediate>(
            &*masm,
            {
                rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
                *v
            },
            Immediate::new(formal_params_size),
        );
        masm.j(Condition::Greater, drop_dynamic_arg_size.p(), LabelDistance::Near);
        // Leave the frame, and drop receiver + arguments according to static formal
        // arguments size.
        masm.leave_frame(StackFrame::MAGLEV);
        masm.ret_with_bytes_dropped(formal_params_size * SYSTEM_POINTER_SIZE, SCRATCH_REGISTER);
        masm.bind(drop_dynamic_arg_size.p());
        // We're not going to continue execution, so we can use an arbitrary register
        // here instead of relying on temporaries from the register allocator.
        // TODO(leszeks): Consider making this an input into Return to reuse the
        // incoming argc's register (if it's still valid).
        let actual_params_size = R8;
        Assembler::movq::<Register, Operand>(&*masm, actual_params_size, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        masm.leave_frame(StackFrame::MAGLEV);
        // Drop receiver + arguments according to dynamic arguments size.
        masm.drop_arguments_with_scratch(actual_params_size, R9);
        masm.ret();
    }
}

impl LoadDictionaryField {
    pub unsafe fn generate_code(&self, masm: Ptr<MaglevAssembler>, state: Ptr<ProcessingState>) {
        let mut object = to_register_input(self.object_input());
        let mut receiver = to_register_input(self.receiver_input());
        let mut result_reg = to_register_value_location(Node::result(self));
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        let deferred_fallback = masm.make_deferred_code_2::<Ptr<ZoneLabelRef>, Ptr<Register>, usize, *mut Self, u8, u8, u8, _, Ptr<Self>, _, _, _, Self, Register, Register>(Some(|masm: *mut MaglevAssembler, done: usize, node: *mut Self, object: u8, receiver: u8, result_reg: u8| {
            let masm = Ptr::new(masm);
            let mut done: ZoneLabelRef = rt::same_bytes(done);
            let node = Ptr::new(node);
            let mut object: Register = rt::same_bytes(object);
            let mut receiver: Register = rt::same_bytes(receiver);
            let mut result_reg: Register = rt::same_bytes(result_reg);
            {
                // Save live registers so the fast path remains register-allocation
                // friendly.
                let snapshot = *NodeBase::register_snapshot(&*node);
                snapshot.live_registers.clear(result_reg);
                snapshot.live_tagged_registers.clear(result_reg);
                rt::scoped!(SaveRegisterStateForCall, save_register_state = SaveRegisterStateForCall::new(masm, snapshot));
                if node.is_super() {
                    masm.call_builtin_args_feedback_vector::<{ builtin::LoadSuperIC }, _, _, _, _, _>(Ptr::to(&mut node.context_input()), receiver.p(), object.p(), Ptr::to(&mut node.name().object()), Ptr::to(&mut TaggedIndex::from_intptr(node.feedback().index() as isize)), Ptr::to(&mut node.feedback().vector));
                } else {
                    masm.call_builtin_args::<{ builtin::LoadIC }, _, Ptr<Register>, _, _, Handle_2<FeedbackVector>, _, _, ()>(Ptr::to(&mut node.context_input()), object.p(), Ptr::to(&mut node.name().object()), Ptr::to(&mut TaggedIndex::from_intptr(node.feedback().index() as isize)), Ptr::to(&mut node.feedback().vector));
                }
                masm.define_exception_handler_point(node.base.base.base.base.base.base.p());
                save_register_state.define_safepoint_with_lazy_deopt(NodeBase::lazy_deopt_info_mut(&*node));
                masm.move_2_registers(result_reg, RETURN_REGISTER0);
            }
            masm.jump(done.deref(), LabelDistance::Far);
        }), done.p(), Ptr::to(&mut { self.p() }), object.p(), receiver.p(), result_reg.p());
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        let properties = temps.acquire();
        masm.load_tagged_field_register(properties, object, offset_of!(JSReceiver, properties_or_hash) as i32);
        if !false {
            let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX.wrapping_add(
                self.dictionary_index().wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE),
            );
            let max_index =
                entry_index.wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE).wrapping_sub(1);
            let length = temps.acquire();
            masm.movl::<Register, Operand>(length, field_operand(properties, FixedArrayBase::LENGTH_OFFSET));
            masm.cmpl::<Register, Immediate>(length, Immediate::new(max_index));
            masm.j(Condition::BelowEqual, deferred_fallback, LabelDistance::Far);
            let scratch = length;
            let key_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index + ENTRY_KEY_INDEX);
            masm.load_tagged_field_register(scratch, properties, key_offset);
            masm.compare_tagged_and_jump_if_heap_object(
                scratch,
                Handle_2::from_handle(self.name().object()),
                Condition::NOT_EQUAL,
                deferred_fallback,
                LabelDistance::Far,
            );
            masm.load_tagged_field_register(
                scratch,
                properties,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    entry_index.wrapping_add(NameDictionary::ENTRY_DETAILS_INDEX),
                ),
            );
            masm.smi_untag(scratch);
            masm.andl_register::<Immediate>(
                scratch,
                Immediate::new(<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND as i32),
            );
            masm.cmp(scratch, <BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data) as i32);
            masm.j(Condition::NotEqual, deferred_fallback, LabelDistance::Far);
            masm.load_tagged_field_register(
                result_reg,
                properties,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    entry_index.wrapping_add(NameDictionary::ENTRY_VALUE_INDEX),
                ),
            );
        } else {
            unreachable!();
        }
        masm.bind(done.deref());
    }
}
