// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/x64/maglev-ir-x64.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::optional::optional;
use crate::src::base::bit_field::BitField;
use crate::src::base::logging::unreachable;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AllocateDescriptor, FirstInvalidRegisterHelper_2, MAX_REGISTER_PARAMS, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler::{AllowExternalCallThatCantCauseGC, SetIsolateDataSlots};
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssembler, SharedMacroAssemblerBase,
};
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand, RoundingMode};
use crate::src::codegen::x64::macro_assembler_x64::{MacroAssembler, field_operand};
use crate::src::codegen::x64::register_x64::{
    CONTEXT_REGISTER, R8, R9, RAX, RBP, RCX, RDX, RETURN_REGISTER0, RSP, Register, SCRATCH_DOUBLE_REG,
    SCRATCH_REGISTER, XMM0, XMM1, XMMRegister,
};
use crate::src::common::globals::{DOUBLE_SIZE, MIN_INT, SYSTEM_POINTER_SIZE};
use crate::src::common::operation::Operation;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::external_array_element_size;
use crate::src::compiler::heap_refs::{NameRef, NativeContextRef};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::{
    CharCodeMaskMode, MaglevAssembler, SaveRegisterStateForCall, TemporaryRegisterScopeBase, ZoneLabelRef,
};
use crate::src::maglev::maglev_code_gen_state::{
    to_double_register_input, to_double_register_value_location, to_register_input, to_register_value_location,
};
use crate::src::maglev::maglev_code_generator::{GenerateCode, GenerateCode_2};
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph_processor::ProcessingState;
use crate::src::maglev::maglev_ir::{
    ArgumentsLength, BuiltinStringFromCharCode, ChangeFloat64ToHoleyFloat64, CheckFloat64SameValue,
    CheckJSDataViewBounds, CheckedIntPtrToInt32, CheckedObjectToIndex, Float64Abs, Float64Add, Float64BinaryNode,
    Float64BinaryNodeWithCall, Float64Divide, Float64Exponentiate, Float64Ieee754Binary, Float64Ieee754Unary,
    Float64Max, Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundKind,
    Float64RoundToFloat32, Float64Sqrt, Float64Subtract, Float64ToSilencedFloat64, INT32_BINARY_NODE_RIGHT_INDEX,
    InlinedAllocation, Input, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow, Int32BinaryNode,
    Int32BinaryWithOverflowNode, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Constant,
    Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32Unary, Int32UnaryWithOverflowNode, LoadDictionaryField,
    LoadTypedArrayLength, Node, NodeBase, RIGHT_INDEX, ReduceInterruptBudgetForLoop, ReduceInterruptBudgetForReturn,
    RestLength, Return, UnsafeFloat64ToHoleyFloat64, define_as_fixed, define_as_register, define_same_as_first,
    use_and_clobber_register, use_any, use_fixed, use_fixed_xmm_register, use_register,
};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::{
    MaxCallStackArgs_2, MaxCallStackArgs_3, MaxCallStackArgs_5,
};
use crate::src::maglev::x64::maglev_assembler_x64::TemporaryRegisterScope;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::elements_kind_to_shift_size;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, HashTable};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSArrayBufferView;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyKind;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqTwoByteString, String};
use crate::src::objects::tagged::{TaggedSmi, TaggedTaggedIndex};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::boxed_float::Float64;
use rt::offset_of;

impl InlinedAllocation {
    // ---
    // Nodes
    // ---

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::allocation_block_input_mut(this));
        if Self::offset(this) == 0 {
            define_same_as_first(&raw mut (*this).base.base.base.base.base);
        } else {
            define_as_register(&raw mut (*this).base.base.base.base.base);
        }
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        if Self::offset(this) != 0 {
            Assembler::leaq(
                masm as *mut Assembler,
                to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base)),
                {
                    rt::local!(
                        v = Operand::construct(
                            to_register_input(Self::allocation_block_input_mut(this)),
                            Self::offset(this)
                        )
                    );
                    *v
                },
            );
        }
    }
}

rt::forward!(InlinedAllocation as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl ArgumentsLength {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        define_as_register(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        Assembler::movq::<Register, Operand>(
            masm as *mut Assembler,
            to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base)),
            {
                rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
                *v
            },
        );
        Assembler::decl::<Register>(
            masm as *mut Assembler,
            to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base)),
        ); // Remove receiver.
    }
}

rt::forward!(ArgumentsLength as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl RestLength {
    pub unsafe fn set_value_location_constraints(this: *mut Self) { define_as_register(this as *mut Node); }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let length = to_register_value_location(Node::result(this as *mut Node));
        let mut done = Label::new();
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, length, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        Assembler::subl::<Register, Immediate>(
            masm as *mut Assembler,
            length,
            Immediate::new(Self::formal_parameter_count(this).wrapping_add(1)),
        );
        Assembler::j(masm as *mut Assembler, Condition::GreaterEqual, &raw mut done, LabelDistance::Near);
        MaglevAssembler::move_register_i32(masm, length, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        MaglevAssembler::unchecked_smi_tag_int32(masm, length);
    }
}

rt::forward!(RestLength as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl LoadTypedArrayLength {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_as_register(this as *mut Node);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let object = to_register_input(Self::value_input(this));
        let result_register = to_register_value_location(Node::result(this as *mut Node));
        if FlagValues::DEBUG_CODE.to_bool() {
            MacroAssembler::cmp_object_type(
                masm as *mut MacroAssembler,
                object,
                instance_types::JS_TYPED_ARRAY_TYPE,
                SCRATCH_REGISTER,
            );
        }
        MaglevAssembler::load_bounded_size_from_object(
            masm,
            result_register,
            object,
            offset_of!(JSArrayBufferView, raw_byte_length) as i32,
        );
        let shift_size = elements_kind_to_shift_size((*this).elements_kind);
        if shift_size > 0 {
            // TODO(leszeks): Merge this shift with the one in LoadBoundedSize.
            Assembler::shrq_register(masm as *mut Assembler, result_register, Immediate::new(shift_size));
        }
    }
}

rt::forward!(LoadTypedArrayLength as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl CheckJSDataViewBounds {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::index_input(this));
        let element_size = external_array_element_size((*this).element_type);
        if element_size > 1 {
            use_and_clobber_register(Self::byte_length_input(this));
        } else {
            use_register(Self::byte_length_input(this));
        }
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let index = to_register_input(Self::index_input(this));
        let byte_length = to_register_input(Self::byte_length_input(this));
        let element_size = external_array_element_size((*this).element_type);
        if element_size > 1 {
            Assembler::subq_ps::<Register, Immediate>(
                masm as *mut Assembler,
                byte_length,
                Immediate::new(element_size - 1),
            );
            MaglevAssembler::emit_eager_deopt_if::<Self>(
                masm,
                Condition::Negative,
                DeoptimizeReason::OutOfBounds,
                this,
            );
        }
        MaglevAssembler::sign_extend32_to64_bits(masm, index, index);
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, index, byte_length);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::AboveEqual, DeoptimizeReason::OutOfBounds, this);
    }
}

rt::forward!(CheckJSDataViewBounds as GenerateCode_2: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl CheckedObjectToIndex {
    pub unsafe fn max_call_stack_args(this: *const Self) -> i32 {
        MacroAssembler::argument_stack_slots_for_c_function_call(1)
    }
}

rt::forward!(CheckedObjectToIndex as MaxCallStackArgs_5: max_call_stack_args(this: *const Self) -> i32 = Self::max_call_stack_args);

impl CheckedIntPtrToInt32 {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let input_reg = to_register_input(Self::value_input(this));
        // Copy input(32 bit signed) to scratch. Is input equal(64 bit) to scratch?
        Assembler::movsxlq(masm as *mut Assembler, SCRATCH_REGISTER, input_reg);
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, SCRATCH_REGISTER, input_reg);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::NotEqual, DeoptimizeReason::NotInt32, this);
    }
}

