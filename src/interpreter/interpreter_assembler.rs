// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-assembler.cc, src/interpreter/interpreter-assembler.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{SmiValuesAre32Bits, kHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__utility::swap::__Cr_swap_i32_i32_ref_i32_ref_41_ae0a1;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_1_1_u16, BitField_u32_0_3_u8};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::lib::__functional::function::__Cr_function_fn_a1118;
use crate::src::builtins::copies::lib::__utility::pair::{
    make_pair_TNode_Object_TNode_Object, pair_TNode_Object_TNode_Object,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_01701, __Cr_source_location___impl_value_05651,
    __Cr_source_location___impl_value_1c9bb, __Cr_source_location___impl_value_1f536,
    __Cr_source_location___impl_value_2ccb8, __Cr_source_location___impl_value_2fdf5,
    __Cr_source_location___impl_value_30601, __Cr_source_location___impl_value_3284c,
    __Cr_source_location___impl_value_33108, __Cr_source_location___impl_value_3581a,
    __Cr_source_location___impl_value_57145, __Cr_source_location___impl_value_58bb3,
    __Cr_source_location___impl_value_5e09c, __Cr_source_location___impl_value_6fb85,
    __Cr_source_location___impl_value_8a47f, __Cr_source_location___impl_value_8d6ae,
    __Cr_source_location___impl_value_9cd19, __Cr_source_location___impl_value_b9171,
    __Cr_source_location___impl_value_bb6b1, __Cr_source_location___impl_value_bebf2,
    __Cr_source_location___impl_value_bf1d3, __Cr_source_location___impl_value_c22ca,
    __Cr_source_location___impl_value_c2666, __Cr_source_location___impl_value_e35b8,
    __Cr_source_location___impl_value_ea207, __Cr_source_location___impl_value_f9b48,
    __Cr_source_location___impl_value_fe264,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_FeedbackVector, TNode_Int16T, TNode_Int8T, TNode_PairT_Object_Object, TNode_TrustedObject,
    TNode_Union_FeedbackVector_Undefined,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_MaybeObject_1,
    CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_AllocationSite,
    TypedCodeAssemblerVariable_BytecodeArray, TypedCodeAssemblerVariable_Context,
    TypedCodeAssemblerVariable_ExternalReference, TypedCodeAssemblerVariable_HeapObject,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_Numeric, TypedCodeAssemblerVariable_Smi,
    TypedCodeAssemblerVariable_Uint32T,
};
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::InterpreterDispatchDescriptor;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_BytecodeArray, TNode_Context, TNode_ExternalReference, TNode_FixedArray,
    TNode_FixedArrayBase, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny,
    TNode_JSFunction, TNode_MaybeObject, TNode_Object, TNode_RawPtrT, TNode_Smi, TNode_TaggedIndex, TNode_Uint16T,
    TNode_Uint32T, TNode_Uint8T, TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{
    BinaryOperationFeedback, ConvertReceiverMode, branch_hint, convert_receiver_mode, goto_hint,
    interpreter_push_args_mode, kBitsPerByte, kJSArgcReceiverSlots, kSystemPointerSize,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_Object, TypedCodeAssemblerVariable_RawPtrT,
    check_bounds,
};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandScale, OperandSize, implicit_register_use, op_or, operand_scale, operand_size,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::CodeWrapper;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackVector, update_feedback_mode};
use crate::src::objects::fixed_array::TrustedFixedArray;
use crate::src::objects::instance_type::JS_BOUND_FUNCTION_TYPE;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::objects::{
    Object_Conversion, SKIP_WRITE_BARRIER, UNSAFE_SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, object_conversion,
};
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use std::mem::offset_of;

