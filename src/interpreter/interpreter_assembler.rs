// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-assembler.cc, src/interpreter/interpreter-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{SmiValuesAre32Bits, kHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_d0930};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_TNode_Object_TNode_Object};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_1_1_u16, BitField_u32_0_3_u8};
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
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
    PhiMachineRepresentationOf_AllocationSite, PhiMachineRepresentationOf_BytecodeArray,
    PhiMachineRepresentationOf_Context, PhiMachineRepresentationOf_ExternalReference,
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_Numeric,
    PhiMachineRepresentationOf_Smi, internal_value_7e54b,
};
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::InterpreterDispatchDescriptor;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Int16T, Int32T, Int8T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_Object,
    PhiMachineRepresentationOf_RawPtrT, RawPtrT, TNode, TNode_Union_FeedbackVector_Undefined, Uint16T, Uint32T, Uint8T,
    UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    BinaryOperationFeedback, ConvertReceiverMode, branch_hint, convert_receiver_mode, goto_hint,
    interpreter_push_args_mode, kBitsPerByte, kJSArgcReceiverSlots, kSystemPointerSize,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable, check_bounds,
};
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandScale, OperandSize, implicit_register_use, op_or, operand_scale, operand_size,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackVector, update_feedback_mode};
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::StaleRegister;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{
    Object, Object_Conversion, SKIP_WRITE_BARRIER, UNSAFE_SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, object_conversion,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ClearedWeakValue, ReadOnly};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    HeapObjectReference, JSAny, MaybeObject, Numeric, Union_Smi_Object_aab6, internal_Union_e13b5,
};
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use rt::offset_of;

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
        TypedCodeAssemblerVariable::<RawPtrT>::ctor::<{ PhiMachineRepresentationOf_RawPtrT }>(
            &raw mut (*this).interpreted_frame_pointer_,
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::<BytecodeArray>::ctor_T::<{ PhiMachineRepresentationOf_BytecodeArray }>(
            &raw mut (*this).bytecode_array_,
            CodeAssembler::Parameter_BytecodeArray(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kBytecodeArray,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_58bb3.p() }),
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            &raw mut (*this).bytecode_offset_,
            CodeAssembler::UncheckedParameter::<IntPtrT>(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kBytecodeOffset,
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::<ExternalReference>::ctor_T::<{ PhiMachineRepresentationOf_ExternalReference }>(
            &raw mut (*this).dispatch_table_,
            CodeAssembler::UncheckedParameter::<ExternalReference>(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptor::kDispatchTable,
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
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
            rt::temp!(t_1, __Cr_function_fn_d0930);
            rt::temp!(t_2, __Cr_function_fn_d0930);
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
        // If the following check fails the handler does not use the
        // accumulator in the way described in the bytecode definitions in
        // bytecodes.h.
        CodeAssembler::UnregisterCallGenerationCallbacks(this as *mut CodeAssembler);
        TypedCodeAssemblerVariable::<Object>::dtor(&raw mut (*this).accumulator_);
        TypedCodeAssemblerVariable::<ExternalReference>::dtor(&raw mut (*this).dispatch_table_);
        TypedCodeAssemblerVariable::<IntPtrT>::dtor(&raw mut (*this).bytecode_offset_);
        TypedCodeAssemblerVariable::<BytecodeArray>::dtor(&raw mut (*this).bytecode_array_);
        TypedCodeAssemblerVariable::<RawPtrT>::dtor(&raw mut (*this).interpreted_frame_pointer_);
        CodeStubAssembler::dtor(this as *mut CodeStubAssembler);
    }

    /// Returns the frame pointer for the interpreted frame of the function being
    /// interpreted.
    pub unsafe fn GetInterpretedFramePointer(this: *mut Self) -> TNode<RawPtrT> {
        if !CodeAssemblerVariable::IsBound(&raw const (*this).interpreted_frame_pointer_.base) {
            TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
                &raw mut (*this).interpreted_frame_pointer_,
                CodeAssembler::LoadParentFramePointer(this as *mut CodeAssembler),
            );
        } else if Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_)
            && (*this).made_call_
            && !(*this).reloaded_frame_ptr_
        {
            TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
                &raw mut (*this).interpreted_frame_pointer_,
                CodeAssembler::LoadParentFramePointer(this as *mut CodeAssembler),
            );
            (*this).reloaded_frame_ptr_ = true;
        }
        TypedCodeAssemblerVariable::<RawPtrT>::value(&raw const (*this).interpreted_frame_pointer_)
    }

    /// Returns the offset from the BytecodeArrayPointer of the current bytecode.
    pub unsafe fn BytecodeOffset(this: *mut Self) -> TNode<IntPtrT> {
        if Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_)
            && (*this).made_call_
            && TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).bytecode_offset_).to_Node_ptr()
                == CodeAssembler::UncheckedParameter::<IntPtrT>(
                    this as *mut CodeAssembler,
                    InterpreterDispatchDescriptor::kBytecodeOffset,
                )
                .to_Node_ptr()
        {
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                &raw mut (*this).bytecode_offset_,
                Self::ReloadBytecodeOffset(this),
            );
        }
        TypedCodeAssemblerVariable::<IntPtrT>::value(&raw const (*this).bytecode_offset_)
    }

    /// Reload the bytecode offset from the interpreter frame.
    pub unsafe fn ReloadBytecodeOffset(this: *mut Self) -> TNode<IntPtrT> {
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

    /// Save the bytecode offset to the interpreter frame.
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
        let store_offset = Register::bytecode_offset().ToOperand().wrapping_mul(kSystemPointerSize);
        let base = Self::GetInterpretedFramePointer(this);
        if SmiValuesAre32Bits() {
            let mut zero_offset = store_offset.wrapping_add(4);
            let mut payload_offset = store_offset;
            __Cr_swap_T_T_41_4e003::<i32>(&raw mut zero_offset, &raw mut payload_offset);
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
                TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    bytecode_offset,
                )),
            );
        }
    }

    /// Returns a pointer to the current function's BytecodeArray object.
    pub unsafe fn BytecodeArrayTaggedPointer(this: *mut Self) -> TNode<BytecodeArray> {
        // Force a re-load of the bytecode array after every call in case the debugger
        // has been activated.
        if !(*this).bytecode_array_valid_ {
            TypedCodeAssemblerVariable::<BytecodeArray>::op_assign(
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
        TypedCodeAssemblerVariable::<BytecodeArray>::value(&raw const (*this).bytecode_array_)
    }

    /// Update feedback value embedded in BytecodeArray.
    pub unsafe fn UpdateEmbeddedFeedback_BinaryOperationFeedback(
        this: *mut Self,
        feedback: TNode<Smi>,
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
        feedback: TNode<Smi>,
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

    /// Returns a pointer to first entry in the interpreter dispatch table.
    pub unsafe fn DispatchTablePointer(this: *mut Self) -> TNode<ExternalReference> {
        if Bytecodes::MakesCallAlongCriticalPath((*this).bytecode_)
            && (*this).made_call_
            && TypedCodeAssemblerVariable::<ExternalReference>::value(&raw const (*this).dispatch_table_).to_Node_ptr()
                == CodeAssembler::UncheckedParameter::<ExternalReference>(
                    this as *mut CodeAssembler,
                    InterpreterDispatchDescriptor::kDispatchTable,
                )
                .to_Node_ptr()
        {
            TypedCodeAssemblerVariable::<ExternalReference>::op_assign(
                &raw mut (*this).dispatch_table_,
                CodeAssembler::ExternalConstant(
                    this as *mut CodeAssembler,
                    ExternalReference::interpreter_dispatch_table_address(CodeAssembler::isolate(
                        this as *const CodeAssembler,
                    )),
                ),
            );
        }
        TypedCodeAssemblerVariable::<ExternalReference>::value(&raw const (*this).dispatch_table_)
    }

    /// Returns the accumulator value without checking whether bytecode
    /// uses it. This is intended to be used only in dispatch and in
    /// tracing as these need to bypass accumulator use validity checks.
    pub unsafe fn GetAccumulatorUnchecked(this: *mut Self) -> TNode<Object> {
        TypedCodeAssemblerVariable::<Object>::value(&raw const (*this).accumulator_)
    }

    /// Accumulator.
    pub unsafe fn GetAccumulator(this: *mut Self) -> TNode<Object> {
        (*this).implicit_register_use_ = op_or((*this).implicit_register_use_, implicit_register_use::kReadAccumulator);
        Self::GetAccumulatorUnchecked(this)
    }

    pub unsafe fn SetAccumulator(this: *mut Self, value: TNode<Object>) {
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
        TypedCodeAssemblerVariable::<Object>::op_assign(&raw mut (*this).accumulator_, value);
    }

    pub unsafe fn ClobberAccumulator(this: *mut Self, clobber_value: TNode<Object>) {
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kClobberAccumulator);
        TypedCodeAssemblerVariable::<Object>::op_assign(&raw mut (*this).accumulator_, clobber_value);
    }

    /// Context.
    pub unsafe fn GetContext(this: *mut Self) -> TNode<Context> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            Self::LoadRegister(this, Register::current_context()),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn SetContext(this: *mut Self, value: TNode<Context>) {
        Self::StoreRegister(this, TNode::<Object>::new_T::<Context>(value), Register::current_context());
    }

    /// Context at |depth| in the context chain starting at |context|.
    pub unsafe fn GetContextAtDepth(this: *mut Self, context: TNode<Context>, depth: TNode<Uint32T>) -> TNode<Context> {
        rt::local!(cur_context, TypedCodeAssemblerVariable<Context>);
        TypedCodeAssemblerVariable::<Context>::ctor_T::<{ PhiMachineRepresentationOf_Context }>(
            cur_context,
            context,
            this as *mut CodeAssembler,
        );
        let _cur_context = rt::guard(cur_context);
        rt::local!(cur_depth, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            cur_depth,
            depth,
            this as *mut CodeAssembler,
        );
        let _cur_depth = rt::guard(cur_depth);
        rt::local!(context_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(context_found, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _context_found = rt::guard(context_found);
        rt::local!(context_search, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            context_search,
            this as *mut CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[cur_depth as *mut CodeAssemblerVariable, cur_context as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _context_search = rt::guard(context_search);
        // Fast path if the depth is 0.
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(depth),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            context_found,
            context_search,
            branch_hint::kNone,
        );
        // Loop until the depth is 0.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, context_search);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            cur_depth,
            CodeAssembler::Unsigned_TNode_Word32T(
                this as *mut CodeAssembler,
                CodeAssembler::Int32Sub_TNode_Word32T(
                    this as *mut CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(cur_depth)),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 1)),
                ),
            ),
        );
        TypedCodeAssemblerVariable::<Context>::op_assign(
            cur_context,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TypedCodeAssemblerVariable::<Context>::value(cur_context),
                    Context::PREVIOUS_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(cur_depth)),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            context_found,
            context_search,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, context_found);
        TypedCodeAssemblerVariable::<Context>::value(cur_context)
    }

    pub unsafe fn RegisterLocation_TNode_IntPtrT(this: *mut Self, reg_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::Signed(
            this as *mut CodeAssembler,
            CodeAssembler::IntPtrAdd(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<RawPtrT>(Self::GetInterpretedFramePointer(this)),
                TNode::<WordT>::new_T::<IntPtrT>(Self::RegisterFrameOffset(this, reg_index)),
            ),
        )
    }

    /// Operations on registers.
    pub unsafe fn RegisterLocation(this: *mut Self, reg: Register) -> TNode<IntPtrT> {
        Self::RegisterLocation_TNode_IntPtrT(
            this,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, reg.ToOperand() as isize),
        )
    }

    /// Returns the offset of register |index| relative to RegisterFilePointer().
    pub unsafe fn RegisterFrameOffset(this: *mut Self, index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeStubAssembler::TimesSystemPointerSize_TNode_IntPtrT(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn LoadRegister_TNode_IntPtrT(this: *mut Self, reg_index: TNode<IntPtrT>) -> TNode<Object> {
        CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this).to_Node_ptr(),
            Self::RegisterFrameOffset(this, reg_index),
        )
    }

    /// Loads from and stores to the interpreter register file.
    pub unsafe fn LoadRegister(this: *mut Self, reg: Register) -> TNode<Object> {
        CodeAssembler::LoadFullTagged_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this).to_Node_ptr(),
            CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                reg.ToOperand().wrapping_mul(kSystemPointerSize) as isize,
            ),
        )
    }

    pub unsafe fn LoadAndUntagRegister(this: *mut Self, reg: Register) -> TNode<IntPtrT> {
        let base = Self::GetInterpretedFramePointer(this);
        let mut index = reg.ToOperand().wrapping_mul(kSystemPointerSize);
        if SmiValuesAre32Bits() {
            index = index.wrapping_add(4);
            CodeAssembler::ChangeInt32ToIntPtr(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Load_Int32T_TNode_WordT(
                    this as *mut CodeAssembler,
                    base.to_Node_ptr(),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        this as *mut CodeAssembler,
                        index as isize,
                    )),
                )),
            )
        } else {
            CodeStubAssembler::SmiToIntPtr(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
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

    pub unsafe fn LoadRegisterAtOperandIndex(this: *mut Self, operand_index: i32) -> TNode<Object> {
        Self::LoadRegister_TNode_IntPtrT(this, Self::BytecodeOperandReg(this, operand_index))
    }

    pub unsafe fn LoadRegisterPairAtOperandIndex(
        this: *mut Self,
        operand_index: i32,
    ) -> pair_TNode_Object_TNode_Object {
        let first_reg_index = Self::BytecodeOperandReg(this, operand_index);
        let second_reg_index = Self::NextRegister(this, first_reg_index);
        __Cr_make_pair_T_T_525_9be21::<TNode<Object>, TNode<Object>>(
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
        InterpreterAssembler_RegListNodePair::new(base_reg, TNode::<Word32T>::new_T::<Uint32T>(reg_count))
    }

    pub unsafe fn LoadRegisterFromRegisterList(
        this: *mut Self,
        reg_list: *const InterpreterAssembler_RegListNodePair,
        index: i32,
    ) -> TNode<Object> {
        let location = Self::RegisterLocationInRegisterList(this, reg_list, index);
        CodeAssembler::LoadFullTagged(this as *mut CodeAssembler, location.to_Node_ptr())
    }

    pub unsafe fn StoreRegisterFromRegisterList(
        this: *mut Self,
        value: TNode<Object>,
        reg_list: *const InterpreterAssembler_RegListNodePair,
        index: TNode<IntPtrT>,
    ) {
        let location = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                this as *mut CodeAssembler,
                (*reg_list).base_reg_location(),
                Self::RegisterFrameOffset(this, index),
            )),
        );
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this as *mut CodeAssembler,
            CodeAssembler::ReinterpretCast::<RawPtrT>(this as *mut CodeAssembler, location.to_Node_ptr()),
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            value,
        );
    }

    pub unsafe fn RegisterLocationInRegisterList(
        this: *mut Self,
        reg_list: *const InterpreterAssembler_RegListNodePair,
        index: i32,
    ) -> TNode<IntPtrT> {
        let offset =
            Self::RegisterFrameOffset(this, CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, index as isize));
        // Register indexes are negative, so subtract index from base location to get
        // location.
        CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrSub_TNode_IntPtrT(
                this as *mut CodeAssembler,
                (*reg_list).base_reg_location(),
                offset,
            )),
        )
    }

    pub unsafe fn StoreRegister(this: *mut Self, value: TNode<Object>, reg: Register) {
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

    pub unsafe fn StoreRegister_TNode_IntPtrT(this: *mut Self, value: TNode<Object>, reg_index: TNode<IntPtrT>) {
        CodeAssembler::StoreFullTaggedNoWriteBarrier_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::GetInterpretedFramePointer(this),
            Self::RegisterFrameOffset(this, reg_index),
            value,
        );
    }

    pub unsafe fn StoreRegisterForShortStar(this: *mut Self, value: TNode<Object>, opcode: TNode<WordT>) {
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

    pub unsafe fn StoreRegisterAtOperandIndex(this: *mut Self, value: TNode<Object>, operand_index: i32) {
        Self::StoreRegister_TNode_IntPtrT(this, value, Self::BytecodeOperandReg(this, operand_index));
    }

    pub unsafe fn StoreRegisterPairAtOperandIndex(
        this: *mut Self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        operand_index: i32,
    ) {
        let first_reg_index = Self::BytecodeOperandReg(this, operand_index);
        Self::StoreRegister_TNode_IntPtrT(this, value1, first_reg_index);
        let second_reg_index = Self::NextRegister(this, first_reg_index);
        Self::StoreRegister_TNode_IntPtrT(this, value2, second_reg_index);
    }

    pub unsafe fn StoreRegisterTripleAtOperandIndex(
        this: *mut Self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        value3: TNode<Object>,
        operand_index: i32,
    ) {
        let first_reg_index = Self::BytecodeOperandReg(this, operand_index);
        Self::StoreRegister_TNode_IntPtrT(this, value1, first_reg_index);
        let second_reg_index = Self::NextRegister(this, first_reg_index);
        Self::StoreRegister_TNode_IntPtrT(this, value2, second_reg_index);
        let third_reg_index = Self::NextRegister(this, second_reg_index);
        Self::StoreRegister_TNode_IntPtrT(this, value3, third_reg_index);
    }

    pub unsafe fn NextRegister(this: *mut Self, reg_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // Register indexes are negative, so the next index is minus one.
        CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                reg_index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, -1),
            )),
        )
    }

    /// Returns the offset of an operand relative to the current bytecode offset.
    pub unsafe fn OperandOffset(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrConstant(
            this as *mut CodeAssembler,
            Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this)) as isize,
        )
    }

    /// Returns zero- or sign-extended to word32 value of the operand.
    pub unsafe fn BytecodeOperandUnsignedByte(this: *mut Self, operand_index: i32) -> TNode<Uint8T> {
        let operand_offset = Self::OperandOffset(this, operand_index);
        CodeAssembler::Load_Uint8T_TNode_WordT(
            this as *mut CodeAssembler,
            Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                Self::BytecodeOffset(this),
                operand_offset,
            )),
        )
    }

    pub unsafe fn BytecodeOperandSignedByte(this: *mut Self, operand_index: i32) -> TNode<Int8T> {
        let operand_offset = Self::OperandOffset(this, operand_index);
        CodeAssembler::Load_Int8T(
            this as *mut CodeAssembler,
            Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                Self::BytecodeOffset(this),
                operand_offset,
            )),
        )
    }

    /// Returns a value built from an sequence of bytes in the bytecode
    /// array starting at |relative_offset| from the current bytecode.
    /// The |result_type| determines the size and signedness.  of the
    /// value read. This method should only be used on architectures that
    /// do not support unaligned memory accesses.
    pub unsafe fn BytecodeOperandReadUnaligned(
        this: *mut Self,
        relative_offset: i32,
        result_type: MachineType,
    ) -> TNode<Word32T> {
        let mut count: i32 = match result_type.representation() {
            machine_representation::kWord16 => 2,
            machine_representation::kWord32 => 4,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let msb_type: MachineType = if result_type.IsSigned() { MachineType::Int8() } else { MachineType::Uint8() };
        let kStep: i32 = -1;
        let msb_offset = count.wrapping_sub(1);
        // Read the most signicant bytecode into bytes[0] and then in order
        // down to least significant in bytes[count - 1].
        let mut bytes =
            rt::room!([TNode<Word32T>; InterpreterAssembler_BytecodeOperandReadUnaligned_kMaxCount as usize]);
        rt::construct_array(&raw mut bytes as *mut TNode<Word32T>, rt::len(&raw const bytes), |e_1| {
            *e_1 = TNode::<Word32T>::new()
        });
        for i in 0..count {
            let machine_type: MachineType = if i == 0 { msb_type } else { MachineType::Uint8() };
            let offset = CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                relative_offset.wrapping_add(msb_offset).wrapping_add(i.wrapping_mul(kStep)) as isize,
            );
            let array_offset =
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), offset);
            *(&raw mut bytes as *mut TNode<Word32T>).offset(i as isize) =
                CodeAssembler::UncheckedCast_Node_ptr::<Word32T>(
                    this as *mut CodeAssembler,
                    CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                        this as *mut CodeAssembler,
                        machine_type,
                        Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                        array_offset.to_Node_ptr(),
                    ),
                );
        }
        // Pack LSB to MSB.
        count = count.wrapping_sub(1);
        let mut result = *(&raw mut bytes as *mut TNode<Word32T>).offset(count as isize);
        let mut i: i32 = 1;
        while {
            count = count.wrapping_sub(1);
            count
        } >= 0
        {
            let shift = CodeAssembler::Int32Constant(this as *mut CodeAssembler, i.wrapping_mul(kBitsPerByte));
            let value = CodeAssembler::Word32Shl_TNode_Word32T(
                this as *mut CodeAssembler,
                *(&raw mut bytes as *mut TNode<Word32T>).offset(count as isize),
                TNode::<Word32T>::new_T::<Int32T>(shift),
            );
            result = CodeAssembler::Word32Or_TNode_Word32T(this as *mut CodeAssembler, value, result);
            i = i.wrapping_add(1);
        }
        result
    }
}