rt::forward!(CheckedIntPtrToInt32 as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl CheckFloat64SameValue {
    pub unsafe fn set_value_location_constraints(this: *mut Self) { use_register(Self::value_input(this)); }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let fail = MaglevAssembler::get_deopt_label::<Self>(masm, this, Self::deoptimize_reason(this));
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        let double_scratch = TemporaryRegisterScope::acquire_scratch_double(temps);
        let target = to_double_register_input(Self::value_input(this));
        if Float64::is_nan(&Self::value(this)) {
            MaglevAssembler::jump_if_not_nan(masm, target, fail, LabelDistance::Far);
        } else {
            MaglevAssembler::move_xmm_register_xmm_register_float64(masm, double_scratch, Self::value(this));
            MaglevAssembler::compare_float64_and_jump_if(
                masm,
                double_scratch,
                target,
                Condition::NOT_EQUAL,
                fail,
                fail,
                LabelDistance::Far,
            );
            if Float64::get_scalar(&Self::value(this)) == 0.0 {
                // If value is +0.0 or -0.0.
                let scratch = TemporaryRegisterScope::acquire_scratch(temps);
                Assembler::movq_register_xmm_register(masm as *mut Assembler, scratch, target);
                Assembler::testq_register::<Register>(masm as *mut Assembler, scratch, scratch);
                MaglevAssembler::jump_if(
                    masm,
                    if Self::value(this).get_bits() == 0 { Condition::NOT_EQUAL } else { Condition::EQUAL },
                    fail,
                    LabelDistance::Far,
                );
            }
        }
    }
}

rt::forward!(CheckFloat64SameValue as GenerateCode_2: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl BuiltinStringFromCharCode {
    pub unsafe fn max_call_stack_args(this: *const Self) -> i32 {
        StaticCallInterfaceDescriptor::<AllocateDescriptor>::get_stack_parameter_count::<
            1,
            FirstInvalidRegisterHelper_2<1>,
            (),
            0,
            (),
            0,
            (),
            0,
            (),
            0,
            (),
            0,
            AllocateDescriptor,
            { MAX_REGISTER_PARAMS },
        >()
    }
}

rt::forward!(BuiltinStringFromCharCode as MaxCallStackArgs_2: max_call_stack_args(this: *const Self) -> i32 = Self::max_call_stack_args);

impl BuiltinStringFromCharCode {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        if NodeBase::is::<{ NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(
            &raw const (*Self::char_code_input(this).node()).base.base,
        ) {
            use_any(Self::char_code_input(this));
        } else {
            use_and_clobber_register(Self::char_code_input(this));
            NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base.base, 1);
        }
        define_as_register(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let result_string = to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base));
        let constant = NodeBase::try_cast_mut::<Int32Constant, { NodeBase::OPCODE_OF_INT32_CONSTANT as u16 }>(
            &raw mut (*Self::char_code_input(this).node()).base.base,
        );
        if !constant.is_null() {
            let char_code = (Int32Constant::value(constant) & 0xFFFF) as u32;
            if char_code <= String::MAX_ONE_BYTE_CHAR_CODE as u32 {
                MaglevAssembler::load_single_character_string(masm, result_string, char_code as i32);
            } else {
                MaglevAssembler::allocate_two_byte_string(
                    masm,
                    *NodeBase::register_snapshot(&raw const (*this).base.base.base.base.base.base),
                    result_string,
                    1,
                );
                Assembler::movw_operand_immediate(
                    masm as *mut Assembler,
                    field_operand(result_string, SeqTwoByteString::offset_of_data_start()),
                    Immediate::new(char_code as i32),
                );
            }
        } else {
            rt::object!(temps = TemporaryRegisterScope::construct(masm));
            let scratch = TemporaryRegisterScopeBase::acquire(temps as *mut TemporaryRegisterScopeBase);
            let char_code = to_register_input(Self::char_code_input(this));
            MaglevAssembler::string_from_char_code(
                masm,
                *NodeBase::register_snapshot(&raw const (*this).base.base.base.base.base.base),
                std::ptr::null_mut::<Label>(),
                result_string,
                char_code,
                scratch,
                CharCodeMaskMode::MustApplyMask,
            );
        }
    }
}

rt::forward!(BuiltinStringFromCharCode as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32Add {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::Add as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Add as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Add as u8 }>,
            ));
        } else {
            use_register(Int32BinaryNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Add as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::Add as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Add as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Add as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                INT32_BINARY_NODE_RIGHT_INDEX,
            );
            Assembler::addl::<Register, Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Add as u8 }>,
            ));
            Assembler::addl::<Register, Register>(masm as *mut Assembler, left, right);
        }
    }
}

rt::forward!(Int32Add as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32Subtract {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::Subtract as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Subtract as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Subtract as u8 }>,
            ));
        } else {
            use_register(Int32BinaryNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Subtract as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::Subtract as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Subtract as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Subtract as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                INT32_BINARY_NODE_RIGHT_INDEX,
            );
            Assembler::subl::<Register, Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Subtract as u8 }>,
            ));
            Assembler::subl::<Register, Register>(masm as *mut Assembler, left, right);
        }
    }
}

rt::forward!(Int32Subtract as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32Multiply {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::Multiply as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Multiply as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::Multiply as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Multiply as u8 }>,
            ));
            define_as_register(&raw mut (*this).base.base.base.base.base.base);
        } else {
            use_register(Int32BinaryNode::<Self, { Operation::Multiply as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Multiply as u8 }>,
            ));
            define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
        }
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::Multiply as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Multiply as u8 }>,
        ));
        let result = to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base.base));
        let mut right_const = NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        );
        if right_const.to_bool() {
            Assembler::imull_register_with_2_ps_register(
                masm as *mut Assembler,
                result,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryNode::<Self, { Operation::Multiply as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::Multiply as u8 }>,
            ));
            Assembler::imull_register_with_ps_register(masm as *mut Assembler, left, right);
        }
    }
}

rt::forward!(Int32Multiply as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32MultiplyOverflownBits {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::left_input(this));
        // TODO(victorgomes): Ideally we would like to have UseFixedAndClobber(rax),
        // but we don't support that yet.
        if NodeBase::try_get_int32_constant_input(&raw mut (*this).base.base.base.base.base.base, Self::RIGHT_INDEX)
            .to_bool()
        {
            use_any(Self::right_input(this));
        } else {
            use_register(Self::right_input(this));
        }
        define_as_fixed(&raw mut (*this).base.base.base.base.base, RDX); // imull returns high bits in rdx.
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base, RAX);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Self::left_input(this));
        let mut right_const =
            NodeBase::try_get_int32_constant_input(&raw mut (*this).base.base.base.base.base.base, Self::RIGHT_INDEX);
        if right_const.to_bool() {
            Assembler::movl::<Register, Immediate>(
                masm as *mut Assembler,
                RAX,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            Assembler::movl::<Register, Register>(
                masm as *mut Assembler,
                RAX,
                to_register_input(Self::right_input(this)),
            );
        }
        Assembler::imull_register(masm as *mut Assembler, left);
    }
}

rt::forward!(Int32MultiplyOverflownBits as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32Divide {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::Divide as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        use_register(Int32BinaryNode::<Self, { Operation::Divide as u8 }>::right_input(
            this as *mut Int32BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        define_as_fixed(&raw mut (*this).base.base.base.base.base.base, RAX);
        // rax,rdx are clobbered by idiv.
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RAX);
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RDX);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::Divide as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        let mut right = to_register_input(Int32BinaryNode::<Self, { Operation::Divide as u8 }>::right_input(
            this as *mut Int32BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        let mut do_division = ZoneLabelRef::from_maglev_assembler(masm);
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        // TODO(leszeks): peephole optimise division by a constant.

        Assembler::movl::<Register, Register>(masm as *mut Assembler, RAX, left);
        Assembler::testl::<Register, Register>(masm as *mut Assembler, right, right);
        MaglevAssembler::jump_to_deferred_if::<usize, usize, u8, ZoneLabelRef, ZoneLabelRef, Register, Register>(
            masm,
            Condition::LessEqual,
            Some(|masm: *mut MaglevAssembler, do_division: usize, done: usize, right: u8| {
                let mut do_division: ZoneLabelRef = rt::same_bytes(do_division);
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut right: Register = rt::same_bytes(right);
                let mut right_is_neg = Label::new();
                // Truncated value of anything divided by 0 is 0.
                Assembler::j(masm as *mut Assembler, Condition::NotEqual, &raw mut right_is_neg, LabelDistance::Far);
                Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
                Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
                // Return -left if right = -1.
                // This avoids a hardware exception if left = INT32_MIN.
                // Int32Divide returns a truncated value and according to
                // ecma262#sec-toint32, the truncated value of INT32_MIN
                // is INT32_MIN.
                Assembler::bind(masm as *mut Assembler, &raw mut right_is_neg);
                Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, right, Immediate::new(-1));
                Assembler::j(
                    masm as *mut Assembler,
                    Condition::NotEqual,
                    ZoneLabelRef::deref(&raw mut do_division),
                    LabelDistance::Far,
                );
                Assembler::negl(masm as *mut Assembler, RAX);
                Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
            }),
            &raw mut do_division,
            &raw mut done,
            &raw mut right,
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut do_division));
        Assembler::cdq(masm as *mut Assembler); // Sign extend eax into edx.
        Assembler::idivl(masm as *mut Assembler, right);
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

rt::forward!(Int32Divide as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32AddWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Add as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Add as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(&raw mut (*this).base.base.base.base.base.base.base, RIGHT_INDEX)
            .to_bool()
        {
            use_any(Int32BinaryWithOverflowNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Add as u8 }>,
            ));
        } else {
            use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Add as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Add as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Add as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryWithOverflowNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Add as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                RIGHT_INDEX,
            );
            Assembler::addl::<Register, Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Add as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Add as u8 }>,
            ));
            Assembler::addl::<Register, Register>(masm as *mut Assembler, left, right);
        }
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
    }
}