impl InterpreterAssembler {
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
        (*this).bytecode_ = bytecode;
        (*this).operand_scale_ = operand_scale;
        TypedCodeAssemblerVariable_RawPtrT::ctor(
            &raw mut (*this).interpreted_frame_pointer_,
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable_BytecodeArray::ctor(
            &raw mut (*this).bytecode_array_,
            CodeAssembler::Parameter_BytecodeArray(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kBytecodeArray,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58bb3.p() }),
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut (*this).bytecode_offset_,
            CodeAssembler::UncheckedParameter_IntPtrT(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kBytecodeOffset,
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable_ExternalReference::ctor(
            &raw mut (*this).dispatch_table_,
            CodeAssembler::UncheckedParameter_ExternalReference(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kDispatchTable,
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut (*this).accumulator_,
            CodeAssembler::Parameter_Object(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kAccumulator,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e09c.p() }),
            ),
            this as *mut CodeAssembler,
        );
        (*this).implicit_register_use_ = implicit_register_use::kNone;
        (*this).made_call_ = false;
        (*this).reloaded_frame_ptr_ = false;
        (*this).bytecode_array_valid_ = true;
        {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            rt::large_temp!(t_2, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_bbd5a(
                t_1.p(),
                InterpreterAssembler_ctor_Lambda_59 { this_: this },
            );
            CodeAssembler::RegisterCallGenerationCallbacks(this as *mut CodeAssembler, t_1.live(), {
                __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_36ef1(
                    t_2.p(),
                    InterpreterAssembler_ctor_Lambda_60 { this_: this },
                );
                t_2.live()
            });
        }
        // Save the bytecode offset immediately if bytecode will make a call along
        // the critical path, or it is a return bytecode.
        if Bytecodes::MakesCallAlongCriticalPath(bytecode) || Bytecodes::Returns(bytecode) {
            Self::SaveBytecodeOffset(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler_ctor_Lambda_59 {
    pub this_: *mut InterpreterAssembler,
}

impl InterpreterAssembler_ctor_Lambda_59 {
    #[inline]
    pub unsafe fn call(this: *const Self) { InterpreterAssembler::CallPrologue((*this).this_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler_ctor_Lambda_60 {
    pub this_: *mut InterpreterAssembler,
}

impl InterpreterAssembler_ctor_Lambda_60 {
    #[inline]
    pub unsafe fn call(this: *const Self) { InterpreterAssembler::CallEpilogue((*this).this_); }
}

impl InterpreterAssembler {
    pub unsafe fn dtor(this: *mut Self) {
        CodeAssembler::UnregisterCallGenerationCallbacks(this as *mut CodeAssembler);
        TypedCodeAssemblerVariable_Object::dtor(&raw mut (*this).accumulator_);
        TypedCodeAssemblerVariable_ExternalReference::dtor(&raw mut (*this).dispatch_table_);
        TypedCodeAssemblerVariable_IntPtrT::dtor(&raw mut (*this).bytecode_offset_);
        TypedCodeAssemblerVariable_BytecodeArray::dtor(&raw mut (*this).bytecode_array_);
        TypedCodeAssemblerVariable_RawPtrT::dtor(&raw mut (*this).interpreted_frame_pointer_);
        CodeStubAssembler::dtor(this as *mut CodeStubAssembler);
    }

    pub unsafe fn GetInterpretedFramePointer(this: *mut Self) -> TNode_RawPtrT {
        if !CodeAssemblerVariable::IsBound(&raw const (*this).interpreted_frame_pointer_.base) {
            TypedCodeAssemblerVariable_RawPtrT::op_assign(
                &raw mut (*this).interpreted_frame_pointer_,
                CodeAssembler::LoadParentFramePointer(this as *mut CodeAssembler),
            );
        } else if Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_)
            && (*this).made_call_
            && !(*this).reloaded_frame_ptr_
        {
            TypedCodeAssemblerVariable_RawPtrT::op_assign(
                &raw mut (*this).interpreted_frame_pointer_,
                CodeAssembler::LoadParentFramePointer(this as *mut CodeAssembler),
            );
            (*this).reloaded_frame_ptr_ = true;
        }
        TypedCodeAssemblerVariable_RawPtrT::value(&raw const (*this).interpreted_frame_pointer_)
    }

    pub unsafe fn BytecodeOffset(this: *mut Self) -> TNode_IntPtrT {
        if Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_)
            && (*this).made_call_
            && TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).bytecode_offset_).to_Node_ptr()
                == CodeAssembler::UncheckedParameter_IntPtrT(
                    this as *mut CodeAssembler,
                    InterpreterDispatchDescriptor::kBytecodeOffset,
                )
                .to_Node_ptr()
        {
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut (*this).bytecode_offset_,
                Self::ReloadBytecodeOffset(this),
            );
        }
        TypedCodeAssemblerVariable_IntPtrT::value(&raw const (*this).bytecode_offset_)
    }

    pub unsafe fn ReloadBytecodeOffset(this: *mut Self) -> TNode_IntPtrT {
        let mut offset = Self::LoadAndUntagRegister(this, Register::bytecode_offset());
        if Self::operand_scale(this) != operand_scale::kSingle {
            // Add one to the offset such that it points to the actual bytecode rather
            // than the Wide / ExtraWide prefix bytecode.
            offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                offset,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
            );
        }
        offset
    }

    pub unsafe fn SaveBytecodeOffset(this: *mut Self) {
        let mut bytecode_offset = Self::BytecodeOffset(this);
        if Self::operand_scale(this) != operand_scale::kSingle {
            // Subtract one from the bytecode_offset such that it points to the Wide /
            // ExtraWide prefix bytecode.
            bytecode_offset = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                this as *mut CodeAssembler,
                Self::BytecodeOffset(this),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
            );
        }
        let store_offset: i32 = Register::bytecode_offset().ToOperand().wrapping_mul(kSystemPointerSize);
        let base = Self::GetInterpretedFramePointer(this);
        if SmiValuesAre32Bits() {
            let mut zero_offset: i32 = store_offset.wrapping_add(4);
            let mut payload_offset = store_offset;
            __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(&raw mut zero_offset, &raw mut payload_offset);
            CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                this as *mut CodeAssembler,
                machine_representation::kWord32,
                base.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, zero_offset as isize).to_Node_ptr(),
                CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0).to_Node_ptr(),
            );
            CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                this as *mut CodeAssembler,
                machine_representation::kWord32,
                base.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, payload_offset as isize).to_Node_ptr(),
                CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, bytecode_offset).to_Node_ptr(),
            );
        } else {
            CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
                this as *mut CodeAssembler,
                base,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, store_offset as isize),
                TNode_Object::new_Smi(CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, bytecode_offset)),
            );
        }
    }

    pub unsafe fn BytecodeArrayTaggedPointer(this: *mut Self) -> TNode_BytecodeArray {
        // Force a re-load of the bytecode array after every call in case the debugger
        // has been activated.
        if !(*this).bytecode_array_valid_ {
            TypedCodeAssemblerVariable_BytecodeArray::op_assign(
                &raw mut (*this).bytecode_array_,
                CodeAssembler::TrustedCast_BytecodeArray_Object(
                    this as *mut CodeAssembler,
                    Self::LoadRegister(this, Register::bytecode_array()),
                    c"from trusted register".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
            );
            (*this).bytecode_array_valid_ = true;
        }
        TypedCodeAssemblerVariable_BytecodeArray::value(&raw const (*this).bytecode_array_)
    }

    pub unsafe fn UpdateEmbeddedFeedback_BinaryOperationFeedback(
        this: *mut Self,
        feedback: TNode_Smi,
        feedback_operand_index: i32,
    ) {
        let feedback_index_offset = Self::BytecodeOperandOffset(this, feedback_operand_index);
        CodeStubAssembler::UpdateEmbeddedFeedback_BinaryOperationFeedback(
            this as *mut CodeStubAssembler,
            feedback,
            Self::BytecodeArrayTaggedPointer(this),
            feedback_index_offset,
        );
    }

    pub unsafe fn UpdateEmbeddedFeedback_CompareOperationFeedback(
        this: *mut Self,
        feedback: TNode_Smi,
        feedback_operand_index: i32,
    ) {
        let feedback_index_offset = Self::BytecodeOperandOffset(this, feedback_operand_index);
        CodeStubAssembler::UpdateEmbeddedFeedback_CompareOperationFeedback(
            this as *mut CodeStubAssembler,
            feedback,
            Self::BytecodeArrayTaggedPointer(this),
            feedback_index_offset,
        );
    }

    pub unsafe fn DispatchTablePointer(this: *mut Self) -> TNode_ExternalReference {
        if Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_)
            && (*this).made_call_
            && TypedCodeAssemblerVariable_ExternalReference::value(&raw const (*this).dispatch_table_).to_Node_ptr()
                == CodeAssembler::UncheckedParameter_ExternalReference(
                    this as *mut CodeAssembler,
                    InterpreterDispatchDescriptor::kDispatchTable,
                )
                .to_Node_ptr()
        {
            TypedCodeAssemblerVariable_ExternalReference::op_assign(
                &raw mut (*this).dispatch_table_,
                CodeAssembler::ExternalConstant(
                    this as *mut CodeAssembler,
                    ExternalReference::interpreter_dispatch_table_address(CodeAssembler::isolate(
                        this as *const CodeAssembler,
                    )),
                ),
            );
        }
        TypedCodeAssemblerVariable_ExternalReference::value(&raw const (*this).dispatch_table_)
    }

    pub unsafe fn GetAccumulatorUnchecked(this: *mut Self) -> TNode_Object {
        TypedCodeAssemblerVariable_Object::value(&raw const (*this).accumulator_)
    }

    pub unsafe fn GetAccumulator(this: *mut Self) -> TNode_Object {
        (*this).implicit_register_use_ = op_or((*this).implicit_register_use_, implicit_register_use::kReadAccumulator);
        Self::GetAccumulatorUnchecked(this)
    }

    pub unsafe fn SetAccumulator(this: *mut Self, value: TNode_Object) {
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut (*this).accumulator_, value);
    }

    pub unsafe fn ClobberAccumulator(this: *mut Self, clobber_value: TNode_Object) {
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kClobberAccumulator);
        TypedCodeAssemblerVariable_Object::op_assign(&raw mut (*this).accumulator_, clobber_value);
    }

    pub unsafe fn GetContext(this: *mut Self) -> TNode_Context {
        CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            Self::LoadRegister(this, Register::current_context()),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn SetContext(this: *mut Self, value: TNode_Context) {
        Self::StoreRegister(this, TNode_Object::new_Context(value), Register::current_context());
    }

    pub unsafe fn GetContextAtDepth(this: *mut Self, context: TNode_Context, depth: TNode_Uint32T) -> TNode_Context {
        let mut cur_context = rt::room!(TypedCodeAssemblerVariable_Context);
        TypedCodeAssemblerVariable_Context::ctor(&raw mut cur_context, context, this as *mut CodeAssembler);
        let _cur_context = rt::guard(&raw mut cur_context);
        let mut cur_depth = rt::room!(TypedCodeAssemblerVariable_Uint32T);
        TypedCodeAssemblerVariable_Uint32T::ctor_TNode_Uint32T(&raw mut cur_depth, depth, this as *mut CodeAssembler);
        let _cur_depth = rt::guard(&raw mut cur_depth);
        let mut context_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut context_found, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _context_found = rt::guard(&raw mut context_found);
        let mut context_search = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut context_search,
            this as *mut CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut cur_depth as *mut CodeAssemblerVariable,
                    &raw mut cur_context as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _context_search = rt::guard(&raw mut context_search);
        // Fast path if the depth is 0.
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(depth),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut context_found,
            &raw mut context_search,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut context_search);
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut cur_depth,
            CodeAssembler::Unsigned_TNode_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Int32Sub_TNode_Word32T(
                    this as *mut CodeAssembler,
                    TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const cur_depth)),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 1)),
                ),
            ),
        );
        TypedCodeAssemblerVariable_Context::op_assign(
            &raw mut cur_context,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TypedCodeAssemblerVariable_Context::value(&raw const cur_context),
                    Context::PREVIOUS_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const cur_depth)),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut context_found,
            &raw mut context_search,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut context_found);
        TypedCodeAssemblerVariable_Context::value(&raw const cur_context)
    }

    pub unsafe fn RegisterLocation_TNode_IntPtrT(this: *mut Self, reg_index: TNode_IntPtrT) -> TNode_IntPtrT {
        CodeAssembler::Signed(
            this as *mut CodeAssembler,
            CodeAssembler::IntPtrAdd(
                this as *mut CodeAssembler,
                TNode_WordT::new_RawPtrT(Self::GetInterpretedFramePointer(this)),
                TNode_WordT::new_IntPtrT(Self::RegisterFrameOffset(this, reg_index)),
            ),
        )
    }

    pub unsafe fn RegisterLocation(this: *mut Self, reg: Register) -> TNode_IntPtrT {
        Self::RegisterLocation_TNode_IntPtrT(
            this,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, reg.ToOperand() as isize),
        )
    }

    pub unsafe fn RegisterFrameOffset(this: *mut Self, index: TNode_IntPtrT) -> TNode_IntPtrT {
        CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn LoadRegister_TNode_IntPtrT(this: *mut Self, reg_index: TNode_IntPtrT) -> TNode_Object {
        CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this).to_Node_ptr(),
            Self::RegisterFrameOffset(this, reg_index),
        )
    }

    pub unsafe fn LoadRegister(this: *mut Self, reg: Register) -> TNode_Object {
        CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this).to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                reg.ToOperand().wrapping_mul(kSystemPointerSize) as isize,
            ),
        )
    }

    pub unsafe fn LoadAndUntagRegister(this: *mut Self, reg: Register) -> TNode_IntPtrT {
        let base = Self::GetInterpretedFramePointer(this);
        let mut index: i32 = reg.ToOperand().wrapping_mul(kSystemPointerSize);
        if SmiValuesAre32Bits() {
            index = index.wrapping_add(4);
            CodeAssembler::ChangeInt32ToIntPtr(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(CodeAssembler::Load_Int32T_TNode_WordT(
                    this as *mut CodeAssembler,
                    base.to_Node_ptr(),
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, index as isize)),
                )),
            )
        } else {
            CodeStubAssembler::SmiToIntPtr(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    CodeAssembler::LoadFullTagged_TNode_IntPtrT(
                        this as *mut CodeAssembler,
                        base.to_Node_ptr(),
                        CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, index as isize),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            )
        }
    }

    pub unsafe fn LoadRegisterAtOperandIndex(this: *mut Self, operand_index: i32) -> TNode_Object {
        Self::LoadRegister_TNode_IntPtrT(this, Self::BytecodeOperandReg(this, operand_index))
    }

    pub unsafe fn LoadRegisterPairAtOperandIndex(
        this: *mut Self,
        operand_index: i32,
    ) -> pair_TNode_Object_TNode_Object {
        let first_reg_index = Self::BytecodeOperandReg(this, operand_index);
        let second_reg_index = Self::NextRegister(this, first_reg_index);
        make_pair_TNode_Object_TNode_Object(
            Self::LoadRegister_TNode_IntPtrT(this, first_reg_index),
            Self::LoadRegister_TNode_IntPtrT(this, second_reg_index),
        )
    }

    pub unsafe fn GetRegisterListAtOperandIndex(
        this: *mut Self,
        operand_index: i32,
    ) -> InterpreterAssembler_RegListNodePair {
        let base_reg = Self::RegisterLocation_TNode_IntPtrT(this, Self::BytecodeOperandReg(this, operand_index));
        let reg_count = Self::BytecodeOperandCount(this, operand_index.wrapping_add(1));
        InterpreterAssembler_RegListNodePair::new(base_reg, TNode_Word32T::new_Uint32T(reg_count))
    }

    pub unsafe fn LoadRegisterFromRegisterList(
        this: *mut Self,
        reg_list: *const InterpreterAssembler_RegListNodePair,
        index: i32,
    ) -> TNode_Object {
        let location = Self::RegisterLocationInRegisterList(this, reg_list, index);
        CodeAssembler::LoadFullTagged(this as *mut CodeAssembler, location.to_Node_ptr())
    }

    pub unsafe fn StoreRegisterFromRegisterList(
        this: *mut Self,
        value: TNode_Object,
        reg_list: *const InterpreterAssembler_RegListNodePair,
        index: TNode_IntPtrT,
    ) {
        let location = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                this as *mut CodeAssembler,
                (*reg_list).base_reg_location(),
                Self::RegisterFrameOffset(this, index),
            )),
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::ReinterpretCast_RawPtrT(this as *mut CodeAssembler, location.to_Node_ptr()),
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            value,
        );
    }

    pub unsafe fn RegisterLocationInRegisterList(
        this: *mut Self,
        reg_list: *const InterpreterAssembler_RegListNodePair,
        index: i32,
    ) -> TNode_IntPtrT {
        let offset =
            Self::RegisterFrameOffset(this, CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, index as isize));
        // Register indexes are negative, so subtract index from base location to get
        // location.
        CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                this as *mut CodeAssembler,
                (*reg_list).base_reg_location(),
                offset,
            )),
        )
    }

    pub unsafe fn StoreRegister(this: *mut Self, value: TNode_Object, reg: Register) {
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this),
            CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                reg.ToOperand().wrapping_mul(kSystemPointerSize) as isize,
            ),
            value,
        );
    }

    pub unsafe fn StoreRegister_TNode_IntPtrT(this: *mut Self, value: TNode_Object, reg_index: TNode_IntPtrT) {
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this),
            Self::RegisterFrameOffset(this, reg_index),
            value,
        );
    }

    pub unsafe fn StoreRegisterForShortStar(this: *mut Self, value: TNode_Object, opcode: TNode_WordT) {
        (*this).implicit_register_use_ = op_or((*this).implicit_register_use_, implicit_register_use::kWriteShortStar);
        // Compute the constant that we can add to a Bytecode value to map the range
        // [Bytecode::kStar15, Bytecode::kStar0] to the range
        // [Register(15).ToOperand(), Register(0).ToOperand()].
        let short_star_to_operand: i32 = -222;
        // Make sure the values count in the right direction.
        let offset = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::RegisterFrameOffset(this, CodeAssembler::Signed(this as *mut CodeAssembler, opcode)),
            CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                short_star_to_operand.wrapping_mul(kSystemPointerSize) as isize,
            ),
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this),
            offset,
            value,
        );
    }

    pub unsafe fn StoreRegisterAtOperandIndex(this: *mut Self, value: TNode_Object, operand_index: i32) {
        Self::StoreRegister_TNode_IntPtrT(this, value, Self::BytecodeOperandReg(this, operand_index));
    }

    pub unsafe fn StoreRegisterPairAtOperandIndex(
        this: *mut Self,
        value1: TNode_Object,
        value2: TNode_Object,
        operand_index: i32,
    ) {
        let first_reg_index = Self::BytecodeOperandReg(this, operand_index);
        Self::StoreRegister_TNode_IntPtrT(this, value1, first_reg_index);
        let second_reg_index = Self::NextRegister(this, first_reg_index);
        Self::StoreRegister_TNode_IntPtrT(this, value2, second_reg_index);
    }

    pub unsafe fn StoreRegisterTripleAtOperandIndex(
        this: *mut Self,
        value1: TNode_Object,
        value2: TNode_Object,
        value3: TNode_Object,
        operand_index: i32,
    ) {
        let first_reg_index = Self::BytecodeOperandReg(this, operand_index);
        Self::StoreRegister_TNode_IntPtrT(this, value1, first_reg_index);
        let second_reg_index = Self::NextRegister(this, first_reg_index);
        Self::StoreRegister_TNode_IntPtrT(this, value2, second_reg_index);
        let third_reg_index = Self::NextRegister(this, second_reg_index);
        Self::StoreRegister_TNode_IntPtrT(this, value3, third_reg_index);
    }

    pub unsafe fn NextRegister(this: *mut Self, reg_index: TNode_IntPtrT) -> TNode_IntPtrT {
        // Register indexes are negative, so the next index is minus one.
        CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                reg_index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, -1),
            )),
        )
    }

    pub unsafe fn OperandOffset(this: *mut Self, operand_index: i32) -> TNode_IntPtrT {
        CodeAssembler::IntPtrConstant(
            this as *mut CodeAssembler,
            Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this)) as isize,
        )
    }

    pub unsafe fn BytecodeOperandUnsignedByte(this: *mut Self, operand_index: i32) -> TNode_Uint8T {
        let operand_offset = Self::OperandOffset(this, operand_index);
        CodeAssembler::Load_Uint8T_TNode_WordT(
            this as *mut CodeAssembler,
            Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                Self::BytecodeOffset(this),
                operand_offset,
            )),
        )
    }

    pub unsafe fn BytecodeOperandSignedByte(this: *mut Self, operand_index: i32) -> TNode_Int8T {
        let operand_offset = Self::OperandOffset(this, operand_index);
        CodeAssembler::Load_Int8T(
            this as *mut CodeAssembler,
            Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                Self::BytecodeOffset(this),
                operand_offset,
            )),
        )
    }

    pub unsafe fn BytecodeOperandReadUnaligned(
        this: *mut Self,
        relative_offset: i32,
        result_type: MachineType,
    ) -> TNode_Word32T {
        let mut count: i32 = 0;
        match result_type.representation() {
            machine_representation::kWord16 => {
                count = 2;
            }
            machine_representation::kWord32 => {
                count = 4;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let msb_type: MachineType = if result_type.IsSigned() { MachineType::Int8() } else { MachineType::Uint8() };
        let kStep: i32 = -1;
        let msb_offset: i32 = count.wrapping_sub(1);
        let mut bytes: [TNode_Word32T; 4] = {
            let mut v_1 = rt::room!([TNode_Word32T; 4]);
            rt::construct_array(&raw mut v_1 as *mut TNode_Word32T, 4usize, |e_2| *e_2 = TNode_Word32T::new());
            v_1
        };
        for i in 0..count {
            let machine_type: MachineType = if i == 0 { msb_type } else { MachineType::Uint8() };
            let offset = CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                relative_offset.wrapping_add(msb_offset).wrapping_add(i.wrapping_mul(kStep)) as isize,
            );
            let array_offset =
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), offset);
            *(&raw mut bytes as *mut TNode_Word32T).offset(i as isize) = CodeAssembler::UncheckedCast_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Load_Node_ptr(
                    this as *mut CodeAssembler,
                    machine_type,
                    Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                    array_offset.to_Node_ptr(),
                ),
            );
        }
        // Pack LSB to MSB.
        count = count.wrapping_sub(1);
        let mut result = *(&raw mut bytes as *mut TNode_Word32T).offset(count as isize);
        let mut i: i32 = 1;
        while {
            count = count.wrapping_sub(1);
            count
        } >= 0
        {
            let shift = CodeAssembler::Int32Constant(this as *mut CodeAssembler, i.wrapping_mul(kBitsPerByte));
            let value = CodeAssembler::Word32Shl_TNode_Word32T(
                this as *mut CodeAssembler,
                *(&raw mut bytes as *mut TNode_Word32T).offset(count as isize),
                TNode_Word32T::new_Int32T(shift),
            );
            result = CodeAssembler::Word32Or_TNode_Word32T(this as *mut CodeAssembler, value, result);
            i = i.wrapping_add(1);
        }
        result
    }

    pub unsafe fn BytecodeOperandUnsignedShort(this: *mut Self, operand_index: i32) -> TNode_Uint16T {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Uint16T_TNode_WordT(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast_Uint16T_Word32T(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Uint16()),
            )
        }
    }

    pub unsafe fn BytecodeOperandSignedShort(this: *mut Self, operand_index: i32) -> TNode_Int16T {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Int16T(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast_Int16T_Word32T(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Int16()),
            )
        }
    }

    pub unsafe fn BytecodeOperandUnsignedQuad(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Uint32T_TNode_WordT(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast_Uint32T_Word32T(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Uint32()),
            )
        }
    }

    pub unsafe fn BytecodeOperandSignedQuad(this: *mut Self, operand_index: i32) -> TNode_Int32T {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Int32T_TNode_WordT(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast_Int32T_Word32T(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Int32()),
            )
        }
    }

    pub unsafe fn BytecodeSignedOperand(
        this: *mut Self,
        operand_index: i32,
        operand_size: OperandSize,
    ) -> TNode_Int32T {
        match operand_size {
            operand_size::kByte => {
                return TNode_Int32T::new_Int8T(Self::BytecodeOperandSignedByte(this, operand_index));
            }
            operand_size::kShort => {
                return TNode_Int32T::new_Int16T(Self::BytecodeOperandSignedShort(this, operand_index));
            }
            operand_size::kQuad => return Self::BytecodeOperandSignedQuad(this, operand_index),
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn BytecodeUnsignedOperand(
        this: *mut Self,
        operand_index: i32,
        operand_size: OperandSize,
    ) -> TNode_Uint32T {
        match operand_size {
            operand_size::kByte => {
                return TNode_Uint32T::new_Uint8T(Self::BytecodeOperandUnsignedByte(this, operand_index));
            }
            operand_size::kShort => {
                return TNode_Uint32T::new_Uint16T(Self::BytecodeOperandUnsignedShort(this, operand_index));
            }
            operand_size::kQuad => return Self::BytecodeOperandUnsignedQuad(this, operand_index),
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn BytecodeOperandCount(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandFlag8(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandFlag16(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandUImm(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandUImmWord(this: *mut Self, operand_index: i32) -> TNode_UintPtrT {
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(Self::BytecodeOperandUImm(this, operand_index)),
        )
    }

    pub unsafe fn BytecodeOperandUImmSmi(this: *mut Self, operand_index: i32) -> TNode_Smi {
        CodeStubAssembler::SmiFromUint32(this as *mut CodeStubAssembler, Self::BytecodeOperandUImm(this, operand_index))
    }

    pub unsafe fn BytecodeOperandImm(this: *mut Self, operand_index: i32) -> TNode_Int32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeSignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandImmIntPtr(this: *mut Self, operand_index: i32) -> TNode_IntPtrT {
        CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Int32T(Self::BytecodeOperandImm(this, operand_index)),
        )
    }

    pub unsafe fn BytecodeOperandImmSmi(this: *mut Self, operand_index: i32) -> TNode_Smi {
        CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, Self::BytecodeOperandImm(this, operand_index))
    }

    pub unsafe fn BytecodeOperandConstantPoolIndex(this: *mut Self, operand_index: i32) -> TNode_UintPtrT {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandFeedbackSlot(this: *mut Self, operand_index: i32) -> TNode_UintPtrT {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandContextSlot(this: *mut Self, operand_index: i32) -> TNode_UintPtrT {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandCoverageSlot(this: *mut Self, operand_index: i32) -> TNode_UintPtrT {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandConstantPoolIndexSmi(this: *mut Self, operand_index: i32) -> TNode_Smi {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode_WordT::new_UintPtrT(Self::BytecodeOperandConstantPoolIndex(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandFeedbackSlotSmi(this: *mut Self, operand_index: i32) -> TNode_Smi {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode_WordT::new_UintPtrT(Self::BytecodeOperandFeedbackSlot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandContextSlotSmi(this: *mut Self, operand_index: i32) -> TNode_Smi {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode_WordT::new_UintPtrT(Self::BytecodeOperandContextSlot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandCoverageSlotSmi(this: *mut Self, operand_index: i32) -> TNode_Smi {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode_WordT::new_UintPtrT(Self::BytecodeOperandCoverageSlot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandConstantPoolIndexTaggedIndex(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode_TaggedIndex {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(Self::BytecodeOperandConstantPoolIndex(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandFeedbackSlotTaggedIndex(this: *mut Self, operand_index: i32) -> TNode_TaggedIndex {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(Self::BytecodeOperandFeedbackSlot(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandContextSlotTaggedIndex(this: *mut Self, operand_index: i32) -> TNode_TaggedIndex {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(Self::BytecodeOperandContextSlot(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandCoverageSlotTaggedIndex(this: *mut Self, operand_index: i32) -> TNode_TaggedIndex {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(Self::BytecodeOperandCoverageSlot(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandAbortReason(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandEmbeddedFeedback(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandReg(this: *mut Self, operand_index: i32) -> TNode_IntPtrT {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Int32T(Self::BytecodeSignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandRuntimeId(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandNativeContextIndex(this: *mut Self, operand_index: i32) -> TNode_UintPtrT {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandIntrinsicId(this: *mut Self, operand_index: i32) -> TNode_Uint32T {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    pub unsafe fn BytecodeOperandOffset(this: *mut Self, operand_index: i32) -> TNode_IntPtrT {
        CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::BytecodeOffset(this),
            Self::OperandOffset(this, operand_index),
        )
    }

    pub unsafe fn LoadConstantPoolEntry(this: *mut Self, index: TNode_WordT) -> TNode_Object {
        let constant_pool = CodeStubAssembler::LoadProtectedPointerField_TrustedFixedArray(
            this as *mut CodeStubAssembler,
            TNode_TrustedObject::new_BytecodeArray(Self::BytecodeArrayTaggedPointer(this)),
            offset_of!(BytecodeArray, constant_pool_) as i32,
        );
        CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_Object_Object(&mut CodeAssembler::Cast_MaybeObject(
            this as *mut CodeAssembler,
            CodeStubAssembler::LoadArrayElement_e39d(
                this as *mut CodeStubAssembler,
                constant_pool,
                TrustedFixedArray::OffsetOfDataStart_TrustedFixedArray(),
                CodeAssembler::UncheckedCast_IntPtrT_WordT(this as *mut CodeAssembler, index),
                0,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn LoadAndUntagConstantPoolEntry(this: *mut Self, index: TNode_WordT) -> TNode_IntPtrT {
        CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                Self::LoadConstantPoolEntry(this, index),
                rt::EMPTY.as_ptr(),
            )),
        )
    }

    pub unsafe fn LoadConstantPoolEntryAtOperandIndex(this: *mut Self, operand_index: i32) -> TNode_Object {
        let index = Self::BytecodeOperandConstantPoolIndex(this, operand_index);
        Self::LoadConstantPoolEntry(this, TNode_WordT::new_UintPtrT(index))
    }

    pub unsafe fn LoadAndUntagConstantPoolEntryAtOperandIndex(this: *mut Self, operand_index: i32) -> TNode_IntPtrT {
        CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                Self::LoadConstantPoolEntryAtOperandIndex(this, operand_index),
                rt::EMPTY.as_ptr(),
            )),
        )
    }

    pub unsafe fn LoadFunctionClosure(this: *mut Self) -> TNode_JSFunction {
        CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
            this as *mut CodeAssembler,
            Self::LoadRegister(this, Register::function_closure()),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn LoadFeedbackVector(this: *mut Self) -> TNode_Union_FeedbackVector_Undefined {
        CodeAssembler_CheckedNode_Object_1::to_TNode_Union_FeedbackVector_Undefined_Union_FeedbackVector_Undefined(
            &mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                Self::LoadRegister(this, Register::feedback_vector()),
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    pub unsafe fn CallPrologue(this: *mut Self) {
        if !Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_) {
            // Bytecodes that make a call along the critical path save the bytecode
            // offset in the bytecode handler's prologue. For other bytecodes, if
            // there are multiple calls in the bytecode handler, you need to spill
            // before each of them, unless SaveBytecodeOffset has explicitly been called
            // in a path that dominates _all_ of those calls (which we don't track).
            Self::SaveBytecodeOffset(this);
        }
        (*this).bytecode_array_valid_ = false;
        (*this).made_call_ = true;
    }

    pub unsafe fn CallEpilogue(this: *mut Self) {}

    pub unsafe fn CallJSAndDispatch(
        this: *mut Self,
        function: TNode_JSAny,
        context: TNode_Context,
        args: *const InterpreterAssembler_RegListNodePair,
        receiver_mode: ConvertReceiverMode,
    ) {
        let mut args_count: TNode_Word32T = (*args).reg_count();
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // Add receiver. It is not included in args as it is implicit.
            args_count = CodeAssembler::Int32Add_TNode_Word32T(
                this as *mut CodeAssembler,
                args_count,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    this as *mut CodeAssembler,
                    kJSArgcReceiverSlots,
                )),
            );
        }
        let builtin = Builtins::InterpreterPushArgsThenCall(receiver_mode, interpreter_push_args_mode::kOther);
        CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_Word32T_451b(
            this as *mut CodeAssembler,
            builtin,
            context.to_Node_ptr(),
            args_count,
            (*args).base_reg_location(),
            function,
        );
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSAndDispatch_TNode_Word32T(
        this: *mut Self,
        function: TNode_JSAny,
        context: TNode_Context,
        mut arg_count: TNode_Word32T,
        receiver_mode: ConvertReceiverMode,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_e819(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
            );
        } else {
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_TNode_Word32T(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSAndDispatch_TNode_Object_ad62(
        this: *mut Self,
        function: TNode_JSAny,
        context: TNode_Context,
        mut arg_count: TNode_Word32T,
        receiver_mode: ConvertReceiverMode,
        args: TNode_Object,
        args_6: TNode_Object,
        args_7: TNode_Object,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_2d84(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
                args,
                args_6,
                args_7,
            );
        } else {
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_c216(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                args,
                args_6,
                args_7,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSAndDispatch_TNode_Object_TNode_Object(
        this: *mut Self,
        function: TNode_JSAny,
        context: TNode_Context,
        mut arg_count: TNode_Word32T,
        receiver_mode: ConvertReceiverMode,
        args: TNode_Object,
        args_6: TNode_Object,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_acd2(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
                args,
                args_6,
            );
        } else {
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_f834(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                args,
                args_6,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSAndDispatch_TNode_Object(
        this: *mut Self,
        function: TNode_JSAny,
        context: TNode_Context,
        mut arg_count: TNode_Word32T,
        receiver_mode: ConvertReceiverMode,
        args: TNode_Object,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_2723(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
                args,
            );
        } else {
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_JSAny_c88c(
                this as *mut CodeAssembler,
                builtin,
                context.to_Node_ptr(),
                function,
                arg_count,
                args,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSWithSpreadAndDispatch(
        this: *mut Self,
        function: TNode_JSAny,
        context: TNode_Context,
        args: *const InterpreterAssembler_RegListNodePair,
        slot_id: TNode_UintPtrT,
    ) {
        let maybe_feedback_vector = Self::LoadFeedbackVector(this);
        rt::large!(receiver, __Cr_function_fn_a1118);
        __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_5ddf5(
            receiver,
            InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda { this_: this },
        );
        let _receiver = rt::guard(receiver);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            function,
            &mut rt::scoped(__Cr_function_fn_a1118::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using CallWithSpread builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf1d3.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenCall(
            convert_receiver_mode::kAny,
            interpreter_push_args_mode::kWithFinalSpread,
        );
        let args_count: TNode_Word32T = (*args).reg_count();
        CodeAssembler::TailCallBuiltinThenBytecodeDispatch_TNode_Word32T_451b(
            this as *mut CodeAssembler,
            builtin,
            context.to_Node_ptr(),
            args_count,
            (*args).base_reg_location(),
            function,
        );
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda {
    pub this_: *mut InterpreterAssembler,
}

impl InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode_Object_1 {
        CodeAssembler::Cast_Object(
            (*this).this_ as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex((*this).this_, 1),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl InterpreterAssembler {
    pub unsafe fn Construct(
        this: *mut Self,
        target: TNode_JSAny,
        context: TNode_Context,
        new_target: TNode_JSAny,
        args: *const InterpreterAssembler_RegListNodePair,
        slot_id: TNode_UintPtrT,
        maybe_feedback_vector: TNode_Union_FeedbackVector_Undefined,
    ) -> TNode_Object {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut var_site = rt::room!(TypedCodeAssemblerVariable_AllocationSite);
        TypedCodeAssemblerVariable_AllocationSite::ctor(&raw mut var_site, this as *mut CodeAssembler);
        let _var_site = rt::guard(&raw mut var_site);
        let mut return_result = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut return_result, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _return_result = rt::guard(&raw mut return_result);
        let mut try_fast_construct = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_fast_construct,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_fast_construct = rt::guard(&raw mut try_fast_construct);
        let mut construct_generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut construct_generic,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _construct_generic = rt::guard(&raw mut construct_generic);
        let mut construct_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut construct_array,
            this as *mut CodeAssembler,
            &raw mut var_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _construct_array = rt::guard(&raw mut construct_array);
        let args_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, (*args).reg_count());
        // TODO(42200059): Propagate TaggedIndex usage.
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            target,
            new_target,
            maybe_feedback_vector,
            CodeStubAssembler::IntPtrToTaggedIndex(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed(this as *mut CodeAssembler, TNode_WordT::new_UintPtrT(slot_id)),
            ),
            update_feedback_mode::kOptionalFeedback,
            &raw mut try_fast_construct,
            &raw mut construct_array,
            &raw mut var_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut try_fast_construct);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using FastConstruct builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9171.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(target),
            )),
            &raw mut construct_generic,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSFunction(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                    this as *mut CodeAssembler,
                    target,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut construct_generic,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_e4f5(
                this as *mut CodeAssembler,
                builtin::InterpreterPushArgsThenFastConstructFunction,
                TNode_Object::new_Context(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut construct_generic);
        // TODO(bmeurer): Remove the generic type_info parameter from the Construct.
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using Construct builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea207.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(interpreter_push_args_mode::kOther);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_e4f5(
                this as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut construct_array);
        // TODO(bmeurer): Introduce a dedicated builtin to deal with the Array
        // constructor feedback collection inside of Ignition.
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using ConstructArray builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2fdf5.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(interpreter_push_args_mode::kArrayFunction);
        TypedCodeAssemblerVariable_Object::op_assign(
            &raw mut var_result,
            CodeAssembler::CallBuiltin_Object_a6aa(
                this as *mut CodeAssembler,
                builtin,
                TNode_Object::new_Context(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                TypedCodeAssemblerVariable_AllocationSite::value(&raw const var_site),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut return_result);
        TypedCodeAssemblerVariable_Object::value(&raw const var_result)
    }

    pub unsafe fn ConstructWithSpread(
        this: *mut Self,
        target: TNode_JSAny,
        context: TNode_Context,
        new_target: TNode_JSAny,
        args: *const InterpreterAssembler_RegListNodePair,
        slot_id: TNode_UintPtrT,
    ) -> TNode_Object {
        // TODO(syg): Is the feedback collection logic here the same as
        // CollectConstructFeedback?
        let mut extra_checks = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut extra_checks, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _extra_checks = rt::guard(&raw mut extra_checks);
        let mut construct = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut construct, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _construct = rt::guard(&raw mut construct);
        let maybe_feedback_vector =
            TNode_HeapObject::new_Union_FeedbackVector_Undefined(Self::LoadFeedbackVector(this));
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_HeapObject(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d6ae.p() }),
            )),
            &raw mut construct,
            goto_hint::kNone,
        );
        let feedback_vector = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_FeedbackVector_FeedbackVector(
            &mut CodeAssembler::Cast_HeapObject(this as *mut CodeAssembler, maybe_feedback_vector, rt::EMPTY.as_ptr()),
        );
        // Increment the call count.
        CodeStubAssembler::IncrementCallCount(this as *mut CodeStubAssembler, feedback_vector, slot_id);
        // Check if we have monomorphic {new_target} feedback already.
        let feedback = CodeAssembler_CheckedNode_MaybeObject_1::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_MaybeObject(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot_UintPtrT(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot_id,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakReferenceToObject(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_HeapObjectReference(feedback),
                TNode_Object::new_JSAny(new_target),
            )),
            &raw mut construct,
            &raw mut extra_checks,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut extra_checks);
        {
            let mut check_initialized = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_initialized,
                this as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_initialized = rt::guard(&raw mut check_initialized);
            let mut initialize = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut initialize, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _initialize = rt::guard(&raw mut initialize);
            let mut mark_megamorphic = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut mark_megamorphic,
                this as *mut CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _mark_megamorphic = rt::guard(&raw mut mark_megamorphic);
            // Check if it is a megamorphic {new_target}.
            CodeAssembler::Comment(
                this as *mut CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"check if megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57145.p() }),
                ),
            );
            let is_megamorphic = CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObjectReference(feedback),
                TNode_0ae0::new_Symbol(CodeAssembler::HeapConstantNoHole_Symbol(
                    this as *mut CodeAssembler,
                    FeedbackVector::MegamorphicSentinel(CodeAssembler::isolate(this as *const CodeAssembler)),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8a47f.p() }),
            );
            CodeAssembler::GotoIf(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(is_megamorphic),
                &raw mut construct,
                goto_hint::kNone,
            );
            CodeAssembler::Comment(
                this as *mut CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"check if weak reference".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3284c.p() }),
                ),
            );
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsWeakOrCleared_TNode_HeapObjectReference(
                    this as *mut CodeStubAssembler,
                    feedback,
                )),
                &raw mut check_initialized,
                goto_hint::kNone,
            );
            // If the weak reference is cleared, we have a new chance to become
            // monomorphic.
            CodeAssembler::Comment(
                this as *mut CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"check if weak reference is cleared".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2666.p() }),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCleared(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_HeapObjectReference(feedback),
                )),
                &raw mut initialize,
                &raw mut mark_megamorphic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_initialized);
            // Check if it is uninitialized.
            CodeAssembler::Comment(
                this as *mut CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"check if uninitialized".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bebf2.p() }),
                ),
            );
            let is_uninitialized = CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_HeapObjectReference(feedback),
                TNode_0ae0::new_ReadOnly_Symbol(CodeStubAssembler::UninitializedSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6fb85.p() }),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(is_uninitialized),
                &raw mut initialize,
                &raw mut mark_megamorphic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut initialize);
            {
                CodeAssembler::Comment(
                    this as *mut CodeAssembler,
                    CodeAssembler_MessageWithSourceLocation::new(
                        c"check if function in same native context".as_ptr(),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_2ccb8.p(),
                        }),
                    ),
                );
                CodeAssembler::GotoIf(
                    this as *mut CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode_MaybeObject::new_JSAny(new_target),
                    )),
                    &raw mut mark_megamorphic,
                    goto_hint::kNone,
                );
                let mut var_current = rt::room!(TypedCodeAssemblerVariable_HeapObject);
                TypedCodeAssemblerVariable_HeapObject::ctor_TNode_HeapObject(
                    &raw mut var_current,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        this as *mut CodeAssembler,
                        new_target,
                        rt::EMPTY.as_ptr(),
                    )),
                    this as *mut CodeAssembler,
                );
                let _var_current = rt::guard(&raw mut var_current);
                let mut loop_ = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    &raw mut loop_,
                    this as *mut CodeAssembler,
                    &raw mut var_current as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _loop = rt::guard(&raw mut loop_);
                let mut done_loop = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut done_loop,
                    this as *mut CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _done_loop = rt::guard(&raw mut done_loop);
                CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
                {
                    let mut if_boundfunction = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_boundfunction,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_boundfunction = rt::guard(&raw mut if_boundfunction);
                    let mut if_function = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut if_function,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_function = rt::guard(&raw mut if_function);
                    let current = TypedCodeAssemblerVariable_HeapObject::value(&raw const var_current);
                    let current_instance_type =
                        CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, current);
                    CodeAssembler::GotoIf(
                        this as *mut CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::InstanceTypeEqual(
                            this as *mut CodeStubAssembler,
                            TNode_Int32T::new_Uint16T(current_instance_type),
                            JS_BOUND_FUNCTION_TYPE as i32,
                        )),
                        &raw mut if_boundfunction,
                        goto_hint::kNone,
                    );
                    CodeAssembler::Branch_TNode_IntegralT(
                        this as *mut CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSFunctionInstanceType(
                            this as *mut CodeStubAssembler,
                            TNode_Int32T::new_Uint16T(current_instance_type),
                        )),
                        &raw mut if_function,
                        &raw mut mark_megamorphic,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_function);
                    // Check that the JSFunction {current} is in the current native
                    // context.
                    let current_context =
                        CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
                            this as *mut CodeAssembler,
                            CodeStubAssembler::LoadObjectField(
                                this as *mut CodeStubAssembler,
                                current,
                                offset_of!(JSFunction, context_) as i32,
                            ),
                            rt::EMPTY.as_ptr(),
                        ));
                    let current_native_context =
                        CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, current_context);
                    CodeAssembler::Branch_TNode_IntegralT(
                        this as *mut CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                            this as *mut CodeStubAssembler,
                            TNode_0ae0::new_NativeContext(CodeStubAssembler::LoadNativeContext(
                                this as *mut CodeStubAssembler,
                                context,
                            )),
                            TNode_0ae0::new_NativeContext(current_native_context),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_e35b8.p(),
                            }),
                        )),
                        &raw mut done_loop,
                        &raw mut mark_megamorphic,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_boundfunction);
                    // Continue with the [[BoundTargetFunction]] of {current}.
                    TypedCodeAssemblerVariable_HeapObject::op_assign(
                        &raw mut var_current,
                        CodeStubAssembler::LoadObjectField_HeapObject(
                            this as *mut CodeStubAssembler,
                            current,
                            offset_of!(JSBoundFunction, bound_target_function_) as i32,
                        ),
                    );
                    CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_loop);
                CodeStubAssembler::StoreWeakReferenceInFeedbackVector(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot_id,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        this as *mut CodeAssembler,
                        new_target,
                        rt::EMPTY.as_ptr(),
                    )),
                    0,
                );
                CodeStubAssembler::ReportFeedbackUpdate(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot_id,
                    c"ConstructWithSpread:Initialize".as_ptr(),
                );
                CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut construct);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut mark_megamorphic);
            // MegamorphicSentinel is an immortal immovable object so
            // write-barrier is not needed.
            CodeAssembler::Comment(
                this as *mut CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"transition to megamorphic".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb6b1.p() }),
                ),
            );
            CodeStubAssembler::StoreFeedbackVectorSlot(
                this as *mut CodeStubAssembler,
                feedback_vector,
                slot_id,
                TNode_0ae0::new_Symbol(CodeAssembler::HeapConstantNoHole_Symbol(
                    this as *mut CodeAssembler,
                    FeedbackVector::MegamorphicSentinel(CodeAssembler::isolate(this as *const CodeAssembler)),
                )),
                SKIP_WRITE_BARRIER,
                0,
            );
            CodeStubAssembler::ReportFeedbackUpdate(
                this as *mut CodeStubAssembler,
                feedback_vector,
                slot_id,
                c"ConstructWithSpread:TransitionMegamorphic".as_ptr(),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut construct);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut construct);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using ConstructWithSpread builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c9bb.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(interpreter_push_args_mode::kWithFinalSpread);
        let args_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, (*args).reg_count());
        CodeAssembler::CallBuiltin_Object_e4f5(
            this as *mut CodeAssembler,
            builtin,
            TNode_Object::new_Context(context),
            args_count,
            (*args).base_reg_location(),
            target,
            new_target,
            CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
        )
    }

    // TODO(v8:13249): Add a FastConstruct variant to avoid pushing arguments twice
    // (once here, and once again in construct stub).
    pub unsafe fn ConstructForwardAllArgs(
        this: *mut Self,
        target: TNode_JSAny,
        context: TNode_Context,
        new_target: TNode_JSAny,
        slot_id: TNode_TaggedIndex,
    ) -> TNode_Object {
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut var_site = rt::room!(TypedCodeAssemblerVariable_AllocationSite);
        TypedCodeAssemblerVariable_AllocationSite::ctor(&raw mut var_site, this as *mut CodeAssembler);
        let _var_site = rt::guard(&raw mut var_site);
        let mut construct = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut construct, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _construct = rt::guard(&raw mut construct);
        let maybe_feedback_vector = Self::LoadFeedbackVector(this);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode_Object::new_Union_FeedbackVector_Undefined(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3581a.p() }),
            )),
            &raw mut construct,
            goto_hint::kNone,
        );
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            target,
            new_target,
            maybe_feedback_vector,
            slot_id,
            update_feedback_mode::kOptionalFeedback,
            &raw mut construct,
            &raw mut construct,
            &raw mut var_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut construct);
        CodeAssembler::CallBuiltin_Object_TNode_JSAny_TNode_JSAny(
            this as *mut CodeAssembler,
            builtin::InterpreterForwardAllArgsThenConstruct,
            TNode_Object::new_Context(context),
            target,
            new_target,
        )
    }

    pub unsafe fn CallRuntimeN_Object(
        this: *mut Self,
        function_id: TNode_Uint32T,
        context: TNode_Context,
        args: *const InterpreterAssembler_RegListNodePair,
        return_count: i32,
    ) -> TNode_Object {
        // Get the function entry from the function id.
        let function_table = CodeAssembler::ReinterpretCast_RawPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::ExternalConstant(
                this as *mut CodeAssembler,
                ExternalReference::runtime_function_table_address(CodeAssembler::isolate(this as *const CodeAssembler)),
            )
            .to_Node_ptr(),
        );
        let function_offset = CodeAssembler::Int32Mul_TNode_Word32T(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(function_id),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                size_of::<Runtime_Function>() as i32,
            )),
        );
        let function = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode_WordT::new_RawPtrT(function_table),
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, function_offset)),
        );
        let function_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            function.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                offset_of!(Runtime_Function, entry) as isize,
            )),
        );
        let centry = Builtins::InterpreterCEntry(return_count);
        CodeAssembler::CallBuiltin_Object_9c07(
            this as *mut CodeAssembler,
            centry,
            TNode_Object::new_Context(context),
            (*args).reg_count(),
            (*args).base_reg_location(),
            function_entry,
        )
    }

    pub unsafe fn CallRuntimeN_PairT_Object_Object(
        this: *mut Self,
        function_id: TNode_Uint32T,
        context: TNode_Context,
        args: *const InterpreterAssembler_RegListNodePair,
        return_count: i32,
    ) -> TNode_PairT_Object_Object {
        // Get the function entry from the function id.
        let function_table = CodeAssembler::ReinterpretCast_RawPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::ExternalConstant(
                this as *mut CodeAssembler,
                ExternalReference::runtime_function_table_address(CodeAssembler::isolate(this as *const CodeAssembler)),
            )
            .to_Node_ptr(),
        );
        let function_offset = CodeAssembler::Int32Mul_TNode_Word32T(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint32T(function_id),
            TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                size_of::<Runtime_Function>() as i32,
            )),
        );
        let function = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode_WordT::new_RawPtrT(function_table),
            TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, function_offset)),
        );
        let function_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            function.to_Node_ptr(),
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                offset_of!(Runtime_Function, entry) as isize,
            )),
        );
        let centry = Builtins::InterpreterCEntry(return_count);
        CodeAssembler::CallBuiltin_9abd(
            this as *mut CodeAssembler,
            centry,
            TNode_Object::new_Context(context),
            (*args).reg_count(),
            (*args).base_reg_location(),
            function_entry,
        )
    }

    pub unsafe fn UpdateInterruptBudget(this: *mut Self, weight: TNode_Int32T) -> TNode_Int32T {
        let function = Self::LoadFunctionClosure(this);
        let feedback_cell = CodeStubAssembler::LoadObjectField_FeedbackCell(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSFunction(function),
            offset_of!(JSFunction, feedback_cell_) as i32,
        );
        let old_budget = CodeStubAssembler::LoadObjectField_Int32T(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_FeedbackCell(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget_) as i32,
        );
        // Update budget by |weight| and check if it reaches zero.
        let new_budget = CodeAssembler::Int32Sub(this as *mut CodeAssembler, old_budget, weight);
        // Update budget.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Int32T(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_FeedbackCell(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget_) as i32,
            new_budget,
        );
        new_budget
    }

    pub unsafe fn DecreaseInterruptBudget(
        this: *mut Self,
        weight: TNode_Int32T,
        stack_check_behavior: InterpreterAssembler_StackCheckBehavior,
    ) {
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"[ DecreaseInterruptBudget".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30601.p() }),
            ),
        );
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        let mut interrupt_check = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut interrupt_check,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _interrupt_check = rt::guard(&raw mut interrupt_check);
        // Make sure we include the current bytecode in the budget calculation.
        let weight_after_bytecode = CodeAssembler::Int32Add(
            this as *mut CodeAssembler,
            weight,
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, Self::CurrentBytecodeSize(this)),
        );
        let new_budget = Self::UpdateInterruptBudget(this, weight_after_bytecode);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThanOrEqual(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(new_budget),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            &raw mut done,
            &raw mut interrupt_check,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut interrupt_check);
        let function = Self::LoadFunctionClosure(this);
        CodeAssembler::CallRuntime_Object_TNode_JSFunction(
            this as *mut CodeAssembler,
            if stack_check_behavior as i32 == Self::kEnableStackCheck as i32 {
                Runtime::kBytecodeBudgetInterruptWithStackCheck_Ignition
            } else {
                Runtime::kBytecodeBudgetInterrupt_Ignition
            },
            TNode_Object::new_Context(Self::GetContext(this)),
            function,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"] DecreaseInterruptBudget".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9b48.p() }),
            ),
        );
    }

    pub unsafe fn Advance(this: *mut Self) -> TNode_IntPtrT { Self::Advance_i32(this, Self::CurrentBytecodeSize(this)) }

    pub unsafe fn Advance_i32(this: *mut Self, delta: i32) -> TNode_IntPtrT {
        Self::Advance_TNode_IntPtrT(this, CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, delta as isize))
    }

    pub unsafe fn Advance_TNode_IntPtrT(this: *mut Self, delta: TNode_IntPtrT) -> TNode_IntPtrT {
        let next_offset =
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), delta);
        TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut (*this).bytecode_offset_, next_offset);
        next_offset
    }

    pub unsafe fn JumpToOffset(this: *mut Self, new_bytecode_offset: TNode_IntPtrT) {
        TypedCodeAssemblerVariable_IntPtrT::op_assign(&raw mut (*this).bytecode_offset_, new_bytecode_offset);
        let target_bytecode = CodeAssembler::UncheckedCast_RawPtrT_WordT(
            this as *mut CodeAssembler,
            Self::LoadBytecode(this, new_bytecode_offset),
        );
        Self::DispatchToBytecode(this, TNode_WordT::new_RawPtrT(target_bytecode), new_bytecode_offset);
    }

    pub unsafe fn Jump(this: *mut Self, jump_offset: TNode_IntPtrT) {
        Self::JumpToOffset(
            this,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), jump_offset),
        );
    }

    pub unsafe fn JumpBackward(this: *mut Self, jump_offset: TNode_IntPtrT) {
        Self::DecreaseInterruptBudget(
            this,
            CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, jump_offset),
            Self::kEnableStackCheck,
        );
        Self::JumpToOffset(
            this,
            CodeAssembler::IntPtrSub_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), jump_offset),
        );
    }

    pub unsafe fn JumpConditional(this: *mut Self, condition: TNode_BoolT, jump_offset: TNode_IntPtrT) {
        let mut match_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut match_, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(&raw mut match_);
        let mut no_match = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut no_match, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_match = rt::guard(&raw mut no_match);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut match_,
            &raw mut no_match,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut match_);
        Self::Jump(this, jump_offset);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_match);
        Self::Dispatch(this);
    }

    pub unsafe fn JumpConditionalByImmediateOperand(this: *mut Self, condition: TNode_BoolT, operand_index: i32) {
        let mut match_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut match_, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(&raw mut match_);
        let mut no_match = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut no_match, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_match = rt::guard(&raw mut no_match);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut match_,
            &raw mut no_match,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut match_);
        let jump_offset = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode_WordT::new_UintPtrT(Self::BytecodeOperandUImmWord(this, operand_index)),
        );
        Self::Jump(this, jump_offset);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_match);
        Self::Dispatch(this);
    }

    pub unsafe fn JumpConditionalByConstantOperand(this: *mut Self, condition: TNode_BoolT, operand_index: i32) {
        let mut match_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut match_, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(&raw mut match_);
        let mut no_match = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut no_match, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_match = rt::guard(&raw mut no_match);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(condition),
            &raw mut match_,
            &raw mut no_match,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut match_);
        let jump_offset = Self::LoadAndUntagConstantPoolEntryAtOperandIndex(this, operand_index);
        Self::Jump(this, jump_offset);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_match);
        Self::Dispatch(this);
    }

    pub unsafe fn JumpIfTaggedEqual_TNode_IntPtrT(
        this: *mut Self,
        lhs: TNode_Object,
        rhs: TNode_Object,
        jump_offset: TNode_IntPtrT,
    ) {
        Self::JumpConditional(
            this,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05651.p() }),
            ),
            jump_offset,
        );
    }

    pub unsafe fn JumpIfTaggedEqual(this: *mut Self, lhs: TNode_Object, rhs: TNode_Object, operand_index: i32) {
        Self::JumpConditionalByImmediateOperand(
            this,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1f536.p() }),
            ),
            operand_index,
        );
    }

    pub unsafe fn JumpIfTaggedEqualConstant(this: *mut Self, lhs: TNode_Object, rhs: TNode_Object, operand_index: i32) {
        Self::JumpConditionalByConstantOperand(
            this,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01701.p() }),
            ),
            operand_index,
        );
    }

    pub unsafe fn JumpIfTaggedNotEqual_TNode_IntPtrT(
        this: *mut Self,
        lhs: TNode_Object,
        rhs: TNode_Object,
        jump_offset: TNode_IntPtrT,
    ) {
        Self::JumpConditional(
            this,
            CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_33108.p() }),
            ),
            jump_offset,
        );
    }

    pub unsafe fn JumpIfTaggedNotEqual(this: *mut Self, lhs: TNode_Object, rhs: TNode_Object, operand_index: i32) {
        Self::JumpConditionalByImmediateOperand(
            this,
            CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c22ca.p() }),
            ),
            operand_index,
        );
    }

    pub unsafe fn JumpIfTaggedNotEqualConstant(
        this: *mut Self,
        lhs: TNode_Object,
        rhs: TNode_Object,
        operand_index: i32,
    ) {
        Self::JumpConditionalByConstantOperand(
            this,
            CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(lhs),
                TNode_0ae0::new_Object(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe264.p() }),
            ),
            operand_index,
        );
    }

    pub unsafe fn LoadBytecode(this: *mut Self, bytecode_offset: TNode_IntPtrT) -> TNode_WordT {
        let bytecode = CodeAssembler::Load_Uint8T_TNode_WordT(
            this as *mut CodeAssembler,
            Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
            TNode_WordT::new_IntPtrT(bytecode_offset),
        );
        TNode_WordT::new_UintPtrT(CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Uint8T(bytecode),
        ))
    }

    pub unsafe fn LoadParameterCountWithoutReceiver(this: *mut Self) -> TNode_IntPtrT {
        let parameter_count = CodeStubAssembler::LoadBytecodeArrayParameterCountWithoutReceiver(
            this as *mut CodeStubAssembler,
            Self::BytecodeArrayTaggedPointer(this),
        );
        CodeAssembler::ChangeInt32ToIntPtr(this as *mut CodeAssembler, TNode_Word32T::new_Int32T(parameter_count))
    }

    pub unsafe fn StarDispatchLookahead(this: *mut Self, target_bytecode: TNode_WordT) {
        let mut do_inline_star = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut do_inline_star, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_inline_star = rt::guard(&raw mut do_inline_star);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(&raw mut done);
        // Check whether the following opcode is one of the short Star codes. All
        // opcodes higher than the short Star variants are invalid, and invalid
        // opcodes are never deliberately written, so we can use a one-sided check.
        // This is no less secure than the normal-length Star handler, which performs
        // no validation on its operand.
        let first_short_star_bytecode =
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, bytecode::kFirstShortStar as i32);
        let is_star = CodeAssembler::Uint32GreaterThanOrEqual(
            this as *mut CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::TruncateWordToInt32(
                this as *mut CodeStubAssembler,
                target_bytecode,
            )),
            TNode_Word32T::new_Int32T(first_short_star_bytecode),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(is_star),
            &raw mut do_inline_star,
            &raw mut done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut do_inline_star);
        Self::InlineShortStar(this, target_bytecode);
        // Rather than merging control flow to a single indirect jump, we can get
        // better branch prediction by duplicating it. This is because the
        // instruction following a merged X + StarN is a bad predictor of the
        // instruction following a non-merged X, and vice versa.
        Self::DispatchToBytecode(
            this,
            Self::LoadBytecode(this, Self::BytecodeOffset(this)),
            Self::BytecodeOffset(this),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn InlineShortStar(this: *mut Self, target_bytecode: TNode_WordT) {
        let previous_bytecode = (*this).bytecode_;
        let previous_acc_use = (*this).implicit_register_use_;
        // At this point we don't know statically what bytecode we're executing, but
        // kStar0 has the right attributes (namely, no operands) for any of the short
        // Star codes.
        (*this).bytecode_ = bytecode::kStar0;
        (*this).implicit_register_use_ = implicit_register_use::kNone;
        Self::StoreRegisterForShortStar(this, Self::GetAccumulator(this), target_bytecode);
        Self::Advance(this);
        (*this).bytecode_ = previous_bytecode;
        (*this).implicit_register_use_ = previous_acc_use;
    }

    pub unsafe fn Dispatch(this: *mut Self) {
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"========= Dispatch".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9cd19.p() }),
            ),
        );
        let target_offset = Self::Advance(this);
        let target_bytecode = Self::LoadBytecode(this, target_offset);
        Self::DispatchToBytecodeWithOptionalStarLookahead(this, target_bytecode);
    }

    pub unsafe fn DispatchToBytecodeWithOptionalStarLookahead(this: *mut Self, target_bytecode: TNode_WordT) {
        if Bytecodes::IsStarLookahead((*this).bytecode_, (*this).operand_scale_) {
            Self::StarDispatchLookahead(this, target_bytecode);
        }
        Self::DispatchToBytecode(this, target_bytecode, Self::BytecodeOffset(this));
    }

    pub unsafe fn DispatchToBytecode(
        this: *mut Self,
        target_bytecode: TNode_WordT,
        new_bytecode_offset: TNode_IntPtrT,
    ) {
        let target_code_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            Self::DispatchTablePointer(this).to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize(this as *mut CodeStubAssembler, target_bytecode),
        );
        Self::DispatchToBytecodeHandlerEntry(this, target_code_entry, new_bytecode_offset);
    }

    pub unsafe fn DispatchToBytecodeHandlerEntry(
        this: *mut Self,
        handler_entry: TNode_RawPtrT,
        bytecode_offset: TNode_IntPtrT,
    ) {
        CodeAssembler::TailCallBytecodeDispatch_TNode_Object_bab4(
            this as *mut CodeAssembler,
            &InterpreterDispatchDescriptor::new().base.base,
            handler_entry,
            Self::GetAccumulatorUnchecked(this),
            bytecode_offset,
            Self::BytecodeArrayTaggedPointer(this),
            Self::DispatchTablePointer(this),
        );
    }

    pub unsafe fn DispatchWide(this: *mut Self, operand_scale: OperandScale) {
        let next_bytecode_offset = Self::Advance_i32(this, 1);
        let next_bytecode = Self::LoadBytecode(this, next_bytecode_offset);
        let mut base_index = TNode_IntPtrT::new();
        match operand_scale {
            operand_scale::kDouble => {
                base_index = CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, (1i32 << kBitsPerByte) as isize);
            }
            operand_scale::kQuadruple => {
                base_index = CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, (2i32 << kBitsPerByte) as isize);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let target_index =
            CodeAssembler::IntPtrAdd(this as *mut CodeAssembler, TNode_WordT::new_IntPtrT(base_index), next_bytecode);
        let target_code_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            Self::DispatchTablePointer(this).to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize(this as *mut CodeStubAssembler, target_index),
        );
        Self::DispatchToBytecodeHandlerEntry(this, target_code_entry, next_bytecode_offset);
    }

    pub unsafe fn UpdateInterruptBudgetOnReturn(this: *mut Self) {
        let profiling_weight = CodeAssembler::Int32Sub(
            this as *mut CodeAssembler,
            CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, Self::BytecodeOffset(this)),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, Self::kFirstBytecodeOffset),
        );
        Self::DecreaseInterruptBudget(this, profiling_weight, Self::kDisableStackCheck);
    }

    pub unsafe fn LoadOsrState(this: *mut Self, feedback_vector: TNode_FeedbackVector) -> TNode_Int8T {
        // We're loading an 8-bit field, mask it.
        CodeAssembler::UncheckedCast_Int8T_Word32T(
            this as *mut CodeAssembler,
            CodeAssembler::Word32And(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int8T(CodeStubAssembler::LoadObjectField_Int8T(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_FeedbackVector(feedback_vector),
                    offset_of!(FeedbackVector, osr_state_) as i32,
                )),
                0xFF,
            ),
        )
    }

    pub unsafe fn Abort(this: *mut Self, abort_reason: AbortReason) {
        let abort_id = CodeAssembler::SmiConstant_AbortReason(this as *mut CodeAssembler, abort_reason);
        CodeAssembler::CallRuntime_Object_TNode_Smi(
            this as *mut CodeAssembler,
            Runtime::kAbort,
            TNode_Object::new_Context(Self::GetContext(this)),
            abort_id,
        );
    }

    pub unsafe fn AbortIfWordNotEqual(this: *mut Self, lhs: TNode_WordT, rhs: TNode_WordT, abort_reason: AbortReason) {
        let mut ok = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(&raw mut ok);
        let mut abort = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut abort, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _abort = rt::guard(&raw mut abort);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(this as *mut CodeAssembler, lhs, rhs)),
            &raw mut ok,
            &raw mut abort,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut abort);
        Self::Abort(this, abort_reason);
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut ok);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ok);
    }

    pub unsafe fn OnStackReplacement(
        this: *mut Self,
        context: TNode_Context,
        feedback_vector: TNode_FeedbackVector,
        relative_jump: TNode_IntPtrT,
        loop_depth: TNode_Int32T,
        feedback_slot: TNode_IntPtrT,
        osr_state: TNode_Int8T,
        params: InterpreterAssembler_OnStackReplacementParams,
    ) {
        let mut maybe_target_code = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor_TNode_Object(
            &raw mut maybe_target_code,
            TNode_Object::new_Smi(CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0)),
            this as *mut CodeAssembler,
        );
        let _maybe_target_code = rt::guard(&raw mut maybe_target_code);
        let mut baseline = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut baseline, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _baseline = rt::guard(&raw mut baseline);
        let mut maybe_osr_to_opt = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut maybe_osr_to_opt,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_osr_to_opt = rt::guard(&raw mut maybe_osr_to_opt);
        let mut osr_to_opt = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut osr_to_opt, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _osr_to_opt = rt::guard(&raw mut osr_to_opt);
        let mut osr_to_sparkplug = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut osr_to_sparkplug,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _osr_to_sparkplug = rt::guard(&raw mut osr_to_sparkplug);
        // Case 1).
        {
            let mut next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut next, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(&raw mut next);
            let maybe_cached_osr_code = CodeStubAssembler::LoadFeedbackVectorSlot_IntPtrT(
                this as *mut CodeStubAssembler,
                feedback_vector,
                feedback_slot,
                0,
            );
            CodeAssembler::GotoIf(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCleared(
                    this as *mut CodeStubAssembler,
                    maybe_cached_osr_code,
                )),
                &raw mut next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut maybe_target_code,
                TNode_Object::new_HeapObject(CodeStubAssembler::GetHeapObjectAssumeWeak(
                    this as *mut CodeStubAssembler,
                    maybe_cached_osr_code,
                )),
            );
            // Is it marked_for_deoptimization? If yes, clear the slot.
            let code_wrapper =
                CodeAssembler_CheckedNode_Object_1::to_TNode_CodeWrapper_CodeWrapper(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const maybe_target_code),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut maybe_target_code,
                TNode_Object::new_Code(CodeStubAssembler::LoadCodePointerFromObject(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_CodeWrapper(code_wrapper),
                    offset_of!(CodeWrapper, code_) as i32,
                )),
            );
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsMarkedForDeoptimization(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::TrustedCast_Code_Object(
                        this as *mut CodeAssembler,
                        TypedCodeAssemblerVariable_Object::value(&raw const maybe_target_code),
                        c"read access only".as_ptr(),
                        rt::EMPTY.as_ptr(),
                    ),
                )),
                &raw mut osr_to_opt,
                goto_hint::kNone,
            );
            CodeStubAssembler::StoreFeedbackVectorSlot(
                this as *mut CodeStubAssembler,
                feedback_vector,
                CodeAssembler::Unsigned(this as *mut CodeAssembler, TNode_WordT::new_IntPtrT(feedback_slot)),
                TNode_0ae0::new_ClearedWeakValue(CodeStubAssembler::ClearedValue(this as *mut CodeStubAssembler)),
                UNSAFE_SKIP_WRITE_BARRIER,
                0,
            );
            TypedCodeAssemblerVariable_Object::op_assign(
                &raw mut maybe_target_code,
                TNode_Object::new_Smi(CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0)),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut next);
        }
        // Case 2).
        let osr_urgency = CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            TNode_Int32T::new_Int8T(osr_state),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, BitField_u32_0_3_u8::kMask as i32),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Uint32LessThan(
                this as *mut CodeAssembler,
                TNode_Word32T::new_Int32T(loop_depth),
                TNode_Word32T::new_Int32T(osr_urgency),
            )),
            &raw mut maybe_osr_to_opt,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut baseline);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut maybe_osr_to_opt);
        let flags = CodeStubAssembler::LoadObjectField_Uint16T(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_FeedbackVector(feedback_vector),
            offset_of!(FeedbackVector, flags_) as i32,
        );
        let in_progress = TNode_Word32T::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            TNode_Int32T::new_Uint16T(flags),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, BitField_bool_1_1_u16::kMask as i32),
        ));
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal(this as *mut CodeAssembler, in_progress, 0)),
            &raw mut osr_to_opt,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut baseline);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut baseline);
        // Case 3).
        if params as i32 == Self::kBaselineCodeIsCached as i32 {
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut osr_to_sparkplug);
        } else {
            let sfi = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSFunction(Self::LoadFunctionClosure(this)),
                offset_of!(JSFunction, shared_function_info_) as i32,
            );
            CodeStubAssembler::GotoIfSharedFunctionInfoHasBaselineCode(
                this as *mut CodeStubAssembler,
                sfi,
                &raw mut osr_to_sparkplug,
            );
            Self::JumpBackward(this, relative_jump);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut osr_to_opt);
        let bytecode = Self::BytecodeArrayTaggedPointer(this);
        let length = CodeStubAssembler::LoadAndUntagBytecodeArrayLength(this as *mut CodeStubAssembler, bytecode);
        let weight = CodeAssembler::Uint32Mul(
            this as *mut CodeAssembler,
            length,
            CodeAssembler::Uint32Constant(this as *mut CodeAssembler, (*v8_flags.p()).osr_to_tierup.to_u32()),
        );
        Self::DecreaseInterruptBudget(
            this,
            CodeAssembler::Signed_TNode_Word32T(this as *mut CodeAssembler, TNode_Word32T::new_Uint32T(weight)),
            Self::kDisableStackCheck,
        );
        let expected_param_count = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadBytecodeArrayParameterCount(this as *mut CodeStubAssembler, bytecode),
        );
        CodeAssembler::CallBuiltin_Object_TNode_Object_TNode_Smi(
            this as *mut CodeAssembler,
            builtin::InterpreterOnStackReplacement,
            TNode_Object::new_Context(context),
            TypedCodeAssemblerVariable_Object::value(&raw const maybe_target_code),
            expected_param_count,
        );
        Self::UpdateInterruptBudget(
            this,
            CodeAssembler::Int32Mul(
                this as *mut CodeAssembler,
                CodeAssembler::Signed_TNode_Word32T(this as *mut CodeAssembler, TNode_Word32T::new_Uint32T(weight)),
                CodeAssembler::Int32Constant(this as *mut CodeAssembler, -1),
            ),
        );
        Self::JumpBackward(this, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut osr_to_sparkplug);
        // We already compiled the baseline code, so we don't need to handle failed
        // compilation as in the Ignition -> Turbofan case. Therefore we can just
        // tailcall to the OSR builtin.
        Self::SaveBytecodeOffset(this);
        CodeAssembler::TailCallBuiltin(
            this as *mut CodeAssembler,
            builtin::InterpreterOnStackReplacement_ToBaseline,
            TNode_Object::new_Context(context),
        );
    }

    pub unsafe fn TraceBytecode(this: *mut Self, function_id: Runtime_FunctionId) {
        CodeAssembler::CallRuntime_Object_d2e4(
            this as *mut CodeAssembler,
            function_id,
            TNode_Object::new_Context(Self::GetContext(this)),
            Self::BytecodeArrayTaggedPointer(this),
            CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, Self::BytecodeOffset(this)),
            Self::GetAccumulatorUnchecked(this),
        );
    }

    // static
    pub unsafe fn TargetSupportsUnalignedAccess() -> bool { true }

    pub unsafe fn AbortIfRegisterCountInvalid(
        this: *mut Self,
        parameters_and_registers: TNode_FixedArray,
        parameter_count: TNode_IntPtrT,
        register_count: TNode_UintPtrT,
    ) {
        let array_size = CodeStubAssembler::LoadFixedArrayBaseLength(
            this as *mut CodeStubAssembler,
            TNode_FixedArrayBase::new_FixedArray(parameters_and_registers),
        );
        let mut ok = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(&raw mut ok);
        let mut abort = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut abort, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _abort = rt::guard(&raw mut abort);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThanOrEqual(
                this as *mut CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    this as *mut CodeAssembler,
                    TNode_WordT::new_IntPtrT(parameter_count),
                    TNode_WordT::new_UintPtrT(register_count),
                ),
                TNode_WordT::new_IntPtrT(array_size),
            )),
            &raw mut ok,
            &raw mut abort,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut abort);
        Self::Abort(this, abort_reason::kInvalidParametersAndRegistersInGenerator);
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut ok);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ok);
    }

    pub unsafe fn ExportParametersAndRegisterFile(
        this: *mut Self,
        array: TNode_FixedArray,
        registers: *const InterpreterAssembler_RegListNodePair,
    ) -> TNode_FixedArray {
        // Store the formal parameters (without receiver) followed by the
        // registers into the generator's internal parameters_and_registers field.
        let parameter_count = Self::LoadParameterCountWithoutReceiver(this);
        let register_count = CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, (*registers).reg_count());
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfRegisterCountInvalid(this, array, parameter_count, register_count);
        }
        {
            let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, this as *mut CodeAssembler);
            let _var_index = rt::guard(&raw mut var_index);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            );
            // Iterate over parameters and write them into the array.
            let mut loop_ = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut loop_,
                this as *mut CodeAssembler,
                &raw mut var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(&raw mut loop_);
            let mut done_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done_loop = rt::guard(&raw mut done_loop);
            let reg_base = CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                Register::FromParameterIndex(0).ToOperand().wrapping_add(1) as isize,
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
            let index = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index);
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    this as *mut CodeAssembler,
                    TNode_WordT::new_IntPtrT(index),
                    TNode_WordT::new_IntPtrT(parameter_count),
                )),
                &raw mut done_loop,
                goto_hint::kNone,
            );
            let reg_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, reg_base, index);
            let value = Self::LoadRegister_TNode_IntPtrT(this, reg_index);
            CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
                this as *mut CodeStubAssembler,
                array,
                index,
                value,
                UPDATE_WRITE_BARRIER,
                0,
                check_bounds::kAlways,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_index,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    index,
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_loop);
        }
        {
            let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, this as *mut CodeAssembler);
            let _var_index_2 = rt::guard(&raw mut var_index);
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            );
            let mut loop_ = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut loop_,
                this as *mut CodeAssembler,
                &raw mut var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop_2 = rt::guard(&raw mut loop_);
            let mut done_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done_loop_2 = rt::guard(&raw mut done_loop);
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
            let index = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index);
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                    this as *mut CodeAssembler,
                    TNode_WordT::new_IntPtrT(index),
                    TNode_WordT::new_UintPtrT(register_count),
                )),
                &raw mut done_loop,
                goto_hint::kNone,
            );
            let reg_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                this as *mut CodeAssembler,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, Register::new(0).ToOperand() as isize),
                index,
            );
            let value = Self::LoadRegister_TNode_IntPtrT(this, reg_index);
            let array_index =
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, parameter_count, index);
            CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
                this as *mut CodeStubAssembler,
                array,
                array_index,
                value,
                UPDATE_WRITE_BARRIER,
                0,
                check_bounds::kAlways,
            );
            TypedCodeAssemblerVariable_IntPtrT::op_assign(
                &raw mut var_index,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    index,
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_loop);
        }
        array
    }

    pub unsafe fn ImportRegisterFile(
        this: *mut Self,
        array: TNode_FixedArray,
        registers: *const InterpreterAssembler_RegListNodePair,
    ) -> TNode_FixedArray {
        let parameter_count = Self::LoadParameterCountWithoutReceiver(this);
        let register_count = CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, (*registers).reg_count());
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfRegisterCountInvalid(this, array, parameter_count, register_count);
        }
        let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor_TNode_IntPtrT(
            &raw mut var_index,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            this as *mut CodeAssembler,
        );
        let _var_index = rt::guard(&raw mut var_index);
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            this as *mut CodeAssembler,
            &raw mut var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        let mut done_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done_loop = rt::guard(&raw mut done_loop);
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut loop_);
        let index = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index);
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                this as *mut CodeAssembler,
                TNode_WordT::new_IntPtrT(index),
                TNode_WordT::new_UintPtrT(register_count),
            )),
            &raw mut done_loop,
            goto_hint::kNone,
        );
        let array_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, parameter_count, index);
        let value = CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
            this as *mut CodeStubAssembler,
            array,
            array_index,
            0,
            check_bounds::kAlways,
        );
        let reg_index = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, Register::new(0).ToOperand() as isize),
            index,
        );
        Self::StoreRegister_TNode_IntPtrT(this, value, reg_index);
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            this as *mut CodeStubAssembler,
            array,
            array_index,
            TNode_Object::new_ReadOnly_StaleRegister(CodeStubAssembler::StaleRegisterConstant(
                this as *mut CodeStubAssembler,
            )),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
        TypedCodeAssemblerVariable_IntPtrT::op_assign(
            &raw mut var_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done_loop);
        array
    }

    pub unsafe fn CurrentBytecodeSize(this: *const Self) -> i32 {
        Bytecodes::Size((*this).bytecode_, (*this).operand_scale_)
    }

    pub unsafe fn ToNumberOrNumeric(this: *mut Self, mode: Object_Conversion) {
        let object = Self::GetAccumulator(this);
        let context = Self::GetContext(this);
        let mut var_type_feedback = rt::room!(TypedCodeAssemblerVariable_Smi);
        TypedCodeAssemblerVariable_Smi::ctor(&raw mut var_type_feedback, this as *mut CodeAssembler);
        let _var_type_feedback = rt::guard(&raw mut var_type_feedback);
        let mut var_result = rt::room!(TypedCodeAssemblerVariable_Numeric);
        TypedCodeAssemblerVariable_Numeric::ctor(&raw mut var_result, this as *mut CodeAssembler);
        let _var_result = rt::guard(&raw mut var_result);
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_objectissmi = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_objectissmi, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_objectissmi = rt::guard(&raw mut if_objectissmi);
        let mut if_objectisheapnumber = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_objectisheapnumber,
            this as *mut CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_objectisheapnumber = rt::guard(&raw mut if_objectisheapnumber);
        let mut if_objectisother = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(&raw mut if_objectisother, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_objectisother = rt::guard(&raw mut if_objectisother);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut if_objectissmi,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut if_objectisheapnumber,
            &raw mut if_objectisother,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_objectissmi);
        TypedCodeAssemblerVariable_Numeric::op_assign(
            &raw mut var_result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Numeric_Numeric(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                this as *mut CodeAssembler,
                BinaryOperationFeedback::kSignedSmall,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_objectisheapnumber);
        TypedCodeAssemblerVariable_Numeric::op_assign(
            &raw mut var_result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Numeric_Numeric(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                this as *mut CodeAssembler,
                BinaryOperationFeedback::kNumber,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_objectisother);
        let mut builtin: Builtin = builtin::NonNumberToNumber;
        if mode == object_conversion::kToNumeric {
            builtin = builtin::NonNumberToNumeric;
            // Special case for collecting BigInt feedback.
            let mut not_bigint = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(&raw mut not_bigint, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _not_bigint = rt::guard(&raw mut not_bigint);
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsBigInt(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                )),
                &raw mut not_bigint,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_Numeric::op_assign(
                &raw mut var_result,
                CodeAssembler_CheckedNode_Object_1::to_TNode_Numeric_Numeric(&mut CodeAssembler::Cast_Object(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable_Smi::op_assign(
                &raw mut var_type_feedback,
                CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                    this as *mut CodeAssembler,
                    BinaryOperationFeedback::kBigInt,
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_bigint);
        }
        // Convert {object} by calling out to the appropriate builtin.
        TypedCodeAssemblerVariable_Numeric::op_assign(
            &raw mut var_result,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Numeric_Numeric(&mut CodeAssembler::Cast_Object(
                this as *mut CodeAssembler,
                CodeAssembler::CallBuiltin_Object_TNode_Object(
                    this as *mut CodeAssembler,
                    builtin,
                    TNode_Object::new_Context(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable_Smi::op_assign(
            &raw mut var_type_feedback,
            CodeAssembler::compiler_SmiConstant_Type_Type_667_1740d(
                this as *mut CodeAssembler,
                BinaryOperationFeedback::kAny,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, &raw mut if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        // Record the type feedback collected for {object}.
        let slot_index = Self::BytecodeOperandFeedbackSlot(this, 0);
        let maybe_feedback_vector =
            TNode_HeapObject::new_Union_FeedbackVector_Undefined(Self::LoadFeedbackVector(this));
        CodeStubAssembler::MaybeUpdateFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable_Smi::value(&raw const var_type_feedback),
            maybe_feedback_vector,
            slot_index,
        );
        Self::SetAccumulator(
            this,
            TNode_Object::new_Numeric(TypedCodeAssemblerVariable_Numeric::value(&raw const var_result)),
        );
        Self::Dispatch(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler {
    pub base: CodeStubAssembler,
    pub bytecode_: Bytecode,
    pub operand_scale_: OperandScale,
    pub interpreted_frame_pointer_: TypedCodeAssemblerVariable_RawPtrT,
    pub bytecode_array_: TypedCodeAssemblerVariable_BytecodeArray,
    pub bytecode_offset_: TypedCodeAssemblerVariable_IntPtrT,
    pub dispatch_table_: TypedCodeAssemblerVariable_ExternalReference,
    pub accumulator_: TypedCodeAssemblerVariable_Object,
    pub implicit_register_use_: ImplicitRegisterUse,
    pub made_call_: bool,
    pub reloaded_frame_ptr_: bool,
    pub bytecode_array_valid_: bool,
}

// A RegListNodePair provides an abstraction over lists of registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler_RegListNodePair {
    pub base_reg_location_: TNode_IntPtrT,
    pub reg_count_: TNode_Word32T,
}

impl InterpreterAssembler_RegListNodePair {
    #[inline]
    pub unsafe fn new(base_reg_location: TNode_IntPtrT, reg_count: TNode_Word32T) -> Self {
        Self { base_reg_location_: base_reg_location, reg_count_: reg_count }
    }

    #[inline]
    pub unsafe fn reg_count(self) -> TNode_Word32T { self.reg_count_ }

    #[inline]
    pub unsafe fn base_reg_location(self) -> TNode_IntPtrT { self.base_reg_location_ }
}

impl InterpreterAssembler {
    #[inline]
    pub unsafe fn LoadFeedbackVectorOrUndefinedIfJitless(this: *mut Self) -> TNode_Union_FeedbackVector_Undefined {
        Self::LoadFeedbackVector(this)
    }
}

// Decrements the bytecode array's interrupt budget by a 32-bit unsigned
// |weight| and calls Runtime::kInterrupt if counter reaches zero.
pub type InterpreterAssembler_StackCheckBehavior = u32;
impl InterpreterAssembler {
    pub const kEnableStackCheck: InterpreterAssembler_StackCheckBehavior = 0;
    pub const kDisableStackCheck: InterpreterAssembler_StackCheckBehavior = 1;
}

// Attempts to OSR.
pub type InterpreterAssembler_OnStackReplacementParams = u32;
impl InterpreterAssembler {
    pub const kBaselineCodeIsCached: InterpreterAssembler_OnStackReplacementParams = 0;
    pub const kDefault: InterpreterAssembler_OnStackReplacementParams = 1;

    // The BytecodeOffset() is the offset from the ByteCodeArray pointer; to
    // translate into runtime `BytecodeOffset` (defined in utils.h as the offset
    // from the start of the bytecode section), this constant has to be applied.
    pub const kFirstBytecodeOffset: i32 = BytecodeArray::kHeaderSize - kHeapObjectTag;

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> Bytecode { (*this).bytecode_ }

    #[inline]
    pub unsafe fn operand_scale(this: *const Self) -> OperandScale { (*this).operand_scale_ }
}