pub const InterpreterAssembler_BytecodeOperandReadUnaligned_kMaxCount: i32 = 4;

impl InterpreterAssembler {
    pub unsafe fn BytecodeOperandUnsignedShort(this: *mut Self, operand_index: i32) -> TNode<Uint16T> {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Uint16T_TNode_WordT(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast::<Word32T, Uint16T>(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Uint16()),
            )
        }
    }

    pub unsafe fn BytecodeOperandSignedShort(this: *mut Self, operand_index: i32) -> TNode<Int16T> {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Int16T(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast::<Word32T, Int16T>(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Int16()),
            )
        }
    }

    pub unsafe fn BytecodeOperandUnsignedQuad(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Uint32T_TNode_WordT(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast::<Word32T, Uint32T>(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Uint32()),
            )
        }
    }

    pub unsafe fn BytecodeOperandSignedQuad(this: *mut Self, operand_index: i32) -> TNode<Int32T> {
        let operand_offset = Bytecodes::GetOperandOffset((*this).bytecode_, operand_index, Self::operand_scale(this));
        if Self::TargetSupportsUnalignedAccess() {
            CodeAssembler::Load_Int32T_TNode_WordT(
                this as *mut CodeAssembler,
                Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    Self::BytecodeOffset(this),
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::UncheckedCast::<Word32T, Int32T>(
                this as *mut CodeAssembler,
                Self::BytecodeOperandReadUnaligned(this, operand_offset, MachineType::Int32()),
            )
        }
    }

    /// Returns zero- or sign-extended to word32 value of the operand of
    /// given size.
    pub unsafe fn BytecodeSignedOperand(
        this: *mut Self,
        operand_index: i32,
        operand_size: OperandSize,
    ) -> TNode<Int32T> {
        match operand_size {
            operand_size::kByte => {
                return TNode::<Int32T>::new_T::<Int8T>(Self::BytecodeOperandSignedByte(this, operand_index));
            }
            operand_size::kShort => {
                return TNode::<Int32T>::new_T::<Int16T>(Self::BytecodeOperandSignedShort(this, operand_index));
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
    ) -> TNode<Uint32T> {
        match operand_size {
            operand_size::kByte => {
                return TNode::<Uint32T>::new_T::<Uint8T>(Self::BytecodeOperandUnsignedByte(this, operand_index));
            }
            operand_size::kShort => {
                return TNode::<Uint32T>::new_T::<Uint16T>(Self::BytecodeOperandUnsignedShort(this, operand_index));
            }
            operand_size::kQuad => return Self::BytecodeOperandUnsignedQuad(this, operand_index),
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns the 32-bit unsigned count immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandCount(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned flag for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn BytecodeOperandFlag8(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned 2-byte flag for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandFlag16(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn BytecodeOperandUImm(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the word-size unsigned immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandUImmWord(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(Self::BytecodeOperandUImm(this, operand_index)),
        )
    }

    /// Returns the unsigned smi immediate for bytecode operand |operand_index| in
    /// the current bytecode.
    pub unsafe fn BytecodeOperandUImmSmi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::SmiFromUint32(this as *mut CodeStubAssembler, Self::BytecodeOperandUImm(this, operand_index))
    }

    /// Returns the 32-bit signed immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn BytecodeOperandImm(this: *mut Self, operand_index: i32) -> TNode<Int32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeSignedOperand(this, operand_index, operand_size)
    }

    /// Returns the word-size signed immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn BytecodeOperandImmIntPtr(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::BytecodeOperandImm(this, operand_index)),
        )
    }

    /// Returns the smi immediate for bytecode operand |operand_index| in the
    /// current bytecode.
    pub unsafe fn BytecodeOperandImmSmi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, Self::BytecodeOperandImm(this, operand_index))
    }

    /// Returns the word zero-extended index immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandConstantPoolIndex(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandFeedbackSlot(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandContextSlot(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn BytecodeOperandCoverageSlot(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    /// Returns the smi index immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn BytecodeOperandConstantPoolIndexSmi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandConstantPoolIndex(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandFeedbackSlotSmi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandFeedbackSlot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandContextSlotSmi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandContextSlot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn BytecodeOperandCoverageSlotSmi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::Signed(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandCoverageSlot(this, operand_index)),
            ),
        )
    }

    /// Returns the TaggedIndex immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn BytecodeOperandConstantPoolIndexTaggedIndex(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode<TaggedIndex> {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandConstantPoolIndex(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandFeedbackSlotTaggedIndex(this: *mut Self, operand_index: i32) -> TNode<TaggedIndex> {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandFeedbackSlot(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandContextSlotTaggedIndex(this: *mut Self, operand_index: i32) -> TNode<TaggedIndex> {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandContextSlot(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn BytecodeOperandCoverageSlotTaggedIndex(this: *mut Self, operand_index: i32) -> TNode<TaggedIndex> {
        let index = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandCoverageSlot(this, operand_index)),
        );
        CodeStubAssembler::IntPtrToTaggedIndex(this as *mut CodeStubAssembler, index)
    }

    /// Returns the 32-bit unsigned abort reason immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandAbortReason(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned 2-byte embedded feedback for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandEmbeddedFeedback(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the word-size sign-extended register index for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandReg(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::BytecodeSignedOperand(this, operand_index, operand_size)),
        )
    }

    /// Returns the 32-bit unsigned runtime id immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandRuntimeId(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the word zero-extended native context index immediate for bytecode
    /// operand |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandNativeContextIndex(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(Self::BytecodeUnsignedOperand(this, operand_index, operand_size)),
        )
    }

    /// Returns the 32-bit unsigned intrinsic id immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn BytecodeOperandIntrinsicId(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        let operand_size = Bytecodes::GetOperandSize((*this).bytecode_, operand_index, Self::operand_scale(this));
        Self::BytecodeUnsignedOperand(this, operand_index, operand_size)
    }

    /// Returns the word-size signed bytecode offset of the operand at
    /// |operand_index|.
    pub unsafe fn BytecodeOperandOffset(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            this as *mut CodeAssembler,
            Self::BytecodeOffset(this),
            Self::OperandOffset(this, operand_index),
        )
    }

    /// Load constant at |index| in the constant pool.
    pub unsafe fn LoadConstantPoolEntry(this: *mut Self, index: TNode<WordT>) -> TNode<Object> {
        let constant_pool = CodeStubAssembler::LoadProtectedPointerField_TrustedFixedArray(
            this as *mut CodeStubAssembler,
            TNode::<TrustedObject>::new_T::<BytecodeArray>(Self::BytecodeArrayTaggedPointer(this)),
            offset_of!(BytecodeArray, constant_pool_) as i32,
        );
        <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_Object(&mut CodeAssembler::Cast_T::<MaybeObject>(
            this as *mut CodeAssembler,
            CodeStubAssembler::internal_LoadArrayElement_T_i32_T_i32_3096_a0579::<TrustedFixedArray, IntPtrT>(
                this as *mut CodeStubAssembler,
                constant_pool,
                TrustedFixedArray::OffsetOfDataStart_TrustedFixedArray(),
                CodeAssembler::UncheckedCast::<WordT, IntPtrT>(this as *mut CodeAssembler, index),
                0,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Load and untag constant at |index| in the constant pool.
    pub unsafe fn LoadAndUntagConstantPoolEntry(this: *mut Self, index: TNode<WordT>) -> TNode<IntPtrT> {
        CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                Self::LoadConstantPoolEntry(this, index),
                rt::EMPTY.as_ptr(),
            )),
        )
    }

    /// Load constant at the index specified in operand |operand_index| from the
    /// constant pool.
    pub unsafe fn LoadConstantPoolEntryAtOperandIndex(this: *mut Self, operand_index: i32) -> TNode<Object> {
        let index = Self::BytecodeOperandConstantPoolIndex(this, operand_index);
        Self::LoadConstantPoolEntry(this, TNode::<WordT>::new_T::<UintPtrT>(index))
    }

    /// Load and untag constant at the index specified in operand |operand_index|
    /// from the constant pool.
    pub unsafe fn LoadAndUntagConstantPoolEntryAtOperandIndex(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeStubAssembler::SmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                Self::LoadConstantPoolEntryAtOperandIndex(this, operand_index),
                rt::EMPTY.as_ptr(),
            )),
        )
    }

    pub unsafe fn LoadFunctionClosure(this: *mut Self) -> TNode<JSFunction> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
            this as *mut CodeAssembler,
            Self::LoadRegister(this, Register::function_closure()),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Load the FeedbackVector for the current function. The returned node could
    /// be undefined.
    pub unsafe fn LoadFeedbackVector(this: *mut Self) -> TNode_Union_FeedbackVector_Undefined {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Union_FeedbackVector_Undefined(
            &mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                Self::LoadRegister(this, Register::feedback_vector()),
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    /// Saves and restores interpreter bytecode offset to the interpreter stack
    /// frame when performing a call.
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

    /// Call JSFunction or Callable |function| with |args| arguments, possibly
    /// including the receiver depending on |receiver_mode|. After the call returns
    /// directly dispatches to the next bytecode.
    pub unsafe fn CallJSAndDispatch(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        args: *const InterpreterAssembler_RegListNodePair,
        receiver_mode: ConvertReceiverMode,
    ) {
        let mut args_count = (*args).reg_count();
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // Add receiver. It is not included in args as it is implicit.
            args_count = CodeAssembler::Int32Add_TNode_Word32T(
                this as *mut CodeAssembler,
                args_count,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    this as *mut CodeAssembler,
                    kJSArgcReceiverSlots,
                )),
            );
        }
        let builtin = Builtins::InterpreterPushArgsThenCall(receiver_mode, interpreter_push_args_mode::kOther);
        CodeAssembler::TailCallBuiltinThenBytecodeDispatch::<Word32T, IntPtrT, JSAny>(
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

    /// Call JSFunction or Callable |function| with |arg_count| arguments (not
    /// including receiver) passed as |args|, possibly including the receiver
    /// depending on |receiver_mode|. After the call returns directly dispatches to
    /// the next bytecode.
    pub unsafe fn CallJSAndDispatch_TNode_Word32T(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch::<JSAny, Word32T, ReadOnly<Undefined>>(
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
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
        args: TNode<Object>,
        args_6: TNode<Object>,
        args_7: TNode<Object>,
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
            CodeAssembler::compiler_TailCallBuiltinThenBytecodeDispatch_Builtin_Node_ptr_TNode_JSAny_TNode_Word32T_T_TN_24455::<Object>(this as *mut CodeAssembler, builtin, context.to_Node_ptr(), function, arg_count, args, args_6, args_7);
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSAndDispatch_TNode_Object_TNode_Object(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
        args: TNode<Object>,
        args_6: TNode<Object>,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::compiler_TailCallBuiltinThenBytecodeDispatch_Builtin_Node_ptr_TNode_JSAny_TNode_Word32T_T_TN_24455::<ReadOnly<Undefined>>(this as *mut CodeAssembler, builtin, context.to_Node_ptr(), function, arg_count, CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler), args, args_6);
        } else {
            CodeAssembler::compiler_TailCallBuiltinThenBytecodeDispatch_Builtin_Node_ptr_TNode_JSAny_TNode_Word32T_T_TN_8e2d9::<Object>(this as *mut CodeAssembler, builtin, context.to_Node_ptr(), function, arg_count, args, args_6);
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use_ =
            op_or((*this).implicit_register_use_, implicit_register_use::kWriteAccumulator);
    }

    pub unsafe fn CallJSAndDispatch_TNode_Object(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
        args: TNode<Object>,
    ) {
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, arg_count);
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::compiler_TailCallBuiltinThenBytecodeDispatch_Builtin_Node_ptr_TNode_JSAny_TNode_Word32T_T_TN_8e2d9::<ReadOnly<Undefined>>(this as *mut CodeAssembler, builtin, context.to_Node_ptr(), function, arg_count, CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler), args);
        } else {
            CodeAssembler::TailCallBuiltinThenBytecodeDispatch::<JSAny, Word32T, Object>(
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

    /// Call JSFunction or Callable |function| with |args|
    /// arguments (not including receiver), and the final argument being spread.
    /// After the call returns directly dispatches to the next bytecode.
    pub unsafe fn CallJSWithSpreadAndDispatch(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        args: *const InterpreterAssembler_RegListNodePair,
        slot_id: TNode<UintPtrT>,
    ) {
        let maybe_feedback_vector = Self::LoadFeedbackVector(this);
        rt::local!(receiver, __Cr_function_7c2b3<TNode<JSAny>>);
        __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_5ddf5(
            receiver,
            InterpreterAssembler_CallJSWithSpreadAndDispatch_Lambda { this_: this },
        );
        let _receiver = rt::guard(receiver);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            function,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<JSAny>>::__Cr_new_function_fn_ref_28cb7(receiver)).0,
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
        let args_count = (*args).reg_count();
        CodeAssembler::TailCallBuiltinThenBytecodeDispatch::<Word32T, IntPtrT, JSAny>(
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
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode<Object, true> {
        CodeAssembler::Cast_T::<Object>(
            (*this).this_ as *mut CodeAssembler,
            InterpreterAssembler::LoadRegisterAtOperandIndex((*this).this_, 1),
            rt::EMPTY.as_ptr(),
        )
    }
}

impl InterpreterAssembler {
    /// Call constructor |target| with |args| arguments (not including receiver).
    /// The |new_target| is the same as the |target| for the new keyword, but
    /// differs for the super keyword.
    pub unsafe fn Construct(
        this: *mut Self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        args: *const InterpreterAssembler_RegListNodePair,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: TNode_Union_FeedbackVector_Undefined,
    ) -> TNode<Object> {
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(var_site, TypedCodeAssemblerVariable<AllocationSite>);
        TypedCodeAssemblerVariable::<AllocationSite>::ctor::<{ PhiMachineRepresentationOf_AllocationSite }>(
            var_site,
            this as *mut CodeAssembler,
        );
        let _var_site = rt::guard(var_site);
        rt::local!(return_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(return_result, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _return_result = rt::guard(return_result);
        rt::local!(try_fast_construct, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(try_fast_construct, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _try_fast_construct = rt::guard(try_fast_construct);
        rt::local!(construct_generic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(construct_generic, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _construct_generic = rt::guard(construct_generic);
        rt::local!(construct_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            construct_array,
            this as *mut CodeAssembler,
            var_site as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _construct_array = rt::guard(construct_array);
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
                CodeAssembler::Signed(this as *mut CodeAssembler, TNode::<WordT>::new_T::<UintPtrT>(slot_id)),
            ),
            update_feedback_mode::kOptionalFeedback,
            try_fast_construct,
            construct_array,
            var_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_fast_construct);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using FastConstruct builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9171.p() }),
            ),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(target),
            )),
            construct_generic,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSFunction(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    this as *mut CodeAssembler,
                    target,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            construct_generic,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
                Word32T,
                IntPtrT,
                JSAny,
                JSAny,
                ReadOnly<Undefined>,
                Object,
            >(
                this as *mut CodeAssembler,
                builtin::InterpreterPushArgsThenFastConstructFunction,
                TNode::<Object>::new_T::<Context>(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, construct_generic);
        // TODO(bmeurer): Remove the generic type_info parameter from the Construct.
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using Construct builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea207.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(interpreter_push_args_mode::kOther);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
                Word32T,
                IntPtrT,
                JSAny,
                JSAny,
                ReadOnly<Undefined>,
                Object,
            >(
                this as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, construct_array);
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
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_result,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
                Word32T,
                IntPtrT,
                JSAny,
                JSAny,
                AllocationSite,
                Object,
            >(
                this as *mut CodeAssembler,
                builtin,
                TNode::<Object>::new_T::<Context>(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                TypedCodeAssemblerVariable::<AllocationSite>::value(var_site),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, return_result);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_result);
        TypedCodeAssemblerVariable::<Object>::value(var_result)
    }

    /// Call constructor |target| with |args| arguments (not including
    /// receiver). The last argument is always a spread. The |new_target| is the
    /// same as the |target| for the new keyword, but differs for the super
    /// keyword.
    pub unsafe fn ConstructWithSpread(
        this: *mut Self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        args: *const InterpreterAssembler_RegListNodePair,
        slot_id: TNode<UintPtrT>,
    ) -> TNode<Object> {
        // TODO(bmeurer): Unify this with the Construct bytecode feedback
        // above once we have a way to pass the AllocationSite to the Array
        // constructor _and_ spread the last argument at the same time.
        // TODO(syg): Is the feedback collection logic here the same as
        // CollectConstructFeedback?
        rt::local!(extra_checks, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(extra_checks, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _extra_checks = rt::guard(extra_checks);
        rt::local!(construct, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(construct, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _construct = rt::guard(construct);
        let maybe_feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            Self::LoadFeedbackVector(this),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<HeapObject>(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d6ae.p() }),
            )),
            construct,
            goto_hint::kNone,
        );
        let feedback_vector =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FeedbackVector(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                this as *mut CodeAssembler,
                maybe_feedback_vector,
                rt::EMPTY.as_ptr(),
            ));
        // Increment the call count.
        CodeStubAssembler::IncrementCallCount(this as *mut CodeStubAssembler, feedback_vector, slot_id);
        // Check if we have monomorphic {new_target} feedback already.
        let feedback = <CodeAssembler_CheckedNode<MaybeObject, true>>::to_TNode_HeapObjectReference_HeapObjectReference(
            &mut CodeAssembler::Cast_T::<MaybeObject>(
                this as *mut CodeAssembler,
                CodeStubAssembler::LoadFeedbackVectorSlot::<UintPtrT>(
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakReferenceToObject(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<HeapObjectReference>(feedback),
                TNode::<Object>::new_T::<JSAny>(new_target),
            )),
            construct,
            extra_checks,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, extra_checks);
        {
            rt::local!(check_initialized, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(check_initialized, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _check_initialized = rt::guard(check_initialized);
            rt::local!(initialize, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(initialize, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _initialize = rt::guard(initialize);
            rt::local!(mark_megamorphic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(mark_megamorphic, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _mark_megamorphic = rt::guard(mark_megamorphic);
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
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<Symbol>(CodeAssembler::HeapConstantNoHole::<Symbol>(
                    this as *mut CodeAssembler,
                    FeedbackVector::MegamorphicSentinel(CodeAssembler::isolate(this as *const CodeAssembler)),
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8a47f.p() }),
            );
            CodeAssembler::GotoIf(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_megamorphic),
                construct,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWeakOrCleared_TNode_HeapObjectReference(
                    this as *mut CodeStubAssembler,
                    feedback,
                )),
                check_initialized,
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCleared(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<HeapObjectReference>(feedback),
                )),
                initialize,
                mark_megamorphic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_initialized);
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
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObjectReference>(feedback),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<Symbol>>(
                    CodeStubAssembler::UninitializedSymbolConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6fb85.p() }),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_uninitialized),
                initialize,
                mark_megamorphic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, initialize);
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
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                        this as *mut CodeStubAssembler,
                        TNode::<MaybeObject>::new_T::<JSAny>(new_target),
                    )),
                    mark_megamorphic,
                    goto_hint::kNone,
                );
                // Check if the {new_target} is a JSFunction or JSBoundFunction
                // in the current native context.
                rt::local!(var_current, TypedCodeAssemblerVariable<HeapObject>);
                TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
                    var_current,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        this as *mut CodeAssembler,
                        new_target,
                        rt::EMPTY.as_ptr(),
                    )),
                    this as *mut CodeAssembler,
                );
                let _var_current = rt::guard(var_current);
                rt::local!(loop_, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    loop_,
                    this as *mut CodeAssembler,
                    var_current as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _loop = rt::guard(loop_);
                rt::local!(done_loop, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
                let _done_loop = rt::guard(done_loop);
                CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
                {
                    rt::local!(if_boundfunction, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_boundfunction,
                        this as *mut CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_boundfunction = rt::guard(if_boundfunction);
                    rt::local!(if_function, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(if_function, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
                    let _if_function = rt::guard(if_function);
                    let current = TypedCodeAssemblerVariable::<HeapObject>::value(var_current);
                    let current_instance_type =
                        CodeStubAssembler::LoadInstanceType(this as *mut CodeStubAssembler, current);
                    CodeAssembler::GotoIf(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                            this as *mut CodeStubAssembler,
                            TNode::<Int32T>::new_T::<Uint16T>(current_instance_type),
                            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
                        )),
                        if_boundfunction,
                        goto_hint::kNone,
                    );
                    CodeAssembler::Branch_TNode_IntegralT(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSFunctionInstanceType(
                            this as *mut CodeStubAssembler,
                            TNode::<Int32T>::new_T::<Uint16T>(current_instance_type),
                        )),
                        if_function,
                        mark_megamorphic,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_function);
                    // Check that the JSFunction {current} is in the current native
                    // context.
                    let current_context = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(
                        &mut CodeAssembler::Cast_T::<Object>(
                            this as *mut CodeAssembler,
                            CodeStubAssembler::LoadObjectField(
                                this as *mut CodeStubAssembler,
                                current,
                                offset_of!(JSFunction, context_) as i32,
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    let current_native_context =
                        CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, current_context);
                    CodeAssembler::Branch_TNode_IntegralT(
                        this as *mut CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                            this as *mut CodeStubAssembler,
                            TNode::<Union_Smi_Object_aab6>::new_T::<NativeContext>(
                                CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
                            ),
                            TNode::<Union_Smi_Object_aab6>::new_T::<NativeContext>(current_native_context),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_e35b8.p(),
                            }),
                        )),
                        done_loop,
                        mark_megamorphic,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_boundfunction);
                    // Continue with the [[BoundTargetFunction]] of {current}.
                    TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                        var_current,
                        CodeStubAssembler::LoadObjectField_HeapObject(
                            this as *mut CodeStubAssembler,
                            current,
                            offset_of!(JSBoundFunction, bound_target_function_) as i32,
                        ),
                    );
                    CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_loop);
                CodeStubAssembler::StoreWeakReferenceInFeedbackVector(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot_id,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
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
                CodeAssembler::Goto(this as *mut CodeAssembler, construct);
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, mark_megamorphic);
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
                TNode::<Union_Smi_Object_aab6>::new_T::<Symbol>(CodeAssembler::HeapConstantNoHole::<Symbol>(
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
            CodeAssembler::Goto(this as *mut CodeAssembler, construct);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, construct);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"call using ConstructWithSpread builtin".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c9bb.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(interpreter_push_args_mode::kWithFinalSpread);
        let args_count = CodeStubAssembler::JSParameterCount(this as *mut CodeStubAssembler, (*args).reg_count());
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            Word32T,
            IntPtrT,
            JSAny,
            JSAny,
            ReadOnly<Undefined>,
            Object,
        >(
            this as *mut CodeAssembler,
            builtin,
            TNode::<Object>::new_T::<Context>(context),
            args_count,
            (*args).base_reg_location(),
            target,
            new_target,
            CodeStubAssembler::UndefinedConstant(this as *mut CodeStubAssembler),
        )
    }

    /// Call constructor |target|, forwarding all arguments in the current JS
    /// frame.
    /// TODO(v8:13249): Add a FastConstruct variant to avoid pushing arguments twice
    /// (once here, and once again in construct stub).
    pub unsafe fn ConstructForwardAllArgs(
        this: *mut Self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        slot_id: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        rt::local!(var_result, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(var_site, TypedCodeAssemblerVariable<AllocationSite>);
        TypedCodeAssemblerVariable::<AllocationSite>::ctor::<{ PhiMachineRepresentationOf_AllocationSite }>(
            var_site,
            this as *mut CodeAssembler,
        );
        let _var_site = rt::guard(var_site);
        rt::local!(construct, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(construct, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _construct = rt::guard(construct);
        let maybe_feedback_vector = Self::LoadFeedbackVector(this);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(maybe_feedback_vector),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3581a.p() }),
            )),
            construct,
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
            construct,
            construct,
            var_site,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, construct);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAny, JSAny, Object>(
            this as *mut CodeAssembler,
            builtin::InterpreterForwardAllArgsThenConstruct,
            TNode::<Object>::new_T::<Context>(context),
            target,
            new_target,
        )
    }

    /// Call runtime function with |args| arguments.
    pub unsafe fn CallRuntimeN<T: Copy>(
        this: *mut Self,
        function_id: TNode<Uint32T>,
        context: TNode<Context>,
        args: *const InterpreterAssembler_RegListNodePair,
        return_count: i32,
    ) -> TNode<T> {
        // Get the function entry from the function id.
        let function_table = CodeAssembler::ReinterpretCast::<RawPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::ExternalConstant(
                this as *mut CodeAssembler,
                ExternalReference::runtime_function_table_address(CodeAssembler::isolate(this as *const CodeAssembler)),
            )
            .to_Node_ptr(),
        );
        let function_offset = CodeAssembler::Int32Mul_TNode_Word32T(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(function_id),
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                this as *mut CodeAssembler,
                size_of::<Runtime_Function>() as i32,
            )),
        );
        let function = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<RawPtrT>(function_table),
            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                this as *mut CodeAssembler,
                function_offset,
            )),
        );
        let function_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            function.to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                offset_of!(Runtime_Function, entry) as isize,
            )),
        );
        let centry = Builtins::InterpreterCEntry(return_count);
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Word32T, IntPtrT, RawPtrT, T>(
            this as *mut CodeAssembler,
            centry,
            TNode::<Object>::new_T::<Context>(context),
            (*args).reg_count(),
            (*args).base_reg_location(),
            function_entry,
        )
    }

    /// Adjusts the interrupt budget by the provided weight. Returns the new
    /// budget.
    pub unsafe fn UpdateInterruptBudget(this: *mut Self, weight: TNode<Int32T>) -> TNode<Int32T> {
        let function = Self::LoadFunctionClosure(this);
        let feedback_cell = CodeStubAssembler::LoadObjectField_FeedbackCell(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSFunction>(function),
            offset_of!(JSFunction, feedback_cell_) as i32,
        );
        let old_budget = CodeStubAssembler::LoadObjectField_Int32T(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<FeedbackCell>(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget_) as i32,
        );
        // Update budget by |weight| and check if it reaches zero.
        let new_budget = CodeAssembler::Int32Sub(this as *mut CodeAssembler, old_budget, weight);
        // Update budget.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Int32T, { internal_value_7e54b }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<FeedbackCell>(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget_) as i32,
            new_budget,
        );
        new_budget
    }

    pub unsafe fn DecreaseInterruptBudget(
        this: *mut Self,
        weight: TNode<Int32T>,
        stack_check_behavior: InterpreterAssembler_StackCheckBehavior,
    ) {
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"[ DecreaseInterruptBudget".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30601.p() }),
            ),
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(interrupt_check, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(interrupt_check, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _interrupt_check = rt::guard(interrupt_check);
        // Assert that the weight is positive.
        // Make sure we include the current bytecode in the budget calculation.
        let weight_after_bytecode = CodeAssembler::Int32Add(
            this as *mut CodeAssembler,
            weight,
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, Self::CurrentBytecodeSize(this)),
        );
        let new_budget = Self::UpdateInterruptBudget(this, weight_after_bytecode);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThanOrEqual(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(new_budget),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(this as *mut CodeAssembler, 0)),
            )),
            done,
            interrupt_check,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, interrupt_check);
        let function = Self::LoadFunctionClosure(this);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            this as *mut CodeAssembler,
            if stack_check_behavior == Self::kEnableStackCheck {
                Runtime::kBytecodeBudgetInterruptWithStackCheck_Ignition
            } else {
                Runtime::kBytecodeBudgetInterrupt_Ignition
            },
            TNode::<Object>::new_T::<Context>(Self::GetContext(this)),
            function,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        CodeAssembler::Comment(
            this as *mut CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"] DecreaseInterruptBudget".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9b48.p() }),
            ),
        );
    }

    /// Updates and returns BytecodeOffset() advanced by the current bytecode's
    /// size. Traces the exit of the current bytecode.
    pub unsafe fn Advance(this: *mut Self) -> TNode<IntPtrT> {
        Self::Advance_i32(this, Self::CurrentBytecodeSize(this))
    }

    /// Updates and returns BytecodeOffset() advanced by delta bytecodes.
    /// Traces the exit of the current bytecode.
    pub unsafe fn Advance_i32(this: *mut Self, delta: i32) -> TNode<IntPtrT> {
        Self::Advance_TNode_IntPtrT(this, CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, delta as isize))
    }

    pub unsafe fn Advance_TNode_IntPtrT(this: *mut Self, delta: TNode<IntPtrT>) -> TNode<IntPtrT> {
        let next_offset =
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), delta);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(&raw mut (*this).bytecode_offset_, next_offset);
        next_offset
    }

    /// Jump to a specific bytecode offset.
    pub unsafe fn JumpToOffset(this: *mut Self, new_bytecode_offset: TNode<IntPtrT>) {
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(&raw mut (*this).bytecode_offset_, new_bytecode_offset);
        let target_bytecode = CodeAssembler::UncheckedCast::<WordT, RawPtrT>(
            this as *mut CodeAssembler,
            Self::LoadBytecode(this, new_bytecode_offset),
        );
        Self::DispatchToBytecode(this, TNode::<WordT>::new_T::<RawPtrT>(target_bytecode), new_bytecode_offset);
    }

    /// Jump forward relative to the current bytecode by the |jump_offset|.
    pub unsafe fn Jump(this: *mut Self, jump_offset: TNode<IntPtrT>) {
        Self::JumpToOffset(
            this,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(this as *mut CodeAssembler, Self::BytecodeOffset(this), jump_offset),
        );
    }

    /// Jump backward relative to the current bytecode by the |jump_offset|.
    pub unsafe fn JumpBackward(this: *mut Self, jump_offset: TNode<IntPtrT>) {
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

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// |condition| is true. Helper function for JumpIfTaggedEqual and
    /// JumpIfTaggedNotEqual.
    pub unsafe fn JumpConditional(this: *mut Self, condition: TNode<BoolT>, jump_offset: TNode<IntPtrT>) {
        rt::local!(match_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(match_, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(match_);
        rt::local!(no_match, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_match, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_match = rt::guard(no_match);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            match_,
            no_match,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, match_);
        Self::Jump(this, jump_offset);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_match);
        Self::Dispatch(this);
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the |condition| is true. Helper function for
    /// JumpIfTaggedEqual and JumpIfTaggedNotEqual.
    pub unsafe fn JumpConditionalByImmediateOperand(this: *mut Self, condition: TNode<BoolT>, operand_index: i32) {
        rt::local!(match_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(match_, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(match_);
        rt::local!(no_match, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_match, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_match = rt::guard(no_match);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            match_,
            no_match,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, match_);
        let jump_offset = CodeAssembler::Signed(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(Self::BytecodeOperandUImmWord(this, operand_index)),
        );
        Self::Jump(this, jump_offset);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_match);
        Self::Dispatch(this);
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the |condition| is true. The constant's index is specified
    /// in operand |operand_index|. Helper function for JumpIfTaggedEqualConstant
    /// and JumpIfTaggedNotEqualConstant.
    pub unsafe fn JumpConditionalByConstantOperand(this: *mut Self, condition: TNode<BoolT>, operand_index: i32) {
        rt::local!(match_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(match_, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _match = rt::guard(match_);
        rt::local!(no_match, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(no_match, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _no_match = rt::guard(no_match);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(condition),
            match_,
            no_match,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, match_);
        let jump_offset = Self::LoadAndUntagConstantPoolEntryAtOperandIndex(this, operand_index);
        Self::Jump(this, jump_offset);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_match);
        Self::Dispatch(this);
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// word values |lhs| and |rhs| are equal.
    pub unsafe fn JumpIfTaggedEqual_TNode_IntPtrT(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        jump_offset: TNode<IntPtrT>,
    ) {
        Self::JumpConditional(
            this,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05651.p() }),
            ),
            jump_offset,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the word values |lhs| and |rhs| are equal.
    pub unsafe fn JumpIfTaggedEqual(this: *mut Self, lhs: TNode<Object>, rhs: TNode<Object>, operand_index: i32) {
        Self::JumpConditionalByImmediateOperand(
            this,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1f536.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the word values |lhs| and |rhs| are equal.
    /// The constant's index is specified in operand |operand_index|.
    pub unsafe fn JumpIfTaggedEqualConstant(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        operand_index: i32,
    ) {
        Self::JumpConditionalByConstantOperand(
            this,
            CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_01701.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// word values |lhs| and |rhs| are not equal.
    pub unsafe fn JumpIfTaggedNotEqual_TNode_IntPtrT(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        jump_offset: TNode<IntPtrT>,
    ) {
        Self::JumpConditional(
            this,
            CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_33108.p() }),
            ),
            jump_offset,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the word values |lhs| and |rhs| are not equal.
    pub unsafe fn JumpIfTaggedNotEqual(this: *mut Self, lhs: TNode<Object>, rhs: TNode<Object>, operand_index: i32) {
        Self::JumpConditionalByImmediateOperand(
            this,
            CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c22ca.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the word values |lhs| and |rhs| are not equal.
    /// The constant's index is specified in operand |operand_index|.
    pub unsafe fn JumpIfTaggedNotEqualConstant(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        operand_index: i32,
    ) {
        Self::JumpConditionalByConstantOperand(
            this,
            CodeStubAssembler::TaggedNotEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(lhs),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(rhs),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe264.p() }),
            ),
            operand_index,
        );
    }

    /// Load the bytecode at |bytecode_offset|.
    pub unsafe fn LoadBytecode(this: *mut Self, bytecode_offset: TNode<IntPtrT>) -> TNode<WordT> {
        let bytecode = CodeAssembler::Load_Uint8T_TNode_WordT(
            this as *mut CodeAssembler,
            Self::BytecodeArrayTaggedPointer(this).to_Node_ptr(),
            TNode::<WordT>::new_T::<IntPtrT>(bytecode_offset),
        );
        TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Uint8T>(bytecode),
        ))
    }

    /// Load the parameter count of the current function from its BytecodeArray.
    pub unsafe fn LoadParameterCountWithoutReceiver(this: *mut Self) -> TNode<IntPtrT> {
        let parameter_count = CodeStubAssembler::LoadBytecodeArrayParameterCountWithoutReceiver(
            this as *mut CodeStubAssembler,
            Self::BytecodeArrayTaggedPointer(this),
        );
        CodeAssembler::ChangeInt32ToIntPtr(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(parameter_count),
        )
    }

    /// Look ahead for short Star and inline it in a branch, including subsequent
    /// dispatch. Anything after this point can assume that the following
    /// instruction was not a short Star.
    pub unsafe fn StarDispatchLookahead(this: *mut Self, target_bytecode: TNode<WordT>) {
        rt::local!(do_inline_star, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(do_inline_star, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _do_inline_star = rt::guard(do_inline_star);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        // Check whether the following opcode is one of the short Star codes. All
        // opcodes higher than the short Star variants are invalid, and invalid
        // opcodes are never deliberately written, so we can use a one-sided check.
        // This is no less secure than the normal-length Star handler, which performs
        // no validation on its operand.
        const { assert!(bytecode::kLastShortStar as i32 + 1 == bytecode::kIllegal as i32) };
        const { assert!(bytecode::kIllegal == bytecode::kLast) };
        let first_short_star_bytecode =
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, bytecode::kFirstShortStar as i32);
        let is_star = CodeAssembler::Uint32GreaterThanOrEqual(
            this as *mut CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateWordToInt32(
                this as *mut CodeStubAssembler,
                target_bytecode,
            )),
            TNode::<Word32T>::new_T::<Int32T>(first_short_star_bytecode),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(is_star),
            do_inline_star,
            done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, do_inline_star);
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    /// Build code for short Star at the current BytecodeOffset() and Advance() to
    /// the next dispatch offset.
    pub unsafe fn InlineShortStar(this: *mut Self, target_bytecode: TNode<WordT>) {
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

    /// Dispatch to the bytecode.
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

    /// Dispatches to |target_bytecode| at BytecodeOffset(). Includes short-star
    /// lookahead if the current bytecode_ is likely followed by a short-star
    /// instruction.
    pub unsafe fn DispatchToBytecodeWithOptionalStarLookahead(this: *mut Self, target_bytecode: TNode<WordT>) {
        if Bytecodes::IsStarLookahead((*this).bytecode_, (*this).operand_scale_) {
            Self::StarDispatchLookahead(this, target_bytecode);
        }
        Self::DispatchToBytecode(this, target_bytecode, Self::BytecodeOffset(this));
    }

    /// Dispatch to |target_bytecode| at |new_bytecode_offset|.
    /// |target_bytecode| should be equivalent to loading from the offset.
    pub unsafe fn DispatchToBytecode(
        this: *mut Self,
        target_bytecode: TNode<WordT>,
        new_bytecode_offset: TNode<IntPtrT>,
    ) {
        let target_code_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            Self::DispatchTablePointer(this).to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize(this as *mut CodeStubAssembler, target_bytecode),
        );
        Self::DispatchToBytecodeHandlerEntry(this, target_code_entry, new_bytecode_offset);
    }

    /// Dispatch to the bytecode handler with code entry point |handler_entry|.
    pub unsafe fn DispatchToBytecodeHandlerEntry(
        this: *mut Self,
        handler_entry: TNode<RawPtrT>,
        bytecode_offset: TNode<IntPtrT>,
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

    /// Dispatch bytecode as wide operand variant.
    pub unsafe fn DispatchWide(this: *mut Self, operand_scale: OperandScale) {
        // Dispatching a wide bytecode requires treating the prefix
        // bytecode a base pointer into the dispatch table and dispatching
        // the bytecode that follows relative to this base.
        //
        //   Indices 0-255 correspond to bytecodes with operand_scale == 0
        //   Indices 256-511 correspond to bytecodes with operand_scale == 1
        //   Indices 512-767 correspond to bytecodes with operand_scale == 2
        let next_bytecode_offset = Self::Advance_i32(this, 1);
        let next_bytecode = Self::LoadBytecode(this, next_bytecode_offset);
        let base_index: TNode<IntPtrT> = match operand_scale {
            operand_scale::kDouble => {
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, (1i32 << kBitsPerByte) as isize)
            }
            operand_scale::kQuadruple => {
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, (2i32 << kBitsPerByte) as isize)
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let target_index = CodeAssembler::IntPtrAdd(
            this as *mut CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(base_index),
            next_bytecode,
        );
        let target_code_entry = CodeAssembler::Load_RawPtrT_TNode_WordT(
            this as *mut CodeAssembler,
            Self::DispatchTablePointer(this).to_Node_ptr(),
            CodeStubAssembler::TimesSystemPointerSize(this as *mut CodeStubAssembler, target_index),
        );
        Self::DispatchToBytecodeHandlerEntry(this, target_code_entry, next_bytecode_offset);
    }

    /// Updates the profiler interrupt budget for a return.
    pub unsafe fn UpdateInterruptBudgetOnReturn(this: *mut Self) {
        // TODO(rmcilroy): Investigate whether it is worth supporting self
        // optimization of primitive functions like FullCodegen.

        // Update profiling count by the number of bytes between the end of the
        // current bytecode and the start of the first one, to simulate backedge to
        // start of function.
        //
        // With headers and current offset, the bytecode array layout looks like:
        //
        //           <---------- simulated backedge ----------
        // | header | first bytecode | .... | return bytecode |
        //  |<------ current offset ------->
        //  ^ tagged bytecode array pointer
        //
        // UpdateInterruptBudget already handles adding the bytecode size to the
        // length of the back-edge, so we just have to correct for the non-zero offset
        // of the first bytecode.

        let profiling_weight = CodeAssembler::Int32Sub(
            this as *mut CodeAssembler,
            CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, Self::BytecodeOffset(this)),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, Self::kFirstBytecodeOffset),
        );
        Self::DecreaseInterruptBudget(this, profiling_weight, Self::kDisableStackCheck);
    }

    pub unsafe fn LoadOsrState(this: *mut Self, feedback_vector: TNode<FeedbackVector>) -> TNode<Int8T> {
        // We're loading an 8-bit field, mask it.
        CodeAssembler::UncheckedCast::<Word32T, Int8T>(
            this as *mut CodeAssembler,
            CodeAssembler::Word32And(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int8T>(CodeStubAssembler::LoadObjectField_Int8T(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<FeedbackVector>(feedback_vector),
                    offset_of!(FeedbackVector, osr_state_) as i32,
                )),
                0xFF,
            ),
        )
    }

    /// Abort with the given abort reason.
    pub unsafe fn Abort(this: *mut Self, abort_reason: AbortReason) {
        let abort_id = CodeAssembler::compiler_SmiConstant_T_668_e27d9(this as *mut CodeAssembler, abort_reason);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Smi, Object>(
            this as *mut CodeAssembler,
            Runtime::kAbort,
            TNode::<Object>::new_T::<Context>(Self::GetContext(this)),
            abort_id,
        );
    }

    pub unsafe fn AbortIfWordNotEqual(
        this: *mut Self,
        lhs: TNode<WordT>,
        rhs: TNode<WordT>,
        abort_reason: AbortReason,
    ) {
        rt::local!(ok, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(ok);
        rt::local!(abort, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(abort, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _abort = rt::guard(abort);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(this as *mut CodeAssembler, lhs, rhs)),
            ok,
            abort,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, abort);
        Self::Abort(this, abort_reason);
        CodeAssembler::Goto(this as *mut CodeAssembler, ok);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, ok);
    }

    pub unsafe fn OnStackReplacement(
        this: *mut Self,
        context: TNode<Context>,
        feedback_vector: TNode<FeedbackVector>,
        relative_jump: TNode<IntPtrT>,
        loop_depth: TNode<Int32T>,
        feedback_slot: TNode<IntPtrT>,
        osr_state: TNode<Int8T>,
        params: InterpreterAssembler_OnStackReplacementParams,
    ) {
        // Three cases may cause us to attempt OSR, in the following order:
        //
        // 1) Presence of cached OSR Turbofan/Maglev code.
        // 2) The OSR urgency exceeds the current loop depth - in that case, trigger
        //    a Turbofan/Maglev OSR compilation.
        // 3) Presence of cached OSR Sparkplug code.

        rt::local!(maybe_target_code, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            maybe_target_code,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0)),
            this as *mut CodeAssembler,
        );
        let _maybe_target_code = rt::guard(maybe_target_code);
        rt::local!(baseline, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(baseline, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _baseline = rt::guard(baseline);
        rt::local!(maybe_osr_to_opt, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(maybe_osr_to_opt, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _maybe_osr_to_opt = rt::guard(maybe_osr_to_opt);
        rt::local!(osr_to_opt, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(osr_to_opt, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _osr_to_opt = rt::guard(osr_to_opt);
        rt::local!(osr_to_sparkplug, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(osr_to_sparkplug, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _osr_to_sparkplug = rt::guard(osr_to_sparkplug);
        // Case 1).
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            let maybe_cached_osr_code = CodeStubAssembler::LoadFeedbackVectorSlot::<IntPtrT>(
                this as *mut CodeStubAssembler,
                feedback_vector,
                feedback_slot,
                0,
            );
            CodeAssembler::GotoIf(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCleared(
                    this as *mut CodeStubAssembler,
                    maybe_cached_osr_code,
                )),
                next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<Object>::op_assign(
                maybe_target_code,
                TNode::<Object>::new_T::<HeapObject>(CodeStubAssembler::GetHeapObjectAssumeWeak(
                    this as *mut CodeStubAssembler,
                    maybe_cached_osr_code,
                )),
            );
            // Is it marked_for_deoptimization? If yes, clear the slot.
            let code_wrapper = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_CodeWrapper_CodeWrapper(
                &mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(maybe_target_code),
                    rt::EMPTY.as_ptr(),
                ),
            );
            TypedCodeAssemblerVariable::<Object>::op_assign(
                maybe_target_code,
                TNode::<Object>::new_T::<Code>(CodeStubAssembler::LoadCodePointerFromObject(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<CodeWrapper>(code_wrapper),
                    offset_of!(CodeWrapper, code_) as i32,
                )),
            );
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsMarkedForDeoptimization(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::compiler_TrustedCast_T_i8_ptr_i8_ptr_600_d39c9::<Object>(
                        this as *mut CodeAssembler,
                        TypedCodeAssemblerVariable::<Object>::value(maybe_target_code),
                        c"read access only".as_ptr(),
                        rt::EMPTY.as_ptr(),
                    ),
                )),
                osr_to_opt,
                goto_hint::kNone,
            );
            CodeStubAssembler::StoreFeedbackVectorSlot(
                this as *mut CodeStubAssembler,
                feedback_vector,
                CodeAssembler::Unsigned(this as *mut CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(feedback_slot)),
                TNode::<Union_Smi_Object_aab6>::new_T::<ClearedWeakValue>(CodeStubAssembler::ClearedValue(
                    this as *mut CodeStubAssembler,
                )),
                UNSAFE_SKIP_WRITE_BARRIER,
                0,
            );
            TypedCodeAssemblerVariable::<Object>::op_assign(
                maybe_target_code,
                TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(this as *mut CodeAssembler, 0)),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        // Case 2).
        let osr_urgency = CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            TNode::<Int32T>::new_T::<Int8T>(osr_state),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, BitField_u32_0_3_u8::base_kMask_94db8 as i32),
        );
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Uint32LessThan(
                this as *mut CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(loop_depth),
                TNode::<Word32T>::new_T::<Int32T>(osr_urgency),
            )),
            maybe_osr_to_opt,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, baseline);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, maybe_osr_to_opt);
        let flags = CodeStubAssembler::LoadObjectField_Uint16T(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<FeedbackVector>(feedback_vector),
            offset_of!(FeedbackVector, flags_) as i32,
        );
        let in_progress = TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
            this as *mut CodeAssembler,
            TNode::<Int32T>::new_T::<Uint16T>(flags),
            CodeAssembler::Int32Constant(this as *mut CodeAssembler, BitField_bool_1_1_u16::base_kMask_41bc2 as i32),
        ));
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal(this as *mut CodeAssembler, in_progress, 0)),
            osr_to_opt,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, baseline);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, baseline);
        // Case 3).
        if params == Self::kBaselineCodeIsCached {
            CodeAssembler::Goto(this as *mut CodeAssembler, osr_to_sparkplug);
        } else {
            let sfi = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSFunction>(Self::LoadFunctionClosure(this)),
                offset_of!(JSFunction, shared_function_info_) as i32,
            );
            CodeStubAssembler::GotoIfSharedFunctionInfoHasBaselineCode(
                this as *mut CodeStubAssembler,
                sfi,
                osr_to_sparkplug,
            );
            Self::JumpBackward(this, relative_jump);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, osr_to_opt);
        let bytecode = Self::BytecodeArrayTaggedPointer(this);
        let length = CodeStubAssembler::LoadAndUntagBytecodeArrayLength(this as *mut CodeStubAssembler, bytecode);
        let weight = CodeAssembler::Uint32Mul(
            this as *mut CodeAssembler,
            length,
            CodeAssembler::Uint32Constant(this as *mut CodeAssembler, (*v8_flags.p()).osr_to_tierup.to_u32()),
        );
        Self::DecreaseInterruptBudget(
            this,
            CodeAssembler::Signed_TNode_Word32T(this as *mut CodeAssembler, TNode::<Word32T>::new_T::<Uint32T>(weight)),
            Self::kDisableStackCheck,
        );
        let expected_param_count = CodeStubAssembler::SmiFromInt32(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadBytecodeArrayParameterCount(this as *mut CodeStubAssembler, bytecode),
        );
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Smi, Object>(
            this as *mut CodeAssembler,
            builtin::InterpreterOnStackReplacement,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(maybe_target_code),
            expected_param_count,
        );
        Self::UpdateInterruptBudget(
            this,
            CodeAssembler::Int32Mul(
                this as *mut CodeAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    this as *mut CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(weight),
                ),
                CodeAssembler::Int32Constant(this as *mut CodeAssembler, -1),
            ),
        );
        Self::JumpBackward(this, relative_jump);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, osr_to_sparkplug);
        // We already compiled the baseline code, so we don't need to handle failed
        // compilation as in the Ignition -> Turbofan case. Therefore we can just
        // tailcall to the OSR builtin.
        Self::SaveBytecodeOffset(this);
        CodeAssembler::TailCallBuiltin(
            this as *mut CodeAssembler,
            builtin::InterpreterOnStackReplacement_ToBaseline,
            TNode::<Object>::new_T::<Context>(context),
        );
    }

    /// Traces the current bytecode by calling |function_id|.
    pub unsafe fn TraceBytecode(this: *mut Self, function_id: Runtime_FunctionId) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_1410::<BytecodeArray, Smi>(
            this as *mut CodeAssembler,
            function_id,
            TNode::<Object>::new_T::<Context>(Self::GetContext(this)),
            Self::BytecodeArrayTaggedPointer(this),
            CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, Self::BytecodeOffset(this)),
            Self::GetAccumulatorUnchecked(this),
        );
    }

    pub unsafe fn TargetSupportsUnalignedAccess() -> bool { true }

    /// Abort if |register_count| is invalid for given register file array.
    pub unsafe fn AbortIfRegisterCountInvalid(
        this: *mut Self,
        parameters_and_registers: TNode<FixedArray>,
        parameter_count: TNode<IntPtrT>,
        register_count: TNode<UintPtrT>,
    ) {
        let array_size = CodeStubAssembler::LoadFixedArrayBaseLength(
            this as *mut CodeStubAssembler,
            TNode::<FixedArrayBase>::new_T::<FixedArray>(parameters_and_registers),
        );
        rt::local!(ok, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(ok, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(ok);
        rt::local!(abort, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(abort, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _abort = rt::guard(abort);
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThanOrEqual(
                this as *mut CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    this as *mut CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(parameter_count),
                    TNode::<WordT>::new_T::<UintPtrT>(register_count),
                ),
                TNode::<WordT>::new_T::<IntPtrT>(array_size),
            )),
            ok,
            abort,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, abort);
        Self::Abort(this, abort_reason::kInvalidParametersAndRegistersInGenerator);
        CodeAssembler::Goto(this as *mut CodeAssembler, ok);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, ok);
    }

    /// Backup/restore register file to/from a fixed array of the correct length.
    /// There is an asymmetry between suspend/export and resume/import.
    /// - Suspend copies arguments and registers to the generator.
    /// - Resume copies only the registers from the generator, the arguments
    ///   are copied by the ResumeGenerator trampoline.
    pub unsafe fn ExportParametersAndRegisterFile(
        this: *mut Self,
        array: TNode<FixedArray>,
        registers: *const InterpreterAssembler_RegListNodePair,
    ) -> TNode<FixedArray> {
        // Store the formal parameters (without receiver) followed by the
        // registers into the generator's internal parameters_and_registers field.
        let parameter_count = Self::LoadParameterCountWithoutReceiver(this);
        let register_count = CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, (*registers).reg_count());
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfRegisterCountInvalid(this, array, parameter_count, register_count);
        }
        {
            rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_index,
                this as *mut CodeAssembler,
            );
            let _var_index = rt::guard(var_index);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            );
            // Iterate over parameters and write them into the array.
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                loop_,
                this as *mut CodeAssembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            rt::local!(done_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done_loop = rt::guard(done_loop);
            let reg_base = CodeAssembler::IntPtrConstant(
                this as *mut CodeAssembler,
                Register::FromParameterIndex(0).ToOperand().wrapping_add(1) as isize,
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
            let index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                    this as *mut CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(index),
                    TNode::<WordT>::new_T::<IntPtrT>(parameter_count),
                )),
                done_loop,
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
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_index,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    index,
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_loop);
        }
        {
            // Iterate over register file and write values into array.
            // The mapping of register to array index must match that used in
            // BytecodeGraphBuilder::VisitResumeGenerator.
            rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_index,
                this as *mut CodeAssembler,
            );
            let _var_index_2 = rt::guard(var_index);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            );
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                loop_,
                this as *mut CodeAssembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop_2 = rt::guard(loop_);
            rt::local!(done_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _done_loop_2 = rt::guard(done_loop);
            CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
            let index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                    this as *mut CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(index),
                    TNode::<WordT>::new_T::<UintPtrT>(register_count),
                )),
                done_loop,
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
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_index,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    this as *mut CodeAssembler,
                    index,
                    CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_loop);
        }
        array
    }

    pub unsafe fn ImportRegisterFile(
        this: *mut Self,
        array: TNode<FixedArray>,
        registers: *const InterpreterAssembler_RegListNodePair,
    ) -> TNode<FixedArray> {
        let parameter_count = Self::LoadParameterCountWithoutReceiver(this);
        let register_count = CodeAssembler::ChangeUint32ToWord(this as *mut CodeAssembler, (*registers).reg_count());
        if FlagValues::debug_code.to_bool() {
            Self::AbortIfRegisterCountInvalid(this, array, parameter_count, register_count);
        }
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 0),
            this as *mut CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            this as *mut CodeAssembler,
            var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done_loop, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done_loop = rt::guard(done_loop);
        CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        let index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
        CodeAssembler::GotoIfNot(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                this as *mut CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(index),
                TNode::<WordT>::new_T::<UintPtrT>(register_count),
            )),
            done_loop,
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
            TNode::<Object>::new_T::<ReadOnly<StaleRegister>>(CodeStubAssembler::StaleRegisterConstant(
                this as *mut CodeStubAssembler,
            )),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_index,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                this as *mut CodeAssembler,
                index,
                CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 1),
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_loop);
        array
    }

    pub unsafe fn CurrentBytecodeSize(this: *const Self) -> i32 {
        Bytecodes::Size((*this).bytecode_, (*this).operand_scale_)
    }

    pub unsafe fn ToNumberOrNumeric(this: *mut Self, mode: Object_Conversion) {
        let object = Self::GetAccumulator(this);
        let context = Self::GetContext(this);
        rt::local!(var_type_feedback, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(
            var_type_feedback,
            this as *mut CodeAssembler,
        );
        let _var_type_feedback = rt::guard(var_type_feedback);
        rt::local!(var_result, TypedCodeAssemblerVariable<Numeric>);
        TypedCodeAssemblerVariable::<Numeric>::ctor::<{ PhiMachineRepresentationOf_Numeric }>(
            var_result,
            this as *mut CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_done, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(if_done);
        rt::local!(if_objectissmi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_objectissmi, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_objectissmi = rt::guard(if_objectissmi);
        rt::local!(if_objectisheapnumber, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_objectisheapnumber, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_objectisheapnumber = rt::guard(if_objectisheapnumber);
        rt::local!(if_objectisother, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_objectisother, this as *mut CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_objectisother = rt::guard(if_objectisother);
        CodeAssembler::GotoIf(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_objectissmi,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            this as *mut CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_objectisheapnumber,
            if_objectisother,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_objectissmi);
        TypedCodeAssemblerVariable::<Numeric>::op_assign(
            var_result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Numeric(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                this as *mut CodeAssembler,
                BinaryOperationFeedback::kSignedSmall,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_objectisheapnumber);
        TypedCodeAssemblerVariable::<Numeric>::op_assign(
            var_result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Numeric(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                this as *mut CodeAssembler,
                BinaryOperationFeedback::kNumber,
            ),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_objectisother);
        let mut builtin = builtin::NonNumberToNumber;
        if mode == object_conversion::kToNumeric {
            builtin = builtin::NonNumberToNumeric;
            // Special case for collecting BigInt feedback.
            rt::local!(not_bigint, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(not_bigint, this as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _not_bigint = rt::guard(not_bigint);
            CodeAssembler::GotoIfNot(
                this as *mut CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigInt(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(this as *mut CodeAssembler, object, rt::EMPTY.as_ptr()),
                    ),
                )),
                not_bigint,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<Numeric>::op_assign(
                var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Numeric(&mut CodeAssembler::Cast_T::<Object>(
                    this as *mut CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable::<Smi>::op_assign(
                var_type_feedback,
                CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                    this as *mut CodeAssembler,
                    BinaryOperationFeedback::kBigInt,
                ),
            );
            CodeAssembler::Goto(this as *mut CodeAssembler, if_done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, not_bigint);
        }
        // Convert {object} by calling out to the appropriate builtin.
        TypedCodeAssemblerVariable::<Numeric>::op_assign(
            var_result,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Numeric(&mut CodeAssembler::Cast_T::<Object>(
                this as *mut CodeAssembler,
                CodeAssembler::CallBuiltin::<Object>(
                    this as *mut CodeAssembler,
                    builtin,
                    TNode::<Object>::new_T::<Context>(context),
                    object,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<Smi>::op_assign(
            var_type_feedback,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(this as *mut CodeAssembler, BinaryOperationFeedback::kAny),
        );
        CodeAssembler::Goto(this as *mut CodeAssembler, if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_done);
        // Record the type feedback collected for {object}.
        let slot_index = Self::BytecodeOperandFeedbackSlot(this, 0);
        let maybe_feedback_vector = TNode::<HeapObject>::new_T::<internal_Union_e13b5<FeedbackVector, Undefined>>(
            Self::LoadFeedbackVector(this),
        );
        CodeStubAssembler::MaybeUpdateFeedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value(var_type_feedback),
            maybe_feedback_vector,
            slot_index,
        );
        Self::SetAccumulator(
            this,
            TNode::<Object>::new_T::<Numeric>(TypedCodeAssemblerVariable::<Numeric>::value(var_result)),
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
    pub interpreted_frame_pointer_: TypedCodeAssemblerVariable<RawPtrT>,
    pub bytecode_array_: TypedCodeAssemblerVariable<BytecodeArray>,
    pub bytecode_offset_: TypedCodeAssemblerVariable<IntPtrT>,
    pub dispatch_table_: TypedCodeAssemblerVariable<ExternalReference>,
    pub accumulator_: TypedCodeAssemblerVariable<Object>,
    pub implicit_register_use_: ImplicitRegisterUse,
    pub made_call_: bool,
    pub reloaded_frame_ptr_: bool,
    pub bytecode_array_valid_: bool,
}

/// A RegListNodePair provides an abstraction over lists of registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler_RegListNodePair {
    pub base_reg_location_: TNode<IntPtrT>,
    pub reg_count_: TNode<Word32T>,
}

impl InterpreterAssembler_RegListNodePair {
    #[inline]
    pub unsafe fn new(base_reg_location: TNode<IntPtrT>, reg_count: TNode<Word32T>) -> Self {
        Self { base_reg_location_: base_reg_location, reg_count_: reg_count }
    }

    #[inline]
    pub unsafe fn reg_count(self) -> TNode<Word32T> { self.reg_count_ }

    #[inline]
    pub unsafe fn base_reg_location(self) -> TNode<IntPtrT> { self.base_reg_location_ }
}

impl InterpreterAssembler {
    #[inline]
    pub unsafe fn LoadFeedbackVectorOrUndefinedIfJitless(this: *mut Self) -> TNode_Union_FeedbackVector_Undefined {
        Self::LoadFeedbackVector(this)
    }
}

/// Decrements the bytecode array's interrupt budget by a 32-bit unsigned
/// |weight| and calls Runtime::kInterrupt if counter reaches zero.
pub type InterpreterAssembler_StackCheckBehavior = u32;
impl InterpreterAssembler {
    pub const kEnableStackCheck: InterpreterAssembler_StackCheckBehavior = 0;
    pub const kDisableStackCheck: InterpreterAssembler_StackCheckBehavior = 1;
}

/// Attempts to OSR.
pub type InterpreterAssembler_OnStackReplacementParams = u32;
impl InterpreterAssembler {
    pub const kBaselineCodeIsCached: InterpreterAssembler_OnStackReplacementParams = 0;
    pub const kDefault: InterpreterAssembler_OnStackReplacementParams = 1;

    /// The BytecodeOffset() is the offset from the ByteCodeArray pointer; to
    /// translate into runtime `BytecodeOffset` (defined in utils.h as the offset
    /// from the start of the bytecode section), this constant has to be applied.
    pub const kFirstBytecodeOffset: i32 = BytecodeArray::kHeaderSize - kHeapObjectTag;

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> Bytecode { (*this).bytecode_ }

    #[inline]
    pub unsafe fn operand_scale(this: *const Self) -> OperandScale { (*this).operand_scale_ }
}