rt::forward!(Int32AddWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32SubtractWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Subtract as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Subtract as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(&raw mut (*this).base.base.base.base.base.base.base, RIGHT_INDEX)
            .to_bool()
        {
            use_any(Int32BinaryWithOverflowNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Subtract as u8 }>,
            ));
        } else {
            use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Subtract as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Subtract as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Subtract as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryWithOverflowNode::<Self, { Operation::Subtract as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Subtract as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                RIGHT_INDEX,
            );
            Assembler::subl::<Register, Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right =
                to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Subtract as u8 }>::right_input(
                    this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Subtract as u8 }>,
                ));
            Assembler::subl::<Register, Register>(masm as *mut Assembler, left, right);
        }
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
    }
}

rt::forward!(Int32SubtractWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32MultiplyWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Multiply as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Multiply as u8 }>,
        ));
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Multiply as u8 }>::right_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Multiply as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
        NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base.base.base, 1);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let result = to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base.base));
        let right = to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Multiply as u8 }>::right_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Multiply as u8 }>,
        ));
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        let saved_left = TemporaryRegisterScopeBase::acquire(temps as *mut TemporaryRegisterScopeBase);
        Assembler::movl::<Register, Register>(masm as *mut Assembler, saved_left, result);
        // TODO(leszeks): peephole optimise multiplication by a constant.
        Assembler::imull_register_with_ps_register(masm as *mut Assembler, result, right);
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
        // If the result is zero, check if either lhs or rhs is negative.
        let mut end = Label::new();
        MacroAssembler::cmp(masm as *mut MacroAssembler, result, 0);
        Assembler::j(masm as *mut Assembler, Condition::NOT_ZERO, &raw mut end, LabelDistance::Far);
        Assembler::orl_register::<Register>(masm as *mut Assembler, saved_left, right);
        MacroAssembler::cmp(masm as *mut MacroAssembler, saved_left, 0);
        // If one of them is negative, we must have a -0 result, which is non-int32,
        // so deopt.
        // TODO(leszeks): Consider splitting these deopts to have distinct deopt
        // reasons. Otherwise, the reason has to match the above.
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Negative, DeoptimizeReason::Overflow, this);
        Assembler::bind(masm as *mut Assembler, &raw mut end);
    }
}

rt::forward!(Int32MultiplyWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32ModulusWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Modulus as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Modulus as u8 }>,
        ));
        use_and_clobber_register(Int32BinaryWithOverflowNode::<Self, { Operation::Modulus as u8 }>::right_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Modulus as u8 }>,
        ));
        define_as_fixed(&raw mut (*this).base.base.base.base.base.base, RDX);
        // rax,rdx are clobbered by div.
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RAX);
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RDX);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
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

        let mut lhs = to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Modulus as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Modulus as u8 }>,
        ));
        let mut rhs =
            to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Modulus as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Modulus as u8 }>,
            ));
        if lhs.base.eq(rhs.base) {
            // For the modulus algorithm described above, lhs and rhs must not alias
            // each other.
            Assembler::testl::<Register, Register>(masm as *mut Assembler, lhs, lhs);
            // TODO(victorgomes): This ideally should be kMinusZero, but Maglev only
            // allows one deopt reason per IR.
            MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Negative, DEOPT_REASON, this);
            MaglevAssembler::move_register_i32(
                masm,
                to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base.base)),
                0,
            );
            return;
        }
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        let mut rhs_checked = ZoneLabelRef::from_maglev_assembler(masm);
        MacroAssembler::cmp(masm as *mut MacroAssembler, rhs, 0);
        MaglevAssembler::jump_to_deferred_if::<usize, u8, *mut Self, ZoneLabelRef, Register, *mut Self, Self>(
            masm,
            Condition::LessEqual,
            Some(move |masm: *mut MaglevAssembler, rhs_checked: usize, rhs: u8, node: *mut Self| {
                let mut rhs_checked: ZoneLabelRef = rt::same_bytes(rhs_checked);
                let mut rhs: Register = rt::same_bytes(rhs);
                Assembler::negl(masm as *mut Assembler, rhs);
                Assembler::j(
                    masm as *mut Assembler,
                    Condition::NOT_ZERO,
                    ZoneLabelRef::deref(&raw mut rhs_checked),
                    LabelDistance::Far,
                );
                MaglevAssembler::emit_eager_deopt::<Self>(masm, node, DEOPT_REASON);
            }),
            &raw mut rhs_checked,
            &raw mut rhs,
            &mut { this },
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut rhs_checked));
        MacroAssembler::cmp(masm as *mut MacroAssembler, lhs, 0);
        MaglevAssembler::jump_to_deferred_if_condition::<
            usize,
            u8,
            u8,
            *mut Self,
            ZoneLabelRef,
            Register,
            Register,
            *mut *mut Self,
            Register,
            Register,
            *mut Self,
        >(
            masm,
            Condition::Less,
            Some(move |masm: *mut MaglevAssembler, done: usize, lhs: u8, rhs: u8, node: *mut Self| {
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut lhs: Register = rt::same_bytes(lhs);
                let mut rhs: Register = rt::same_bytes(rhs);
                // `divl(divisor)` divides rdx:rax by the divisor and stores the
                // quotient in rax, the remainder in rdx.
                Assembler::movl::<Register, Register>(masm as *mut Assembler, RAX, lhs);
                Assembler::negl(masm as *mut Assembler, RAX);
                Assembler::xorl_register::<Register>(masm as *mut Assembler, RDX, RDX);
                Assembler::divl(masm as *mut Assembler, rhs);
                Assembler::negl(masm as *mut Assembler, RDX);
                Assembler::j(
                    masm as *mut Assembler,
                    Condition::NOT_ZERO,
                    ZoneLabelRef::deref(&raw mut done),
                    LabelDistance::Far,
                );
                // TODO(victorgomes): This ideally should be kMinusZero, but Maglev only
                // allows one deopt reason per IR.
                MaglevAssembler::emit_eager_deopt::<Self>(masm, node, DEOPT_REASON);
            }),
            &raw mut done,
            &raw mut lhs,
            &raw mut rhs,
            &mut { this },
        );
        let mut rhs_not_power_of_2 = Label::new();
        let mask = RAX;
        Assembler::leal(masm as *mut Assembler, mask, {
            rt::local!(v = Operand::construct(rhs, -1));
            *v
        });
        Assembler::testl::<Register, Register>(masm as *mut Assembler, rhs, mask);
        Assembler::j(masm as *mut Assembler, Condition::NOT_ZERO, &raw mut rhs_not_power_of_2, LabelDistance::Near);
        // {rhs} is power of 2.
        Assembler::andl_register::<Register>(masm as *mut Assembler, mask, lhs);
        Assembler::movl::<Register, Register>(
            masm as *mut Assembler,
            to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base.base)),
            mask,
        );
        Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Near);
        Assembler::bind(masm as *mut Assembler, &raw mut rhs_not_power_of_2);
        // `divl(divisor)` divides rdx:rax by the divisor and stores the
        // quotient in rax, the remainder in rdx.
        Assembler::movl::<Register, Register>(masm as *mut Assembler, RAX, lhs);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RDX, RDX);
        Assembler::divl(masm as *mut Assembler, rhs);
        // Result is implicitly written to rdx.
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

rt::forward!(Int32ModulusWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

pub const DEOPT_REASON: DeoptimizeReason = DeoptimizeReason::DivisionByZero;

impl Int32DivideWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Divide as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Divide as u8 }>,
        ));
        use_register(Int32BinaryWithOverflowNode::<Self, { Operation::Divide as u8 }>::right_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Divide as u8 }>,
        ));
        define_as_fixed(&raw mut (*this).base.base.base.base.base.base, RAX);
        // rax,rdx are clobbered by idiv.
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RAX);
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RDX);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Divide as u8 }>::left_input(
            this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Divide as u8 }>,
        ));
        let mut right =
            to_register_input(Int32BinaryWithOverflowNode::<Self, { Operation::Divide as u8 }>::right_input(
                this as *mut Int32BinaryWithOverflowNode<Self, { Operation::Divide as u8 }>,
            ));
        Assembler::movl::<Register, Register>(masm as *mut Assembler, RAX, left);
        // TODO(leszeks): peephole optimise division by a constant.

        // Sign extend eax into edx.
        Assembler::cdq(masm as *mut Assembler);
        // Pre-check for overflow, since idiv throws a division exception on overflow
        // rather than setting the overflow flag. Logic is identical to
        // REDUCE(WordBinopDeoptOnOverflow) in machine-lowering-reducer-inl.h

        // Check if {right} is positive (and not zero).
        MacroAssembler::cmp(masm as *mut MacroAssembler, right, 0);
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        MaglevAssembler::jump_to_deferred_if::<usize, u8, *mut Self, ZoneLabelRef, Register, *mut Self, Self>(
            masm,
            Condition::LessEqual,
            Some(|masm: *mut MaglevAssembler, done: usize, right: u8, node: *mut Self| {
                let mut done: ZoneLabelRef = rt::same_bytes(done);
                let mut right: Register = rt::same_bytes(right);
                // {right} is negative or zero.

                // Check if {right} is zero.
                // We've already done the compare and flags won't be cleared yet.
                // TODO(leszeks): Using NotInt32 here, but DivisionByZero would be
                // better. Right now all eager deopts in a node have to be the same --
                // we should allow a node to emit multiple eager deopts with different
                // reasons.
                MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Equal, DeoptimizeReason::NotInt32, node);
                // Check if {left} is zero, as that would produce minus zero. Left is in
                // rax already.
                MacroAssembler::cmp(masm as *mut MacroAssembler, RAX, 0);
                // TODO(leszeks): Better DeoptimizeReason = kMinusZero.
                MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::ZERO, DeoptimizeReason::NotInt32, node);
                // Check if {left} is MIN_INT and {right} is -1, in which case we'd have
                // to return -kMinInt, which is not representable as Int32.
                Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(MIN_INT));
                Assembler::j(
                    masm as *mut Assembler,
                    Condition::NotEqual,
                    ZoneLabelRef::deref(&raw mut done),
                    LabelDistance::Far,
                );
                Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, right, Immediate::new(-1));
                Assembler::j(
                    masm as *mut Assembler,
                    Condition::NotEqual,
                    ZoneLabelRef::deref(&raw mut done),
                    LabelDistance::Far,
                );
                // TODO(leszeks): Better DeoptimizeReason = kOverflow, but
                // eager_deopt_info is already configured as NotInt32.
                MaglevAssembler::emit_eager_deopt::<Self>(masm, node, DeoptimizeReason::NotInt32);
            }),
            &raw mut done,
            &raw mut right,
            &mut { this },
        );
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
        // Perform the actual integer division.
        Assembler::idivl(masm as *mut Assembler, right);
        // Check that the remainder is zero.
        MacroAssembler::cmp(masm as *mut MacroAssembler, RDX, 0);
        // None of the mutated input registers should be a register input into the
        // eager deopt info.
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::NOT_ZERO, DeoptimizeReason::NotInt32, this);
    }
}

rt::forward!(Int32DivideWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32BitwiseAnd {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::BitwiseAnd as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::BitwiseAnd as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryNode::<Self, { Operation::BitwiseAnd as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseAnd as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                INT32_BINARY_NODE_RIGHT_INDEX,
            );
            Assembler::andl_register::<Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryNode::<Self, { Operation::BitwiseAnd as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseAnd as u8 }>,
            ));
            Assembler::andl_register::<Register>(masm as *mut Assembler, left, right);
        }
    }

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::BitwiseAnd as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::BitwiseAnd as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::BitwiseAnd as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseAnd as u8 }>,
            ));
        } else {
            use_register(Int32BinaryNode::<Self, { Operation::BitwiseAnd as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseAnd as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }
}

rt::forward!(Int32BitwiseAnd as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32BitwiseOr {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::BitwiseOr as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::BitwiseOr as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryNode::<Self, { Operation::BitwiseOr as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseOr as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                INT32_BINARY_NODE_RIGHT_INDEX,
            );
            Assembler::orl_register::<Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryNode::<Self, { Operation::BitwiseOr as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseOr as u8 }>,
            ));
            Assembler::orl_register::<Register>(masm as *mut Assembler, left, right);
        }
    }

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::BitwiseOr as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::BitwiseOr as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::BitwiseOr as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseOr as u8 }>,
            ));
        } else {
            use_register(Int32BinaryNode::<Self, { Operation::BitwiseOr as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseOr as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }
}

rt::forward!(Int32BitwiseOr as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32BitwiseXor {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::BitwiseXor as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::BitwiseXor as u8 }>,
        ));
        if !InstructionOperand::is_register(
            Int32BinaryNode::<Self, { Operation::BitwiseXor as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseXor as u8 }>,
            )
            .operand(),
        ) {
            let mut right_const = NodeBase::try_get_int32_constant_input(
                &raw mut (*this).base.base.base.base.base.base.base,
                INT32_BINARY_NODE_RIGHT_INDEX,
            );
            Assembler::xorl_register::<Immediate>(
                masm as *mut Assembler,
                left,
                Immediate::new(*optional::<i32>::deref_mut(&raw mut right_const)),
            );
        } else {
            let right = to_register_input(Int32BinaryNode::<Self, { Operation::BitwiseXor as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseXor as u8 }>,
            ));
            Assembler::xorl_register::<Register>(masm as *mut Assembler, left, right);
        }
    }

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::BitwiseXor as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::BitwiseXor as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::BitwiseXor as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseXor as u8 }>,
            ));
        } else {
            use_register(Int32BinaryNode::<Self, { Operation::BitwiseXor as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::BitwiseXor as u8 }>,
            ));
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }
}

rt::forward!(Int32BitwiseXor as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32ShiftLeft {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::ShiftLeft as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::ShiftLeft as u8 }>,
        ));
        let mut right_const = NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        );
        if right_const.to_bool() {
            let right = *optional::<i32>::deref_mut(&raw mut right_const) & 31;
            if right != 0 {
                Assembler::shll_register(masm as *mut Assembler, left, Immediate::new(right));
            }
        } else {
            Assembler::shll_cl_register(masm as *mut Assembler, left);
        }
    }

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::ShiftLeft as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::ShiftLeft as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::ShiftLeft as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::ShiftLeft as u8 }>,
            ));
        } else {
            use_fixed(
                Int32BinaryNode::<Self, { Operation::ShiftLeft as u8 }>::right_input(
                    this as *mut Int32BinaryNode<Self, { Operation::ShiftLeft as u8 }>,
                ),
                RCX,
            );
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }
}

rt::forward!(Int32ShiftLeft as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32ShiftRight {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Int32BinaryNode::<Self, { Operation::ShiftRight as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::ShiftRight as u8 }>,
        ));
        let mut right_const = NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        );
        if right_const.to_bool() {
            let right = *optional::<i32>::deref_mut(&raw mut right_const) & 31;
            if right != 0 {
                Assembler::sarl_register(masm as *mut Assembler, left, Immediate::new(right));
            }
        } else {
            Assembler::sarl_cl_register(masm as *mut Assembler, left);
        }
    }

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32BinaryNode::<Self, { Operation::ShiftRight as u8 }>::left_input(
            this as *mut Int32BinaryNode<Self, { Operation::ShiftRight as u8 }>,
        ));
        if NodeBase::try_get_int32_constant_input(
            &raw mut (*this).base.base.base.base.base.base.base,
            INT32_BINARY_NODE_RIGHT_INDEX,
        )
        .to_bool()
        {
            use_any(Int32BinaryNode::<Self, { Operation::ShiftRight as u8 }>::right_input(
                this as *mut Int32BinaryNode<Self, { Operation::ShiftRight as u8 }>,
            ));
        } else {
            use_fixed(
                Int32BinaryNode::<Self, { Operation::ShiftRight as u8 }>::right_input(
                    this as *mut Int32BinaryNode<Self, { Operation::ShiftRight as u8 }>,
                ),
                RCX,
            );
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }
}

rt::forward!(Int32ShiftRight as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32ShiftRightLogical {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_register_input(Self::left_input(this));
        let mut right_const =
            NodeBase::try_get_int32_constant_input(&raw mut (*this).base.base.base.base.base.base, Self::RIGHT_INDEX);
        if right_const.to_bool() {
            let right = *optional::<i32>::deref_mut(&raw mut right_const) & 31;
            if right != 0 {
                Assembler::shrl_register(masm as *mut Assembler, left, Immediate::new(right));
            }
        } else {
            Assembler::shrl_cl_register(masm as *mut Assembler, left);
        }
    }

    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::left_input(this));
        if NodeBase::try_get_int32_constant_input(&raw mut (*this).base.base.base.base.base.base, Self::RIGHT_INDEX)
            .to_bool()
        {
            use_any(Self::right_input(this));
        } else {
            use_fixed(Self::right_input(this), RCX);
        }
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }
}

rt::forward!(Int32ShiftRightLogical as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32Increment {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32Unary::<Self, { Operation::Increment as u8 }>::value_input(
            this as *mut Int32Unary<Self, { Operation::Increment as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        Assembler::incl::<Register>(
            masm as *mut Assembler,
            to_register_input(Int32Unary::<Self, { Operation::Increment as u8 }>::value_input(
                this as *mut Int32Unary<Self, { Operation::Increment as u8 }>,
            )),
        );
    }
}

rt::forward!(Int32Increment as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32Decrement {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32Unary::<Self, { Operation::Decrement as u8 }>::value_input(
            this as *mut Int32Unary<Self, { Operation::Decrement as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        Assembler::decl::<Register>(
            masm as *mut Assembler,
            to_register_input(Int32Unary::<Self, { Operation::Decrement as u8 }>::value_input(
                this as *mut Int32Unary<Self, { Operation::Decrement as u8 }>,
            )),
        );
    }
}

rt::forward!(Int32Decrement as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32IncrementWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32UnaryWithOverflowNode::<Self, { Operation::Increment as u8 }>::value_input(
            this as *mut Int32UnaryWithOverflowNode<Self, { Operation::Increment as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_register_input(Int32UnaryWithOverflowNode::<Self, { Operation::Increment as u8 }>::value_input(
            this as *mut Int32UnaryWithOverflowNode<Self, { Operation::Increment as u8 }>,
        ));
        Assembler::incl::<Register>(masm as *mut Assembler, value);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
    }
}

rt::forward!(Int32IncrementWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32DecrementWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32UnaryWithOverflowNode::<Self, { Operation::Decrement as u8 }>::value_input(
            this as *mut Int32UnaryWithOverflowNode<Self, { Operation::Decrement as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_register_input(Int32UnaryWithOverflowNode::<Self, { Operation::Decrement as u8 }>::value_input(
            this as *mut Int32UnaryWithOverflowNode<Self, { Operation::Decrement as u8 }>,
        ));
        Assembler::decl::<Register>(masm as *mut Assembler, value);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
    }
}

rt::forward!(Int32DecrementWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32NegateWithOverflow {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Int32UnaryWithOverflowNode::<Self, { Operation::Negate as u8 }>::value_input(
            this as *mut Int32UnaryWithOverflowNode<Self, { Operation::Negate as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_register_input(Int32UnaryWithOverflowNode::<Self, { Operation::Negate as u8 }>::value_input(
            this as *mut Int32UnaryWithOverflowNode<Self, { Operation::Negate as u8 }>,
        ));
        // Deopt when the result would be -0.
        Assembler::testl::<Register, Register>(masm as *mut Assembler, value, value);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::ZERO, DeoptimizeReason::Overflow, this);
        Assembler::negl(masm as *mut Assembler, value);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
    }
}

rt::forward!(Int32NegateWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32AbsWithOverflow {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base));
        let mut done = Label::new();
        MacroAssembler::cmp(masm as *mut MacroAssembler, value, 0);
        Assembler::j(masm as *mut Assembler, Condition::GreaterEqual, &raw mut done, LabelDistance::Far);
        Assembler::negl(masm as *mut Assembler, value);
        MaglevAssembler::emit_eager_deopt_if::<Self>(masm, Condition::Overflow, DeoptimizeReason::Overflow, this);
        Assembler::bind(masm as *mut Assembler, &raw mut done);
    }
}

rt::forward!(Int32AbsWithOverflow as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Int32BitwiseNot {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_register_input(Self::value_input(this));
        Assembler::notl_register(masm as *mut Assembler, value);
    }
}

rt::forward!(Int32BitwiseNot as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Add {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Float64BinaryNode::<Self, { Operation::Add as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Add as u8 }>,
        ));
        use_register(Float64BinaryNode::<Self, { Operation::Add as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Add as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_double_register_input(Float64BinaryNode::<Self, { Operation::Add as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Add as u8 }>,
        ));
        let right = to_double_register_input(Float64BinaryNode::<Self, { Operation::Add as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Add as u8 }>,
        ));
        SharedMacroAssemblerBase::addsd::<XMMRegister>(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

rt::forward!(Float64Add as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Subtract {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Float64BinaryNode::<Self, { Operation::Subtract as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Subtract as u8 }>,
        ));
        use_register(Float64BinaryNode::<Self, { Operation::Subtract as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Subtract as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_double_register_input(Float64BinaryNode::<Self, { Operation::Subtract as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Subtract as u8 }>,
        ));
        let right = to_double_register_input(Float64BinaryNode::<Self, { Operation::Subtract as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Subtract as u8 }>,
        ));
        SharedMacroAssemblerBase::subsd(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

rt::forward!(Float64Subtract as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Multiply {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Float64BinaryNode::<Self, { Operation::Multiply as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Multiply as u8 }>,
        ));
        use_register(Float64BinaryNode::<Self, { Operation::Multiply as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Multiply as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_double_register_input(Float64BinaryNode::<Self, { Operation::Multiply as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Multiply as u8 }>,
        ));
        let right = to_double_register_input(Float64BinaryNode::<Self, { Operation::Multiply as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Multiply as u8 }>,
        ));
        SharedMacroAssemblerBase::mulsd(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

rt::forward!(Float64Multiply as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Divide {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Float64BinaryNode::<Self, { Operation::Divide as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        use_register(Float64BinaryNode::<Self, { Operation::Divide as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let left = to_double_register_input(Float64BinaryNode::<Self, { Operation::Divide as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        let right = to_double_register_input(Float64BinaryNode::<Self, { Operation::Divide as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Divide as u8 }>,
        ));
        SharedMacroAssemblerBase::divsd(masm as *mut SharedMacroAssemblerBase, left, right);
    }
}

rt::forward!(Float64Divide as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Modulus {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Float64BinaryNode::<Self, { Operation::Modulus as u8 }>::left_input(
            this as *mut Float64BinaryNode<Self, { Operation::Modulus as u8 }>,
        ));
        use_register(Float64BinaryNode::<Self, { Operation::Modulus as u8 }>::right_input(
            this as *mut Float64BinaryNode<Self, { Operation::Modulus as u8 }>,
        ));
        NodeBase::require_specific_temporary(&raw mut (*this).base.base.base.base.base.base.base, RAX);
        define_as_register(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // Approach copied from code-generator-x64.cc
        // Allocate space to use fld to move the value to the FPU stack.
        MacroAssembler::allocate_stack_space_i32(masm as *mut MacroAssembler, DOUBLE_SIZE);
        rt::local!(scratch_stack_space = Operand::construct(RSP, 0));
        SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
            masm as *mut SharedMacroAssemblerBase,
            *scratch_stack_space,
            to_double_register_input(Float64BinaryNode::<Self, { Operation::Modulus as u8 }>::right_input(
                this as *mut Float64BinaryNode<Self, { Operation::Modulus as u8 }>,
            )),
        );
        Assembler::fld_d(masm as *mut Assembler, *scratch_stack_space);
        SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
            masm as *mut SharedMacroAssemblerBase,
            *scratch_stack_space,
            to_double_register_input(Float64BinaryNode::<Self, { Operation::Modulus as u8 }>::left_input(
                this as *mut Float64BinaryNode<Self, { Operation::Modulus as u8 }>,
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
        if CpuFeatures::is_supported(CpuFeature::SAHF) {
            Assembler::sahf(masm as *mut Assembler);
        } else {
            Assembler::shrl_register(masm as *mut Assembler, RAX, Immediate::new(8));
            Assembler::andl_register::<Immediate>(masm as *mut Assembler, RAX, Immediate::new(0xFF));
            Assembler::pushq(masm as *mut Assembler, RAX);
            Assembler::popfq(masm as *mut Assembler);
        }
        Assembler::j(masm as *mut Assembler, Condition::ParityEven, &raw mut mod_loop, LabelDistance::Far);
        // Move output to stack and clean up.
        Assembler::fstp(masm as *mut Assembler, 1);
        Assembler::fstp_d(masm as *mut Assembler, *scratch_stack_space);
        SharedMacroAssemblerBase::movsd::<XMMRegister, Operand>(
            masm as *mut SharedMacroAssemblerBase,
            to_double_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base.base)),
            *scratch_stack_space,
        );
        Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(DOUBLE_SIZE));
    }
}

rt::forward!(Float64Modulus as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Negate {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_double_register_input(Self::value_input(this));
        SharedMacroAssembler::negpd(masm as *mut SharedMacroAssembler, value, value, SCRATCH_REGISTER);
    }
}

rt::forward!(Float64Negate as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Abs {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let out = to_double_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base));
        SharedMacroAssembler::abspd(masm as *mut SharedMacroAssembler, out, out, SCRATCH_REGISTER);
    }
}

rt::forward!(Float64Abs as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64RoundToFloat32 {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let input = to_double_register_input(Self::value_input(this));
        let result = to_double_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base));
        Assembler::cvtsd2ss(masm as *mut Assembler, result, input);
        Assembler::cvtss2sd(masm as *mut Assembler, result, result);
    }
}

rt::forward!(Float64RoundToFloat32 as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Round {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let in_ = to_double_register_input(Self::value_input(this));
        let out = to_double_register_value_location(Node::result(this as *mut Node));
        if matches!((*this).kind, Float64RoundKind::Nearest) {
            rt::object!(temps = TemporaryRegisterScope::construct(masm));
            let temp = TemporaryRegisterScopeBase::acquire_double(temps as *mut TemporaryRegisterScopeBase);
            MaglevAssembler::move_xmm_register_xmm_register_xmm_register(masm, temp, in_);
            SharedMacroAssemblerBase::roundsd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                RoundingMode::RoundToNearest,
            );
            // RoundToNearest rounds to even on tie, while JS expects it to round
            // towards +Infinity. Fix the difference by checking if we rounded down by
            // exactly 0.5, and if so, round to the other side.
            SharedMacroAssemblerBase::subsd(masm as *mut SharedMacroAssemblerBase, temp, out);
            MaglevAssembler::move_xmm_register_xmm_register_f64(masm, SCRATCH_DOUBLE_REG, 0.5);
            let mut done = Label::new();
            SharedMacroAssemblerBase::ucomisd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                temp,
                SCRATCH_DOUBLE_REG,
            );
            MaglevAssembler::jump_if(masm, Condition::NotEqual, &raw mut done, LabelDistance::Near);
            // Fix wrong tie-to-even by adding 0.5 twice.
            SharedMacroAssemblerBase::addsd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                out,
                SCRATCH_DOUBLE_REG,
            );
            SharedMacroAssemblerBase::addsd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                out,
                SCRATCH_DOUBLE_REG,
            );
            Assembler::bind(masm as *mut Assembler, &raw mut done);
        } else if matches!((*this).kind, Float64RoundKind::Floor) {
            SharedMacroAssemblerBase::roundsd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                RoundingMode::RoundDown,
            );
        } else if matches!((*this).kind, Float64RoundKind::Ceil) {
            SharedMacroAssemblerBase::roundsd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                RoundingMode::RoundUp,
            );
        } else if matches!((*this).kind, Float64RoundKind::Trunc) {
            SharedMacroAssemblerBase::roundsd::<XMMRegister>(
                masm as *mut SharedMacroAssemblerBase,
                out,
                in_,
                RoundingMode::RoundToZero,
            );
        }
    }
}

rt::forward!(Float64Round as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Exponentiate {
    pub unsafe fn max_call_stack_args(this: *const Self) -> i32 {
        MacroAssembler::argument_stack_slots_for_c_function_call(2)
    }
}

rt::forward!(Float64Exponentiate as MaxCallStackArgs_3: max_call_stack_args(this: *const Self) -> i32 = Self::max_call_stack_args);

impl Float64Exponentiate {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_fixed_xmm_register(Float64BinaryNodeWithCall::left_input(this as *mut Float64BinaryNodeWithCall), XMM0);
        use_fixed_xmm_register(Float64BinaryNodeWithCall::right_input(this as *mut Float64BinaryNodeWithCall), XMM1);
        define_same_as_first(&raw mut (*this).base.base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm as *mut MacroAssembler));
        MaglevAssembler::prepare_call_c_function(masm, 2, 0);
        MacroAssembler::call_c_function(
            masm as *mut MacroAssembler,
            ExternalReference::ieee754_pow_function(),
            2,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
    }
}

rt::forward!(Float64Exponentiate as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

pub unsafe fn float64_min_max_helper(
    masm: *mut MaglevAssembler,
    left_and_out: XMMRegister,
    right: XMMRegister,
    left_is_min_code: impl Fn() + Copy,
    right_is_min_code: impl Fn() + Copy,
) {
    let mut left_is_min = Label::new();
    let mut right_is_min = Label::new();
    let mut has_nan = Label::new();
    let mut done = Label::new();
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(masm as *mut SharedMacroAssemblerBase, left_and_out, right);
    Assembler::j(masm as *mut Assembler, Condition::ParityEven, &raw mut has_nan, LabelDistance::Far);
    Assembler::j(masm as *mut Assembler, Condition::Below, &raw mut left_is_min, LabelDistance::Near);
    Assembler::j(masm as *mut Assembler, Condition::Above, &raw mut right_is_min, LabelDistance::Near);
    // The values are equal. We still need to handle -0 vs 0.
    SharedMacroAssemblerBase::movmskpd(masm as *mut SharedMacroAssemblerBase, SCRATCH_REGISTER, left_and_out);
    Assembler::testl::<Register, Immediate>(masm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1)); // Sign bit.
    // If left has sign bit 0, right might still have the sign bit set.
    Assembler::j(masm as *mut Assembler, Condition::ZERO, &raw mut right_is_min, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut left_is_min);
    Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut right_is_min);
    right_is_min_code();
    Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut has_nan);
    SharedMacroAssemblerBase::pcmpeqd(masm as *mut SharedMacroAssemblerBase, left_and_out, left_and_out);
    Assembler::bind(masm as *mut Assembler, &raw mut done);
}

pub unsafe fn float64_min_max_helper_2(
    masm: *mut MaglevAssembler,
    left_and_out: XMMRegister,
    right: XMMRegister,
    left_is_min_code: impl Fn() + Copy,
    right_is_min_code: impl Fn() + Copy,
) {
    let mut left_is_min = Label::new();
    let mut right_is_min = Label::new();
    let mut has_nan = Label::new();
    let mut done = Label::new();
    SharedMacroAssemblerBase::ucomisd::<XMMRegister>(masm as *mut SharedMacroAssemblerBase, left_and_out, right);
    Assembler::j(masm as *mut Assembler, Condition::ParityEven, &raw mut has_nan, LabelDistance::Far);
    Assembler::j(masm as *mut Assembler, Condition::Below, &raw mut left_is_min, LabelDistance::Near);
    Assembler::j(masm as *mut Assembler, Condition::Above, &raw mut right_is_min, LabelDistance::Near);
    // The values are equal. We still need to handle -0 vs 0.
    SharedMacroAssemblerBase::movmskpd(masm as *mut SharedMacroAssemblerBase, SCRATCH_REGISTER, left_and_out);
    Assembler::testl::<Register, Immediate>(masm as *mut Assembler, SCRATCH_REGISTER, Immediate::new(1)); // Sign bit.
    // If left has sign bit 0, right might still have the sign bit set.
    Assembler::j(masm as *mut Assembler, Condition::ZERO, &raw mut right_is_min, LabelDistance::Near);
    Assembler::bind(masm as *mut Assembler, &raw mut left_is_min);
    left_is_min_code();
    Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut right_is_min);
    Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
    Assembler::bind(masm as *mut Assembler, &raw mut has_nan);
    SharedMacroAssemblerBase::pcmpeqd(masm as *mut SharedMacroAssemblerBase, left_and_out, left_and_out);
    Assembler::bind(masm as *mut Assembler, &raw mut done);
}

impl Float64Min {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::left_input(this));
        use_register(Self::right_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        if Self::left_input(this).node() == Self::right_input(this).node() {
            return;
        }
        let left_and_out = to_double_register_input(Self::left_input(this));
        let right = to_double_register_input(Self::right_input(this));
        // Left is min
        // Right is min
        float64_min_max_helper(
            masm,
            left_and_out,
            right,
            || {},
            move || {
                MaglevAssembler::move_xmm_register_xmm_register_xmm_register(masm, left_and_out, right);
            },
        );
    }
}

rt::forward!(Float64Min as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Max {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::left_input(this));
        use_register(Self::right_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        if Self::left_input(this).node() == Self::right_input(this).node() {
            return;
        }
        let left_and_out = to_double_register_input(Self::left_input(this));
        let right = to_double_register_input(Self::right_input(this));
        // Left is min
        // Right is min
        float64_min_max_helper_2(
            masm,
            left_and_out,
            right,
            move || {
                MaglevAssembler::move_xmm_register_xmm_register_xmm_register(masm, left_and_out, right);
            },
            || {},
        );
    }
}

rt::forward!(Float64Max as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Ieee754Unary {
    pub unsafe fn max_call_stack_args(this: *const Self) -> i32 {
        MacroAssembler::argument_stack_slots_for_c_function_call(1)
    }
}

rt::forward!(Float64Ieee754Unary as MaxCallStackArgs_3: max_call_stack_args(this: *const Self) -> i32 = Self::max_call_stack_args);

impl Float64Ieee754Unary {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_fixed_xmm_register(Self::value_input(this), XMM0);
        define_same_as_first(this as *mut Node);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm as *mut MacroAssembler));
        MaglevAssembler::prepare_call_c_function(masm, 1, 0);
        MacroAssembler::call_c_function(
            masm as *mut MacroAssembler,
            Self::ieee_function_ref(this),
            1,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
    }
}

rt::forward!(Float64Ieee754Unary as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Ieee754Binary {
    pub unsafe fn max_call_stack_args(this: *const Self) -> i32 {
        MacroAssembler::argument_stack_slots_for_c_function_call(2)
    }
}

rt::forward!(Float64Ieee754Binary as MaxCallStackArgs_3: max_call_stack_args(this: *const Self) -> i32 = Self::max_call_stack_args);

impl Float64Ieee754Binary {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_fixed_xmm_register(Self::left_input(this), XMM0);
        use_fixed_xmm_register(Self::right_input(this), XMM1);
        define_same_as_first(this as *mut Node);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let _scope = rt::scoped(AllowExternalCallThatCantCauseGC::new(masm as *mut MacroAssembler));
        MaglevAssembler::prepare_call_c_function(masm, 2, 0);
        MacroAssembler::call_c_function(
            masm as *mut MacroAssembler,
            Self::ieee_function_ref(this),
            2,
            SetIsolateDataSlots::Yes,
            std::ptr::null_mut::<Label>(),
        );
    }
}

rt::forward!(Float64Ieee754Binary as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64Sqrt {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let value = to_double_register_input(Self::value_input(this));
        let result_register =
            to_double_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base));
        SharedMacroAssemblerBase::sqrtsd::<XMMRegister>(masm as *mut SharedMacroAssemblerBase, result_register, value);
    }
}

rt::forward!(Float64Sqrt as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl ChangeFloat64ToHoleyFloat64 {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // A Float64 value could contain a NaN with the bit pattern that has a special
        // interpretation in the holey_float64 representation, so we need to canicalize
        // those before changing representation.
        MacroAssembler::canonicalize_nan_with_src(
            masm as *mut MacroAssembler,
            to_double_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base)),
            to_double_register_input(Self::value_input(this)),
        );
    }
}

rt::forward!(ChangeFloat64ToHoleyFloat64 as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Float64ToSilencedFloat64 {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // The hole value is a signalling NaN, so just silence it to get the
        // float64 value.
        MacroAssembler::canonicalize_nan_with_src(
            masm as *mut MacroAssembler,
            to_double_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base)),
            to_double_register_input(Self::value_input(this)),
        );
    }
}

rt::forward!(Float64ToSilencedFloat64 as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl UnsafeFloat64ToHoleyFloat64 {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::value_input(this));
        define_same_as_first(&raw mut (*this).base.base.base.base.base);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {}
}

rt::forward!(UnsafeFloat64ToHoleyFloat64 as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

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
    masm: *mut MaglevAssembler,
    mut done: ZoneLabelRef,
    node: *mut Node,
    type_: ReduceInterruptBudgetType,
) {
    if FlagValues::VERIFY_WRITE_BARRIERS.to_bool() {
        // The safepoint/interrupt might trigger GC.
        MaglevAssembler::reset_last_young_allocation(masm);
    }
    // Call into the TieringManager. For loops, pass the OSR bytecode offset and
    // define a lazy deopt point since they double as interrupt checks.
    if matches!(type_, ReduceInterruptBudgetType::Loop) {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state =
                SaveRegisterStateForCall::new(masm, *NodeBase::register_snapshot(node as *const NodeBase))
        );
        MaglevAssembler::push::<Operand>(masm, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        MaglevAssembler::push::<TaggedSmi>(
            masm,
            Smi::from_int(
                ReduceInterruptBudgetForLoop::osr_offset(NodeBase::cast_mut::<ReduceInterruptBudgetForLoop>(
                    node as *mut NodeBase,
                ))
                .to_int(),
            ),
        );
        MaglevAssembler::move_register_heap_object(
            masm,
            CONTEXT_REGISTER,
            Handle::<HeapObject>::from_handle::<NativeContext>(NativeContextRef::object(
                &MaglevAssembler::native_context(masm),
            )),
        );
        MaglevAssembler::call_runtime_with_num_args(masm, FunctionId::BytecodeBudgetLoopInterrupt_Maglev, 2);
        SaveRegisterStateForCall::define_safepoint_with_lazy_deopt(
            &raw mut save_register_state,
            NodeBase::lazy_deopt_info_mut(node as *mut NodeBase),
        );
    } else {
        rt::scoped!(
            SaveRegisterStateForCall,
            save_register_state =
                SaveRegisterStateForCall::new(masm, *NodeBase::register_snapshot(node as *const NodeBase))
        );
        MaglevAssembler::push::<Operand>(masm, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        MaglevAssembler::move_register_heap_object(
            masm,
            CONTEXT_REGISTER,
            Handle::<HeapObject>::from_handle::<NativeContext>(NativeContextRef::object(
                &MaglevAssembler::native_context(masm),
            )),
        );
        // Note: must not cause a lazy deopt!
        MaglevAssembler::call_runtime_with_num_args(masm, FunctionId::BytecodeBudgetInterrupt_Maglev, 1);
        SaveRegisterStateForCall::define_safepoint(&raw mut save_register_state);
    }
    Assembler::jmp(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
}

pub unsafe fn handle_interrupts_and_tiering_plain(p0: *mut MaglevAssembler, p1: usize, p2: *mut Node, p3: i32) {
    handle_interrupts_and_tiering(p0, rt::same_bytes(p1), p2, ReduceInterruptBudgetType::from_raw(p3))
}

pub unsafe fn generate_reduce_interrupt_budget(
    masm: *mut MaglevAssembler,
    mut node: *mut Node,
    feedback_cell: Register,
    mut type_: ReduceInterruptBudgetType,
    amount: i32,
) {
    rt::object!(temps = TemporaryRegisterScope::construct(masm));
    Assembler::subl::<Operand, Immediate>(
        masm as *mut Assembler,
        field_operand(feedback_cell, offset_of!(FeedbackCell, interrupt_budget) as i32),
        Immediate::new(amount),
    );
    let mut done = ZoneLabelRef::from_maglev_assembler(masm);
    MaglevAssembler::jump_to_deferred_if::<
        usize,
        *mut Node,
        i32,
        ZoneLabelRef,
        *mut Node,
        ReduceInterruptBudgetType,
        ReduceInterruptBudgetType,
    >(
        masm, Condition::Less, Some(handle_interrupts_and_tiering_plain), &raw mut done, &raw mut node, &raw mut type_
    );
    Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
}

impl ReduceInterruptBudgetForLoop {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::feedback_cell_input(this));
        if Self::try_osr(this) {
            NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base, 2);
        }
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        generate_reduce_interrupt_budget(
            masm,
            &raw mut (*this).base.base.base.base,
            to_register_input(Self::feedback_cell_input(this)),
            ReduceInterruptBudgetType::Loop,
            Self::amount(this),
        );
        if Self::try_osr(this) {
            MaglevAssembler::try_on_stack_replacement(masm, this, Self::feedback_slot(this));
        }
    }
}

rt::forward!(ReduceInterruptBudgetForLoop as GenerateCode_2: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl ReduceInterruptBudgetForReturn {
    pub unsafe fn max_call_stack_args(this: *const Self) -> i32 { 1 }
}

rt::forward!(ReduceInterruptBudgetForReturn as MaxCallStackArgs_2: max_call_stack_args(this: *const Self) -> i32 = Self::max_call_stack_args);

impl ReduceInterruptBudgetForReturn {
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_register(Self::feedback_cell_input(this));
        NodeBase::set_temporaries_needed(&raw mut (*this).base.base.base.base.base, 1);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        generate_reduce_interrupt_budget(
            masm,
            &raw mut (*this).base.base.base.base,
            to_register_input(Self::feedback_cell_input(this)),
            ReduceInterruptBudgetType::Return,
            Self::amount(this),
        );
    }
}

rt::forward!(ReduceInterruptBudgetForReturn as GenerateCode_2: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl Return {
    /// ---
    /// Control nodes
    /// ---
    pub unsafe fn set_value_location_constraints(this: *mut Self) {
        use_fixed(Self::value_input(this), RETURN_REGISTER0);
    }

    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        // Read the formal number of parameters from the top level compilation unit
        // (i.e. the outermost, non inlined function).
        let formal_params_size = MaglevCompilationUnit::parameter_count(
            MaglevCompilationInfo::toplevel_compilation_unit(MaglevAssembler::compilation_info(masm)),
        ) as i32;
        // We're not going to continue execution, so we can use an arbitrary register
        // here instead of relying on temporaries from the register allocator.
        let actual_params_size = R8;
        // Compute the size of the actual parameters + receiver (in bytes).
        // TODO(leszeks): Consider making this an input into Return to reuse the
        // incoming argc's register (if it's still valid).
        Assembler::movq::<Register, Operand>(masm as *mut Assembler, actual_params_size, {
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::ARG_C_OFFSET));
            *v
        });
        // Leave the frame.
        MacroAssembler::leave_frame(masm as *mut MacroAssembler, StackFrame::MAGLEV);
        // If actual is bigger than formal, then we should use it to free up the stack
        // arguments.
        let mut drop_dynamic_arg_size = Label::new();
        Assembler::cmpq::<Register, Immediate>(
            masm as *mut Assembler,
            actual_params_size,
            Immediate::new(formal_params_size),
        );
        Assembler::j(masm as *mut Assembler, Condition::Greater, &raw mut drop_dynamic_arg_size, LabelDistance::Far);
        // Drop receiver + arguments according to static formal arguments size.
        MacroAssembler::ret_with_bytes_dropped(
            masm as *mut MacroAssembler,
            formal_params_size * SYSTEM_POINTER_SIZE,
            SCRATCH_REGISTER,
        );
        Assembler::bind(masm as *mut Assembler, &raw mut drop_dynamic_arg_size);
        // Drop receiver + arguments according to dynamic arguments size.
        MacroAssembler::drop_arguments_with_scratch(masm as *mut MacroAssembler, actual_params_size, R9);
        MacroAssembler::ret(masm as *mut MacroAssembler);
    }
}

rt::forward!(Return as GenerateCode_2: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);

impl LoadDictionaryField {
    pub unsafe fn generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) {
        let mut object = to_register_input(Self::object_input(this));
        let mut receiver = to_register_input(Self::receiver_input(this));
        let mut result_reg = to_register_value_location(Node::result(&raw mut (*this).base.base.base.base.base));
        let mut done = ZoneLabelRef::from_maglev_assembler(masm);
        let deferred_fallback = MaglevAssembler::make_deferred_code_3::<
            usize,
            *mut Self,
            u8,
            u8,
            u8,
            ZoneLabelRef,
            *mut Self,
            Register,
            Register,
            Register,
            *mut ZoneLabelRef,
            Self,
            *mut Register,
            Register,
            Register,
        >(
            masm,
            Some(
                |masm: *mut MaglevAssembler, done: usize, node: *mut Self, object: u8, receiver: u8, result_reg: u8| {
                    let mut done: ZoneLabelRef = rt::same_bytes(done);
                    let mut object: Register = rt::same_bytes(object);
                    let mut receiver: Register = rt::same_bytes(receiver);
                    let mut result_reg: Register = rt::same_bytes(result_reg);
                    {
                        // Save live registers so the fast path remains register-allocation
                        // friendly.
                        let mut snapshot =
                            *NodeBase::register_snapshot(&raw const (*node).base.base.base.base.base.base);
                        RegListBase::<Register>::clear(&raw mut snapshot.live_registers, result_reg);
                        RegListBase::<Register>::clear(&raw mut snapshot.live_tagged_registers, result_reg);
                        rt::scoped!(
                            SaveRegisterStateForCall,
                            save_register_state = SaveRegisterStateForCall::new(masm, snapshot)
                        );
                        if Self::is_super(node) {
                            MaglevAssembler::call_builtin_args_tagged_index::<
                                Register,
                                Register,
                                Handle<Name>,
                                { builtin::LoadSuperIC },
                                *mut Register,
                                *mut Register,
                            >(
                                masm,
                                &mut Self::context_input(node),
                                &raw mut receiver,
                                &raw mut object,
                                &mut NameRef::object(&Self::name(node)),
                                &mut TaggedIndex::from_intptr(FeedbackSource::index(&Self::feedback(node)) as isize),
                                &mut Self::feedback(node).vector,
                            );
                        } else {
                            MaglevAssembler::call_builtin_args_4::<
                                Input,
                                Register,
                                Handle<Name>,
                                TaggedTaggedIndex,
                                *mut Handle<FeedbackVector>,
                                { builtin::LoadIC },
                                *mut Register,
                                Handle<FeedbackVector>,
                                (),
                                (),
                            >(
                                masm,
                                &mut Self::context_input(node),
                                &raw mut object,
                                &mut NameRef::object(&Self::name(node)),
                                &mut TaggedIndex::from_intptr(FeedbackSource::index(&Self::feedback(node)) as isize),
                                &mut Self::feedback(node).vector,
                            );
                        }
                        MaglevAssembler::define_exception_handler_point(
                            masm,
                            &raw mut (*node).base.base.base.base.base.base,
                        );
                        SaveRegisterStateForCall::define_safepoint_with_lazy_deopt(
                            &raw mut save_register_state,
                            NodeBase::lazy_deopt_info_mut(&raw mut (*node).base.base.base.base.base.base),
                        );
                        MaglevAssembler::move_register_register(masm, result_reg, RETURN_REGISTER0);
                    }
                    MaglevAssembler::jump(masm, ZoneLabelRef::deref(&raw mut done), LabelDistance::Far);
                },
            ),
            &raw mut done,
            &mut { this },
            &raw mut object,
            &raw mut receiver,
            &raw mut result_reg,
        );
        rt::object!(temps = TemporaryRegisterScope::construct(masm));
        let properties = TemporaryRegisterScopeBase::acquire(temps as *mut TemporaryRegisterScopeBase);
        MaglevAssembler::load_tagged_field_register(
            masm,
            properties,
            object,
            offset_of!(JSReceiver, properties_or_hash) as i32,
        );
        if !false {
            let entry_index = HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX.wrapping_add(
                Self::dictionary_index(this).wrapping_mul(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE),
            );
            let max_index =
                entry_index.wrapping_add(HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE).wrapping_sub(1);
            let length = TemporaryRegisterScopeBase::acquire(temps as *mut TemporaryRegisterScopeBase);
            Assembler::movl::<Register, Operand>(
                masm as *mut Assembler,
                length,
                field_operand(properties, FixedArrayBase::LENGTH_OFFSET),
            );
            Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, length, Immediate::new(max_index));
            Assembler::j(masm as *mut Assembler, Condition::BelowEqual, deferred_fallback, LabelDistance::Far);
            let scratch = length;
            let key_offset = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(entry_index + ENTRY_KEY_INDEX);
            MaglevAssembler::load_tagged_field_register(masm, scratch, properties, key_offset);
            MaglevAssembler::compare_tagged_and_jump_if_heap_object(
                masm,
                scratch,
                Handle::<HeapObject>::from_handle::<Name>(NameRef::object(&Self::name(this))),
                Condition::NOT_EQUAL,
                deferred_fallback,
                LabelDistance::Far,
            );
            MaglevAssembler::load_tagged_field_register(
                masm,
                scratch,
                properties,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    entry_index.wrapping_add(NameDictionary::ENTRY_DETAILS_INDEX),
                ),
            );
            MacroAssembler::smi_untag(masm as *mut MacroAssembler, scratch);
            Assembler::andl_register::<Immediate>(
                masm as *mut Assembler,
                scratch,
                Immediate::new(<BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND as i32),
            );
            MacroAssembler::cmp(
                masm as *mut MacroAssembler,
                scratch,
                <BitField<PropertyKind, 0, 1>>::encode(PropertyKind::Data) as i32,
            );
            Assembler::j(masm as *mut Assembler, Condition::NotEqual, deferred_fallback, LabelDistance::Far);
            MaglevAssembler::load_tagged_field_register(
                masm,
                result_reg,
                properties,
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    entry_index.wrapping_add(NameDictionary::ENTRY_VALUE_INDEX),
                ),
            );
        } else {
            unreachable!();
        }
        Assembler::bind(masm as *mut Assembler, ZoneLabelRef::deref(&raw mut done));
    }
}

rt::forward!(LoadDictionaryField as GenerateCode: generate_code(this: *mut Self, masm: *mut MaglevAssembler, state: *const ProcessingState) = Self::generate_code);
