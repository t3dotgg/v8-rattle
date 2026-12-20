// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-assembler.cc, src/interpreter/interpreter-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_2, function_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::type_traits::{Call, Call_2};
use crate::lib::utility::{make_pair, pair, swap_mut};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1004_VALUE, SOURCE_LOCATION_IMPL_1015_VALUE, SOURCE_LOCATION_IMPL_1117_VALUE,
    SOURCE_LOCATION_IMPL_1197_VALUE, SOURCE_LOCATION_IMPL_1251_VALUE, SOURCE_LOCATION_IMPL_1552_VALUE,
    SOURCE_LOCATION_IMPL_1715_VALUE, SOURCE_LOCATION_IMPL_1725_VALUE, SOURCE_LOCATION_IMPL_1766_VALUE,
    SOURCE_LOCATION_IMPL_1804_VALUE, SOURCE_LOCATION_IMPL_228_VALUE, SOURCE_LOCATION_IMPL_231_VALUE,
    SOURCE_LOCATION_IMPL_271_VALUE, SOURCE_LOCATION_IMPL_282_VALUE, SOURCE_LOCATION_IMPL_286_VALUE,
    SOURCE_LOCATION_IMPL_509_VALUE, SOURCE_LOCATION_IMPL_524_VALUE, SOURCE_LOCATION_IMPL_550_VALUE,
    SOURCE_LOCATION_IMPL_552_VALUE, SOURCE_LOCATION_IMPL_595_VALUE, SOURCE_LOCATION_IMPL_608_VALUE,
    SOURCE_LOCATION_IMPL_82_VALUE, SOURCE_LOCATION_IMPL_867_VALUE, SOURCE_LOCATION_IMPL_883_VALUE,
    SOURCE_LOCATION_IMPL_888_VALUE, SOURCE_LOCATION_IMPL_895_VALUE, SOURCE_LOCATION_IMPL_9_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE,
    PHI_MACHINE_REPRESENTATION_OF_BYTECODE_ARRAY, PHI_MACHINE_REPRESENTATION_OF_CONTEXT,
    PHI_MACHINE_REPRESENTATION_OF_EXTERNAL_REFERENCE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_NUMERIC, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, EncodeTable, TransitionTable};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    InterpreterDispatchDescriptor, InterpreterDispatchDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int16T, Int32T, Int8T, IntPtrT, MachineTypeOf, MachineTypeOfHeapObject, MachineTypeOfUnion, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T,
    RawPtrT, TNode, Uint16T, Uint32T, Uint8T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    BITS_PER_BYTE, BinaryOperationFeedbackType, BranchHint, ConvertReceiverMode, GotoHint, InterpreterPushArgsMode,
    SYSTEM_POINTER_SIZE, kJSArgcReceiverSlots,
};
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation, TypedCodeAssemblerVariable, cast,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandScale, OperandSize, bitor, implicit_register_use, operand_scale,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::fixed_array::{FixedArray, TrustedFixedArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{HeapObjectReference, JSAny, MaybeObject, Numeric, Union};
use crate::src::runtime::runtime::{FunctionId, RuntimeFunction};
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{src::interpreter::bytecode_operands::OperandType, src::roots::roots::RootIndex, src::roots::roots::RootsTable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssembler {
    pub base: CodeStubAssembler,
    pub bytecode: Bytecode,
    pub operand_scale: OperandScale,
    pub interpreted_frame_pointer: TypedCodeAssemblerVariable<RawPtrT>,
    pub bytecode_array: TypedCodeAssemblerVariable<BytecodeArray>,
    pub bytecode_offset: TypedCodeAssemblerVariable<IntPtrT>,
    pub dispatch_table: TypedCodeAssemblerVariable<ExternalReference>,
    pub accumulator: TypedCodeAssemblerVariable<Object>,
    pub implicit_register_use: ImplicitRegisterUse,
    pub made_call: bool,
    pub reloaded_frame_ptr: bool,
    pub bytecode_array_valid: bool,
}

/// A RegListNodePair provides an abstraction over lists of registers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegListNodePair {
    pub base_reg_location: TNode<IntPtrT>,
    pub reg_count: TNode<Word32T>,
}

impl RegListNodePair {
    #[inline]
    pub unsafe fn new(base_reg_location: TNode<IntPtrT>, reg_count: TNode<Word32T>) -> Self {
        Self { base_reg_location, reg_count }
    }

    #[inline]
    pub unsafe fn reg_count(self) -> TNode<Word32T> { self.reg_count }

    #[inline]
    pub unsafe fn base_reg_location(self) -> TNode<IntPtrT> { self.base_reg_location }
}

/// Decrements the bytecode array's interrupt budget by a 32-bit unsigned
/// |weight| and calls Runtime::kInterrupt if counter reaches zero.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterpreterAssemblerStackCheckBehavior {
    EnableStackCheck,
    DisableStackCheck,
}

/// Attempts to OSR.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnStackReplacementParams {
    BaselineCodeIsCached,
    Default,
}

impl InterpreterAssembler {
    #[inline]
    pub unsafe fn load_feedback_vector_or_undefined_if_jitless(
        this: *mut Self,
    ) -> TNode<Union<FeedbackVector, Undefined>> {
        Self::load_feedback_vector(this)
    }

    /// The BytecodeOffset() is the offset from the ByteCodeArray pointer; to
    /// translate into runtime `BytecodeOffset` (defined in utils.h as the offset
    /// from the start of the bytecode section), this constant has to be applied.
    pub const FIRST_BYTECODE_OFFSET: i32 = BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG;

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> Bytecode { (*this).bytecode }

    #[inline]
    pub unsafe fn operand_scale(this: *const Self) -> OperandScale { (*this).operand_scale }

    pub unsafe fn construct(
        this: *mut Self,
        state: *mut CodeAssemblerState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        (*this).bytecode = bytecode;
        (*this).operand_scale = operand_scale;
        TypedCodeAssemblerVariable::construct::<{ PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 }>(
            &raw mut (*this).interpreted_frame_pointer,
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::construct_with_initial_value::<
            { PHI_MACHINE_REPRESENTATION_OF_BYTECODE_ARRAY as u8 },
        >(
            &raw mut (*this).bytecode_array,
            CodeAssembler::parameter_2::<BytecodeArray>(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1251_VALUE.p() }),
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::construct_with_initial_value::<{ PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            &raw mut (*this).bytecode_offset,
            CodeAssembler::unchecked_parameter::<IntPtrT>(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::construct_with_initial_value::<
            { PHI_MACHINE_REPRESENTATION_OF_EXTERNAL_REFERENCE as u8 },
        >(
            &raw mut (*this).dispatch_table,
            CodeAssembler::unchecked_parameter::<ExternalReference>(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptorParameterIndices::DispatchTable as i32,
            ),
            this as *mut CodeAssembler,
        );
        TypedCodeAssemblerVariable::construct_with_initial_value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
            &raw mut (*this).accumulator,
            CodeAssembler::parameter::<Object>(
                this as *mut CodeAssembler,
                InterpreterDispatchDescriptorParameterIndices::Accumulator as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_867_VALUE.p() }),
            ),
            this as *mut CodeAssembler,
        );
        (*this).implicit_register_use = implicit_register_use::NONE;
        (*this).made_call = false;
        (*this).reloaded_frame_ptr = false;
        (*this).bytecode_array_valid = true;
        {
            rt::temp!(t, function_6);
            rt::temp!(t_2, function_6);
            function_6::construct(t.p(), InterpreterAssemblerClosure { this_: this });
            CodeAssembler::register_call_generation_callbacks(this as *mut CodeAssembler, t.live(), {
                function_6::construct(t_2.p(), InterpreterAssemblerClosure_2 { this_: this });
                t_2.live()
            });
        }
        // Save the bytecode offset immediately if bytecode will make a call along
        // the critical path, or it is a return bytecode.
        if Bytecodes::makes_call_along_critical_path(bytecode) || Bytecodes::returns(bytecode) {
            Self::save_bytecode_offset(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerClosure {
    pub this_: *mut InterpreterAssembler,
}

impl InterpreterAssemblerClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { InterpreterAssembler::call_prologue((*this).this_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerClosure_2 {
    pub this_: *mut InterpreterAssembler,
}

impl InterpreterAssemblerClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) { InterpreterAssembler::call_epilogue((*this).this_); }
}

rt::forward!(InterpreterAssemblerClosure as Call_2: call(this: *const Self) = Self::call);
rt::forward!(InterpreterAssemblerClosure_2 as Call_2: call(this: *const Self) = Self::call);

impl InterpreterAssembler {
    pub unsafe fn destroy(this: *mut Self) {
        // If the following check fails the handler does not use the
        // accumulator in the way described in the bytecode definitions in
        // bytecodes.h.
        rt::dcheck!((*this).implicit_register_use == Bytecodes::get_implicit_register_use((*this).bytecode));
        CodeAssembler::unregister_call_generation_callbacks(this as *mut CodeAssembler);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).accumulator);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).dispatch_table);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).bytecode_offset);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).bytecode_array);
        TypedCodeAssemblerVariable::destroy(&raw mut (*this).interpreted_frame_pointer);
        CodeStubAssembler::destroy(this as *mut CodeStubAssembler);
    }

    /// Returns the frame pointer for the interpreted frame of the function being
    /// interpreted.
    pub unsafe fn get_interpreted_frame_pointer(this: *mut Self) -> TNode<RawPtrT> {
        if !CodeAssemblerVariable::is_bound(&raw const (*this).interpreted_frame_pointer.base) {
            TypedCodeAssemblerVariable::assign(
                &raw mut (*this).interpreted_frame_pointer,
                CodeAssembler::load_parent_frame_pointer(this as *mut CodeAssembler),
            );
        } else if Bytecodes::makes_call_along_critical_path((*this).bytecode)
            && (*this).made_call
            && !(*this).reloaded_frame_ptr
        {
            TypedCodeAssemblerVariable::assign(
                &raw mut (*this).interpreted_frame_pointer,
                CodeAssembler::load_parent_frame_pointer(this as *mut CodeAssembler),
            );
            (*this).reloaded_frame_ptr = true;
        }
        TypedCodeAssemblerVariable::value(&raw const (*this).interpreted_frame_pointer)
    }

    /// Returns the offset from the BytecodeArrayPointer of the current bytecode.
    pub unsafe fn bytecode_offset(this: *mut Self) -> TNode<IntPtrT> {
        if Bytecodes::makes_call_along_critical_path((*this).bytecode)
            && (*this).made_call
            && TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).bytecode_offset).to_node_ptr()
                == CodeAssembler::unchecked_parameter::<IntPtrT>(
                    this as *mut CodeAssembler,
                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                )
                .to_node_ptr()
        {
            TypedCodeAssemblerVariable::assign(&raw mut (*this).bytecode_offset, Self::reload_bytecode_offset(this));
        }
        TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(&raw const (*this).bytecode_offset)
    }

    /// Reload the bytecode offset from the interpreter frame.
    pub unsafe fn reload_bytecode_offset(this: *mut Self) -> TNode<IntPtrT> {
        let mut offset = Self::load_and_untag_register(this, Register::bytecode_offset());
        if Self::operand_scale(this) != operand_scale::SINGLE {
            // Add one to the offset such that it points to the actual bytecode rather
            // than the Wide / ExtraWide prefix bytecode.
            offset = CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                offset,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
            );
        }
        offset
    }

    /// Save the bytecode offset to the interpreter frame.
    pub unsafe fn save_bytecode_offset(this: *mut Self) {
        let mut bytecode_offset = Self::bytecode_offset(this);
        if Self::operand_scale(this) != operand_scale::SINGLE {
            // Subtract one from the bytecode_offset such that it points to the Wide /
            // ExtraWide prefix bytecode.
            bytecode_offset = CodeAssembler::int_ptr_sub(
                this as *mut CodeAssembler,
                Self::bytecode_offset(this),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
            );
        }
        let store_offset = Register::bytecode_offset().to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        let base = Self::get_interpreted_frame_pointer(this);
        if smi_values_are32_bits() {
            let mut zero_offset = store_offset.wrapping_add(4);
            let mut payload_offset = store_offset;
            swap_mut(&raw mut zero_offset, &raw mut payload_offset);
            CodeAssembler::store_no_write_barrier_with_value(
                this as *mut CodeAssembler,
                MachineRepresentation::Word32,
                base.to_node_ptr(),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, zero_offset as isize).to_node_ptr(),
                CodeAssembler::int32_constant(this as *mut CodeAssembler, 0).to_node_ptr(),
            );
            CodeAssembler::store_no_write_barrier_with_value(
                this as *mut CodeAssembler,
                MachineRepresentation::Word32,
                base.to_node_ptr(),
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, payload_offset as isize).to_node_ptr(),
                CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, bytecode_offset)
                    .to_node_ptr(),
            );
        } else {
            CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
                this as *mut CodeAssembler,
                base,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, store_offset as isize),
                TNode::from_t_node_smi(CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, bytecode_offset)),
            );
        }
    }

    /// Returns a pointer to the current function's BytecodeArray object.
    pub unsafe fn bytecode_array_tagged_pointer(this: *mut Self) -> TNode<BytecodeArray> {
        // Force a re-load of the bytecode array after every call in case the debugger
        // has been activated.
        if !(*this).bytecode_array_valid {
            TypedCodeAssemblerVariable::assign(
                &raw mut (*this).bytecode_array,
                CodeAssembler::trusted_cast::<BytecodeArray, _>(
                    this as *mut CodeAssembler,
                    Self::load_register_register(this, Register::bytecode_array()),
                    c"from trusted register".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
            );
            (*this).bytecode_array_valid = true;
        }
        TypedCodeAssemblerVariable::value(&raw const (*this).bytecode_array)
    }

    /// Update feedback value embedded in BytecodeArray.
    pub unsafe fn update_embedded_feedback<T: Copy, const N: i32>(
        this: *mut Self,
        feedback: TNode<Smi>,
        feedback_operand_index: i32,
    ) where
        T: EncodeTable + TransitionTable,
    {
        let feedback_index_offset = Self::bytecode_operand_offset(this, feedback_operand_index);
        CodeStubAssembler::update_embedded_feedback::<T, N>(
            this as *mut CodeStubAssembler,
            feedback,
            Self::bytecode_array_tagged_pointer(this),
            feedback_index_offset,
        );
    }

    /// Call runtime function with |args| arguments.
    pub unsafe fn call_runtime_n<T: Copy>(
        this: *mut Self,
        function_id: TNode<Uint32T>,
        context: TNode<Context>,
        args: *const RegListNodePair,
        return_count: i32,
    ) -> TNode<T> {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_runtime(bytecode));
        // Get the function entry from the function id.
        let function_table = CodeAssembler::reinterpret_cast::<RawPtrT>(
            this as *mut CodeAssembler,
            CodeAssembler::external_constant(
                this as *mut CodeAssembler,
                ExternalReference::runtime_function_table_address(CodeAssembler::isolate(this as *const CodeAssembler)),
            )
            .to_node_ptr(),
        );
        let function_offset = CodeAssembler::int32_mul_word32_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(function_id),
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                size_of::<RuntimeFunction>() as i32,
            )),
        );
        let function = CodeAssembler::int_ptr_add_word_t(
            this as *mut CodeAssembler,
            TNode::<WordT>::from_t_node_raw_ptr_t(function_table),
            TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                function_offset,
            )),
        );
        let function_entry = CodeAssembler::load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            this as *mut CodeAssembler,
            function.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                offset_of!(RuntimeFunction, entry) as isize,
            )),
        );
        let centry = Builtins::InterpreterCEntry(return_count);
        CodeAssembler::call_builtin_with_3_args::<T, _, _, _>(
            this as *mut CodeAssembler,
            centry,
            TNode::from_t_node_context(context),
            (*args).reg_count(),
            (*args).base_reg_location(),
            function_entry,
        )
    }

    /// Returns a pointer to first entry in the interpreter dispatch table.
    pub unsafe fn dispatch_table_pointer(this: *mut Self) -> TNode<ExternalReference> {
        if Bytecodes::makes_call_along_critical_path((*this).bytecode)
            && (*this).made_call
            && TypedCodeAssemblerVariable::value(&raw const (*this).dispatch_table).to_node_ptr()
                == CodeAssembler::unchecked_parameter::<ExternalReference>(
                    this as *mut CodeAssembler,
                    InterpreterDispatchDescriptorParameterIndices::DispatchTable as i32,
                )
                .to_node_ptr()
        {
            TypedCodeAssemblerVariable::assign(
                &raw mut (*this).dispatch_table,
                CodeAssembler::external_constant(
                    this as *mut CodeAssembler,
                    ExternalReference::interpreter_dispatch_table_address(CodeAssembler::isolate(
                        this as *const CodeAssembler,
                    )),
                ),
            );
        }
        TypedCodeAssemblerVariable::value(&raw const (*this).dispatch_table)
    }

    /// Returns the accumulator value without checking whether bytecode
    /// uses it. This is intended to be used only in dispatch and in
    /// tracing as these need to bypass accumulator use validity checks.
    pub unsafe fn get_accumulator_unchecked(this: *mut Self) -> TNode<Object> {
        TypedCodeAssemblerVariable::<Object>::value_object(&raw const (*this).accumulator)
    }

    /// Accumulator.
    pub unsafe fn get_accumulator(this: *mut Self) -> TNode<Object> {
        rt::dcheck!(Bytecodes::reads_accumulator((*this).bytecode));
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::READ_ACCUMULATOR);
        Self::get_accumulator_unchecked(this)
    }

    pub unsafe fn set_accumulator(this: *mut Self, value: TNode<Object>) {
        rt::dcheck!(Bytecodes::writes_accumulator((*this).bytecode));
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
        TypedCodeAssemblerVariable::assign(&raw mut (*this).accumulator, value);
    }

    pub unsafe fn clobber_accumulator(this: *mut Self, clobber_value: TNode<Object>) {
        rt::dcheck!(Bytecodes::clobbers_accumulator((*this).bytecode));
        (*this).implicit_register_use =
            bitor((*this).implicit_register_use, implicit_register_use::CLOBBER_ACCUMULATOR);
        TypedCodeAssemblerVariable::assign(&raw mut (*this).accumulator, clobber_value);
    }

    /// Context.
    pub unsafe fn get_context(this: *mut Self) -> TNode<Context> {
        cast!(this as *mut CodeAssembler, Self::load_register_register(this, Register::current_context()), Context)
    }

    pub unsafe fn set_context(this: *mut Self, value: TNode<Context>) {
        Self::store_register(this, TNode::from_t_node_context(value), Register::current_context());
    }

    /// Context at |depth| in the context chain starting at |context|.
    pub unsafe fn get_context_at_depth(
        this: *mut Self,
        context: TNode<Context>,
        depth: TNode<Uint32T>,
    ) -> TNode<Context> {
        rt::object!(
            TypedCodeAssemblerVariable<Context>,
            cur_context = TypedCodeAssemblerVariable::<Context>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_CONTEXT as u8 },
            >(context, this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            cur_depth = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(depth, this as *mut CodeAssembler)
        );
        rt::object!(
            context_found =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            context_search = CodeAssemblerLabel::construct_with_vars(
                this as *mut CodeAssembler,
                initializer_list::of(&[
                    cur_depth as *mut CodeAssemblerVariable,
                    cur_context as *mut CodeAssemblerVariable
                ]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Fast path if the depth is 0.
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::word32_equal_word32_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint32_t(depth),
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(this as *mut CodeAssembler, 0)),
            )),
            context_found,
            context_search,
            BranchHint::None,
        );
        // Loop until the depth is 0.
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, context_search);
        TypedCodeAssemblerVariable::assign(
            cur_depth,
            CodeAssembler::unsigned(
                this as *mut CodeAssembler,
                CodeAssembler::int32_sub_word32_t(
                    this as *mut CodeAssembler,
                    TNode::from_t_node_uint32_t(TypedCodeAssemblerVariable::value(cur_depth)),
                    TNode::from_t_node_int32_t(CodeAssembler::int32_constant(this as *mut CodeAssembler, 1)),
                ),
            ),
        );
        TypedCodeAssemblerVariable::assign(
            cur_context,
            cast!(
                this as *mut CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TypedCodeAssemblerVariable::value(cur_context),
                    ContextField::PREVIOUS_INDEX as i32
                ),
                Context
            ),
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::word32_equal_word32_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint32_t(TypedCodeAssemblerVariable::value(cur_depth)),
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(this as *mut CodeAssembler, 0)),
            )),
            context_found,
            context_search,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, context_found);
        TypedCodeAssemblerVariable::value(cur_context)
    }

    pub unsafe fn register_location(this: *mut Self, reg_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_add_word_t(
                this as *mut CodeAssembler,
                TNode::<WordT>::from_t_node_raw_ptr_t(Self::get_interpreted_frame_pointer(this)),
                TNode::from_t_node_int_ptr_t(Self::register_frame_offset(this, reg_index)),
            ),
        )
    }

    /// Operations on registers.
    pub unsafe fn register_location_register(this: *mut Self, reg: Register) -> TNode<IntPtrT> {
        Self::register_location(
            this,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, reg.to_operand() as isize),
        )
    }

    /// Returns the offset of register |index| relative to RegisterFilePointer().
    pub unsafe fn register_frame_offset(this: *mut Self, index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeStubAssembler::times_system_pointer_size(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn load_register(this: *mut Self, reg_index: TNode<IntPtrT>) -> TNode<Object> {
        CodeAssembler::load_full_tagged_with_offset(
            this as *mut CodeAssembler,
            Self::get_interpreted_frame_pointer(this).to_node_ptr(),
            Self::register_frame_offset(this, reg_index),
        )
    }

    /// Loads from and stores to the interpreter register file.
    pub unsafe fn load_register_register(this: *mut Self, reg: Register) -> TNode<Object> {
        CodeAssembler::load_full_tagged_with_offset(
            this as *mut CodeAssembler,
            Self::get_interpreted_frame_pointer(this).to_node_ptr(),
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE) as isize,
            ),
        )
    }

    pub unsafe fn load_and_untag_register(this: *mut Self, reg: Register) -> TNode<IntPtrT> {
        let base = Self::get_interpreted_frame_pointer(this);
        let mut index = reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        if smi_values_are32_bits() {
            index = index.wrapping_add(4);
            CodeAssembler::change_int32_to_int_ptr(
                this as *mut CodeAssembler,
                TNode::from_t_node_int32_t(CodeAssembler::load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
                    this as *mut CodeAssembler,
                    base.to_node_ptr(),
                    TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        this as *mut CodeAssembler,
                        index as isize,
                    )),
                )),
            )
        } else {
            CodeStubAssembler::smi_to_int_ptr(
                this as *mut CodeStubAssembler,
                cast!(
                    this as *mut CodeAssembler,
                    CodeAssembler::load_full_tagged_with_offset(
                        this as *mut CodeAssembler,
                        base.to_node_ptr(),
                        CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, index as isize)
                    ),
                    Smi
                ),
            )
        }
    }

    pub unsafe fn load_register_at_operand_index(this: *mut Self, operand_index: i32) -> TNode<Object> {
        Self::load_register(this, Self::bytecode_operand_reg(this, operand_index))
    }

    pub unsafe fn load_register_pair_at_operand_index(
        this: *mut Self,
        operand_index: i32,
    ) -> pair<TNode<Object>, TNode<Object>> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::RegPair));
        let first_reg_index = Self::bytecode_operand_reg(this, operand_index);
        let second_reg_index = Self::next_register(this, first_reg_index);
        make_pair(Self::load_register(this, first_reg_index), Self::load_register(this, second_reg_index))
    }

    pub unsafe fn get_register_list_at_operand_index(this: *mut Self, operand_index: i32) -> RegListNodePair {
        rt::dcheck!(Bytecodes::is_register_list_operand_type(Bytecodes::get_operand_type(
            (*this).bytecode,
            operand_index
        )));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type((*this).bytecode, operand_index.wrapping_add(1)),
            OperandType::RegCount
        ));
        let base_reg = Self::register_location(this, Self::bytecode_operand_reg(this, operand_index));
        let reg_count = Self::bytecode_operand_count(this, operand_index.wrapping_add(1));
        RegListNodePair::new(base_reg, TNode::from_t_node_uint32_t(reg_count))
    }

    pub unsafe fn load_register_from_register_list(
        this: *mut Self,
        reg_list: *const RegListNodePair,
        index: i32,
    ) -> TNode<Object> {
        let location = Self::register_location_in_register_list(this, reg_list, index);
        CodeAssembler::load_full_tagged(this as *mut CodeAssembler, location.to_node_ptr())
    }

    pub unsafe fn store_register_from_register_list(
        this: *mut Self,
        value: TNode<Object>,
        reg_list: *const RegListNodePair,
        index: TNode<IntPtrT>,
    ) {
        let location = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_sub(
                this as *mut CodeAssembler,
                (*reg_list).base_reg_location(),
                Self::register_frame_offset(this, index),
            )),
        );
        CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
            this as *mut CodeAssembler,
            CodeAssembler::reinterpret_cast::<RawPtrT>(this as *mut CodeAssembler, location.to_node_ptr()),
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            value,
        );
    }

    pub unsafe fn register_location_in_register_list(
        this: *mut Self,
        reg_list: *const RegListNodePair,
        index: i32,
    ) -> TNode<IntPtrT> {
        let offset = Self::register_frame_offset(
            this,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, index as isize),
        );
        // Register indexes are negative, so subtract index from base location to get
        // location.
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_sub(
                this as *mut CodeAssembler,
                (*reg_list).base_reg_location(),
                offset,
            )),
        )
    }

    pub unsafe fn store_register(this: *mut Self, value: TNode<Object>, reg: Register) {
        CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
            this as *mut CodeAssembler,
            Self::get_interpreted_frame_pointer(this),
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE) as isize,
            ),
            value,
        );
    }

    pub unsafe fn store_register_int_ptr_t(this: *mut Self, value: TNode<Object>, reg_index: TNode<IntPtrT>) {
        CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
            this as *mut CodeAssembler,
            Self::get_interpreted_frame_pointer(this),
            Self::register_frame_offset(this, reg_index),
            value,
        );
    }

    pub unsafe fn store_register_for_short_star(this: *mut Self, value: TNode<Object>, opcode: TNode<WordT>) {
        rt::dcheck!(Bytecodes::is_short_star((*this).bytecode));
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_SHORT_STAR);
        // Compute the constant that we can add to a Bytecode value to map the range
        // [Bytecode::Star15, Bytecode::Star0] to the range
        // [Register(15).to_operand(), Register(0).to_operand()].
        let short_star_to_operand: i32 = -222;
        // Make sure the values count in the right direction.
        let offset = CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            Self::register_frame_offset(this, CodeAssembler::signed_word_t(this as *mut CodeAssembler, opcode)),
            CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                (short_star_to_operand * SYSTEM_POINTER_SIZE) as isize,
            ),
        );
        CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
            this as *mut CodeAssembler,
            Self::get_interpreted_frame_pointer(this),
            offset,
            value,
        );
    }

    pub unsafe fn store_register_at_operand_index(this: *mut Self, value: TNode<Object>, operand_index: i32) {
        Self::store_register_int_ptr_t(this, value, Self::bytecode_operand_reg(this, operand_index));
    }

    pub unsafe fn store_register_pair_at_operand_index(
        this: *mut Self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        operand_index: i32,
    ) {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::RegOutPair));
        let first_reg_index = Self::bytecode_operand_reg(this, operand_index);
        Self::store_register_int_ptr_t(this, value1, first_reg_index);
        let second_reg_index = Self::next_register(this, first_reg_index);
        Self::store_register_int_ptr_t(this, value2, second_reg_index);
    }

    pub unsafe fn store_register_triple_at_operand_index(
        this: *mut Self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        value3: TNode<Object>,
        operand_index: i32,
    ) {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::RegOutTriple));
        let first_reg_index = Self::bytecode_operand_reg(this, operand_index);
        Self::store_register_int_ptr_t(this, value1, first_reg_index);
        let second_reg_index = Self::next_register(this, first_reg_index);
        Self::store_register_int_ptr_t(this, value2, second_reg_index);
        let third_reg_index = Self::next_register(this, second_reg_index);
        Self::store_register_int_ptr_t(this, value3, third_reg_index);
    }

    pub unsafe fn next_register(this: *mut Self, reg_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // Register indexes are negative, so the next index is minus one.
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                reg_index,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, -1),
            )),
        )
    }

    /// Returns the offset of an operand relative to the current bytecode offset.
    pub unsafe fn operand_offset(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_constant(
            this as *mut CodeAssembler,
            Bytecodes::get_operand_offset((*this).bytecode, operand_index, Self::operand_scale(this)) as isize,
        )
    }

    /// Returns zero- or sign-extended to word32 value of the operand.
    pub unsafe fn bytecode_operand_unsigned_byte(this: *mut Self, operand_index: i32) -> TNode<Uint8T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands((*this).bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this)),
            OperandSize::Byte
        ));
        let operand_offset = Self::operand_offset(this, operand_index);
        CodeAssembler::load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
            this as *mut CodeAssembler,
            Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                Self::bytecode_offset(this),
                operand_offset,
            )),
        )
    }

    pub unsafe fn bytecode_operand_signed_byte(this: *mut Self, operand_index: i32) -> TNode<Int8T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands((*this).bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this)),
            OperandSize::Byte
        ));
        let operand_offset = Self::operand_offset(this, operand_index);
        CodeAssembler::load_with_offset::<Int8T, MachineTypeOf<Int8T>>(
            this as *mut CodeAssembler,
            Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
            TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                Self::bytecode_offset(this),
                operand_offset,
            )),
        )
    }

    /// Returns a value built from an sequence of bytes in the bytecode
    /// array starting at |relative_offset| from the current bytecode.
    /// The |result_type| determines the size and signedness.  of the
    /// value read. This method should only be used on architectures that
    /// do not support unaligned memory accesses.
    pub unsafe fn bytecode_operand_read_unaligned(
        this: *mut Self,
        relative_offset: i32,
        result_type: MachineType,
    ) -> TNode<Word32T> {
        rt::dcheck!(!Self::target_supports_unaligned_access());
        let mut count: i32 = match result_type.representation() {
            MachineRepresentation::Word16 => 2,
            MachineRepresentation::Word32 => 4,
            _ => unreachable!(),
        };
        let msb_type: MachineType = if result_type.IsSigned() { MachineType::Int8() } else { MachineType::Uint8() };
        let step: i32 = -1;
        let msb_offset = count.wrapping_sub(1);
        // Read the most signicant bytecode into bytes[0] and then in order
        // down to least significant in bytes[count - 1].
        rt::dcheck!(count <= MAX_COUNT);
        let mut bytes = rt::room!([TNode<Word32T>; MAX_COUNT as usize]);
        rt::construct_array(&raw mut bytes as *mut TNode<Word32T>, rt::len(&raw const bytes), |e_1| {
            *e_1 = TNode::<Word32T>::new()
        });
        for i in 0..count {
            let machine_type: MachineType = if i == 0 { msb_type } else { MachineType::Uint8() };
            let offset = CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                relative_offset.wrapping_add(msb_offset).wrapping_add(i * step) as isize,
            );
            let array_offset =
                CodeAssembler::int_ptr_add(this as *mut CodeAssembler, Self::bytecode_offset(this), offset);
            *(&raw mut bytes as *mut TNode<Word32T>).offset(i as isize) = CodeAssembler::unchecked_cast::<Word32T>(
                this as *mut CodeAssembler,
                CodeAssembler::load_machine_type_with_offset(
                    this as *mut CodeAssembler,
                    machine_type,
                    Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
                    array_offset.to_node_ptr(),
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
            let shift = CodeAssembler::int32_constant(this as *mut CodeAssembler, i.wrapping_mul(BITS_PER_BYTE));
            let value = CodeAssembler::word32_shl_word32_t(
                this as *mut CodeAssembler,
                *(&raw mut bytes as *mut TNode<Word32T>).offset(count as isize),
                TNode::from_t_node_int32_t(shift),
            );
            result = CodeAssembler::word32_or_word32_t(this as *mut CodeAssembler, value, result);
            i = i.wrapping_add(1);
        }
        result
    }
}

pub const MAX_COUNT: i32 = 4;

impl InterpreterAssembler {
    pub unsafe fn bytecode_operand_unsigned_short(this: *mut Self, operand_index: i32) -> TNode<Uint16T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands((*this).bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this)),
            OperandSize::Short
        ));
        let operand_offset = Bytecodes::get_operand_offset((*this).bytecode, operand_index, Self::operand_scale(this));
        if Self::target_supports_unaligned_access() {
            CodeAssembler::load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                this as *mut CodeAssembler,
                Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    Self::bytecode_offset(this),
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::unchecked_cast_t_node::<Uint16T, _>(
                this as *mut CodeAssembler,
                Self::bytecode_operand_read_unaligned(this, operand_offset, MachineType::Uint16()),
            )
        }
    }

    pub unsafe fn bytecode_operand_signed_short(this: *mut Self, operand_index: i32) -> TNode<Int16T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands((*this).bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this)),
            OperandSize::Short
        ));
        let operand_offset = Bytecodes::get_operand_offset((*this).bytecode, operand_index, Self::operand_scale(this));
        if Self::target_supports_unaligned_access() {
            CodeAssembler::load_with_offset::<Int16T, MachineTypeOf<Int16T>>(
                this as *mut CodeAssembler,
                Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    Self::bytecode_offset(this),
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::unchecked_cast_t_node::<Int16T, _>(
                this as *mut CodeAssembler,
                Self::bytecode_operand_read_unaligned(this, operand_offset, MachineType::Int16()),
            )
        }
    }

    pub unsafe fn bytecode_operand_unsigned_quad(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands((*this).bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this)),
            OperandSize::Quad
        ));
        let operand_offset = Bytecodes::get_operand_offset((*this).bytecode, operand_index, Self::operand_scale(this));
        if Self::target_supports_unaligned_access() {
            CodeAssembler::load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                this as *mut CodeAssembler,
                Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    Self::bytecode_offset(this),
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::unchecked_cast_t_node::<Uint32T, _>(
                this as *mut CodeAssembler,
                Self::bytecode_operand_read_unaligned(this, operand_offset, MachineType::Uint32()),
            )
        }
    }

    pub unsafe fn bytecode_operand_signed_quad(this: *mut Self, operand_index: i32) -> TNode<Int32T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands((*this).bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this)),
            OperandSize::Quad
        ));
        let operand_offset = Bytecodes::get_operand_offset((*this).bytecode, operand_index, Self::operand_scale(this));
        if Self::target_supports_unaligned_access() {
            CodeAssembler::load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
                this as *mut CodeAssembler,
                Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    Self::bytecode_offset(this),
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, operand_offset as isize),
                )),
            )
        } else {
            CodeAssembler::unchecked_cast_t_node::<Int32T, _>(
                this as *mut CodeAssembler,
                Self::bytecode_operand_read_unaligned(this, operand_offset, MachineType::Int32()),
            )
        }
    }

    /// Returns zero- or sign-extended to word32 value of the operand of
    /// given size.
    pub unsafe fn bytecode_signed_operand(
        this: *mut Self,
        operand_index: i32,
        operand_size: OperandSize,
    ) -> TNode<Int32T> {
        rt::dcheck!(!Bytecodes::is_unsigned_operand_type(Bytecodes::get_operand_type((*this).bytecode, operand_index)));
        match operand_size {
            OperandSize::Byte => {
                TNode::<Int32T>::from_t_node_int8_t(Self::bytecode_operand_signed_byte(this, operand_index))
            }
            OperandSize::Short => {
                TNode::<Int32T>::from_t_node_int16_t(Self::bytecode_operand_signed_short(this, operand_index))
            }
            OperandSize::Quad => Self::bytecode_operand_signed_quad(this, operand_index),
            OperandSize::None => unreachable!(),
        }
    }

    pub unsafe fn bytecode_unsigned_operand(
        this: *mut Self,
        operand_index: i32,
        operand_size: OperandSize,
    ) -> TNode<Uint32T> {
        rt::dcheck!(Bytecodes::is_unsigned_operand_type(Bytecodes::get_operand_type((*this).bytecode, operand_index)));
        match operand_size {
            OperandSize::Byte => {
                TNode::<Uint32T>::from_t_node_uint8_t(Self::bytecode_operand_unsigned_byte(this, operand_index))
            }
            OperandSize::Short => {
                TNode::<Uint32T>::from_t_node_uint16_t(Self::bytecode_operand_unsigned_short(this, operand_index))
            }
            OperandSize::Quad => Self::bytecode_operand_unsigned_quad(this, operand_index),
            OperandSize::None => unreachable!(),
        }
    }

    /// Returns the 32-bit unsigned count immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_count(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::RegCount));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned flag for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_flag8(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::Flag8));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        rt::dcheck!(matches!(operand_size, OperandSize::Byte));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned 2-byte flag for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_flag16(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::Flag16));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        rt::dcheck!(matches!(operand_size, OperandSize::Short));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_u_imm(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::UImm));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the word-size unsigned immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_u_imm_word(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(Self::bytecode_operand_u_imm(this, operand_index)),
        )
    }

    /// Returns the unsigned smi immediate for bytecode operand |operand_index| in
    /// the current bytecode.
    pub unsafe fn bytecode_operand_u_imm_smi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::smi_from_uint32(
            this as *mut CodeStubAssembler,
            Self::bytecode_operand_u_imm(this, operand_index),
        )
    }

    /// Returns the 32-bit signed immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_imm(this: *mut Self, operand_index: i32) -> TNode<Int32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::Imm));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        Self::bytecode_signed_operand(this, operand_index, operand_size)
    }

    /// Returns the word-size signed immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_imm_int_ptr(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeAssembler::change_int32_to_int_ptr(
            this as *mut CodeAssembler,
            TNode::from_t_node_int32_t(Self::bytecode_operand_imm(this, operand_index)),
        )
    }

    /// Returns the smi immediate for bytecode operand |operand_index| in the
    /// current bytecode.
    pub unsafe fn bytecode_operand_imm_smi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::smi_from_int32(
            this as *mut CodeStubAssembler,
            Self::bytecode_operand_imm(this, operand_index),
        )
    }

    /// Returns the word zero-extended index immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_constant_pool_index(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type((*this).bytecode, operand_index),
            OperandType::ConstantPoolIndex
        ));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(Self::bytecode_unsigned_operand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn bytecode_operand_feedback_slot(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::FeedbackSlot));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(Self::bytecode_unsigned_operand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn bytecode_operand_context_slot(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::ContextSlot));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(Self::bytecode_unsigned_operand(this, operand_index, operand_size)),
        )
    }

    pub unsafe fn bytecode_operand_coverage_slot(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::CoverageSlot));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(Self::bytecode_unsigned_operand(this, operand_index, operand_size)),
        )
    }

    /// Returns the smi index immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_constant_pool_index_smi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_constant_pool_index(this, operand_index)),
            ),
        )
    }

    pub unsafe fn bytecode_operand_feedback_slot_smi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_feedback_slot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn bytecode_operand_context_slot_smi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_context_slot(this, operand_index)),
            ),
        )
    }

    pub unsafe fn bytecode_operand_coverage_slot_smi(this: *mut Self, operand_index: i32) -> TNode<Smi> {
        CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::signed_word_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_coverage_slot(this, operand_index)),
            ),
        )
    }

    /// Returns the TaggedIndex immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_constant_pool_index_tagged_index(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode<TaggedIndex> {
        let index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_constant_pool_index(this, operand_index)),
        );
        CodeStubAssembler::int_ptr_to_tagged_index(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn bytecode_operand_feedback_slot_tagged_index(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode<TaggedIndex> {
        let index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_feedback_slot(this, operand_index)),
        );
        CodeStubAssembler::int_ptr_to_tagged_index(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn bytecode_operand_context_slot_tagged_index(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode<TaggedIndex> {
        let index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_context_slot(this, operand_index)),
        );
        CodeStubAssembler::int_ptr_to_tagged_index(this as *mut CodeStubAssembler, index)
    }

    pub unsafe fn bytecode_operand_coverage_slot_tagged_index(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode<TaggedIndex> {
        let index = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_coverage_slot(this, operand_index)),
        );
        CodeStubAssembler::int_ptr_to_tagged_index(this as *mut CodeStubAssembler, index)
    }

    /// Returns the 32-bit unsigned abort reason immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_abort_reason(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::AbortReason));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned 2-byte embedded feedback for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_embedded_feedback(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type((*this).bytecode, operand_index),
            OperandType::EmbeddedFeedback
        ));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        rt::dcheck!(matches!(operand_size, OperandSize::Byte));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the word-size sign-extended register index for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_reg(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        rt::dcheck!(Bytecodes::is_register_operand_type(Bytecodes::get_operand_type((*this).bytecode, operand_index)));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        CodeAssembler::change_int32_to_int_ptr(
            this as *mut CodeAssembler,
            TNode::from_t_node_int32_t(Self::bytecode_signed_operand(this, operand_index, operand_size)),
        )
    }

    /// Returns the 32-bit unsigned runtime id immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_runtime_id(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::RuntimeId));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        rt::dcheck!(matches!(operand_size, OperandSize::Short));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the word zero-extended native context index immediate for bytecode
    /// operand |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_native_context_index(this: *mut Self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type((*this).bytecode, operand_index),
            OperandType::NativeContextIndex
        ));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint32_t(Self::bytecode_unsigned_operand(this, operand_index, operand_size)),
        )
    }

    /// Returns the 32-bit unsigned intrinsic id immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_intrinsic_id(this: *mut Self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type((*this).bytecode, operand_index), OperandType::IntrinsicId));
        let operand_size = Bytecodes::get_operand_size((*this).bytecode, operand_index, Self::operand_scale(this));
        rt::dcheck!(matches!(operand_size, OperandSize::Byte));
        Self::bytecode_unsigned_operand(this, operand_index, operand_size)
    }

    /// Returns the word-size signed bytecode offset of the operand at
    /// |operand_index|.
    pub unsafe fn bytecode_operand_offset(this: *mut Self, operand_index: i32) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            Self::bytecode_offset(this),
            Self::operand_offset(this, operand_index),
        )
    }

    /// Load constant at |index| in the constant pool.
    pub unsafe fn load_constant_pool_entry(this: *mut Self, index: TNode<WordT>) -> TNode<Object> {
        let constant_pool = CodeStubAssembler::load_protected_pointer_field::<TrustedFixedArray>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_bytecode_array(Self::bytecode_array_tagged_pointer(this)),
            offset_of!(BytecodeArray, constant_pool) as i32,
        );
        cast!(
            this as *mut CodeAssembler,
            CodeStubAssembler::load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
                this as *mut CodeStubAssembler,
                constant_pool,
                TrustedFixedArray::offset_of_data_start(),
                CodeAssembler::unchecked_cast_t_node::<IntPtrT, _>(this as *mut CodeAssembler, index),
                0
            ),
            Object
        )
    }

    /// Load and untag constant at |index| in the constant pool.
    pub unsafe fn load_and_untag_constant_pool_entry(this: *mut Self, index: TNode<WordT>) -> TNode<IntPtrT> {
        CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            cast!(this as *mut CodeAssembler, Self::load_constant_pool_entry(this, index), Smi),
        )
    }

    /// Load constant at the index specified in operand |operand_index| from the
    /// constant pool.
    pub unsafe fn load_constant_pool_entry_at_operand_index(this: *mut Self, operand_index: i32) -> TNode<Object> {
        let index = Self::bytecode_operand_constant_pool_index(this, operand_index);
        Self::load_constant_pool_entry(this, TNode::from_t_node_uint_ptr_t(index))
    }

    /// Load and untag constant at the index specified in operand |operand_index|
    /// from the constant pool.
    pub unsafe fn load_and_untag_constant_pool_entry_at_operand_index(
        this: *mut Self,
        operand_index: i32,
    ) -> TNode<IntPtrT> {
        CodeStubAssembler::smi_untag(
            this as *mut CodeStubAssembler,
            cast!(
                this as *mut CodeAssembler,
                Self::load_constant_pool_entry_at_operand_index(this, operand_index),
                Smi
            ),
        )
    }

    pub unsafe fn load_function_closure(this: *mut Self) -> TNode<JSFunction> {
        cast!(this as *mut CodeAssembler, Self::load_register_register(this, Register::function_closure()), JSFunction)
    }

    /// Load the FeedbackVector for the current function. The returned node could
    /// be undefined.
    pub unsafe fn load_feedback_vector(this: *mut Self) -> TNode<Union<FeedbackVector, Undefined>> {
        cast!(this as *mut CodeAssembler, Self::load_register_register(this, Register::feedback_vector()), Union<FeedbackVector, Undefined>)
    }

    /// Saves and restores interpreter bytecode offset to the interpreter stack
    /// frame when performing a call.
    pub unsafe fn call_prologue(this: *mut Self) {
        if !Bytecodes::makes_call_along_critical_path((*this).bytecode) {
            // Bytecodes that make a call along the critical path save the bytecode
            // offset in the bytecode handler's prologue. For other bytecodes, if
            // there are multiple calls in the bytecode handler, you need to spill
            // before each of them, unless save_bytecode_offset has explicitly been called
            // in a path that dominates _all_ of those calls (which we don't track).
            Self::save_bytecode_offset(this);
        }
        (*this).bytecode_array_valid = false;
        (*this).made_call = true;
    }

    pub unsafe fn call_epilogue(this: *mut Self) {}

    /// Call JSFunction or Callable |function| with |args| arguments, possibly
    /// including the receiver depending on |receiver_mode|. After the call returns
    /// directly dispatches to the next bytecode.
    pub unsafe fn call_js_and_dispatch(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        args: *const RegListNodePair,
        receiver_mode: ConvertReceiverMode,
    ) {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path((*this).bytecode));
        rt::dcheck!(
            Bytecodes::is_call_or_construct((*this).bytecode) || matches!((*this).bytecode, Bytecode::InvokeIntrinsic)
        );
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let mut args_count = (*args).reg_count();
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // Add receiver. It is not included in args as it is implicit.
            args_count = CodeAssembler::int32_add_word32_t(
                this as *mut CodeAssembler,
                args_count,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    kJSArgcReceiverSlots,
                )),
            );
        }
        let builtin = Builtins::InterpreterPushArgsThenCall(receiver_mode, InterpreterPushArgsMode::Other);
        CodeAssembler::tail_call_builtin_then_bytecode_dispatch(
            this as *mut CodeAssembler,
            builtin,
            context.to_node_ptr(),
            args_count,
            (*args).base_reg_location(),
            function,
        );
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    /// Call JSFunction or Callable |function| with |arg_count| arguments (not
    /// including receiver) passed as |args|, possibly including the receiver
    /// depending on |receiver_mode|. After the call returns directly dispatches to
    /// the next bytecode.
    pub unsafe fn call_js_and_dispatch_word32_t(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
    ) {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_or_construct(bytecode) || bytecode == Bytecode::InvokeIntrinsic);
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::js_parameter_count(this as *mut CodeStubAssembler, arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
            );
        } else {
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch_word32_t(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    pub unsafe fn call_js_and_dispatch_word32_t_with_3_args(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
        args: TNode<Object>,
        args_2: TNode<Object>,
        args_3: TNode<Object>,
    ) {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_or_construct(bytecode) || bytecode == Bytecode::InvokeIntrinsic);
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::js_parameter_count(this as *mut CodeStubAssembler, arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch_object(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
                args,
                args_2,
                args_3,
            );
        } else {
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch_builtin(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                args,
                args_2,
                args_3,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    pub unsafe fn call_js_and_dispatch_word32_t_with_2_args(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
        args: TNode<Object>,
        args_2: TNode<Object>,
    ) {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_or_construct(bytecode) || bytecode == Bytecode::InvokeIntrinsic);
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::js_parameter_count(this as *mut CodeStubAssembler, arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch_builtin(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
                args,
                args_2,
            );
        } else {
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch_node(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                args,
                args_2,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    pub unsafe fn call_js_and_dispatch_word32_t_with_arg(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
        args: TNode<Object>,
    ) {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_or_construct(bytecode) || bytecode == Bytecode::InvokeIntrinsic);
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let builtin = Builtins::Call(receiver_mode);
        arg_count = CodeStubAssembler::js_parameter_count(this as *mut CodeStubAssembler, arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch_node(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
                args,
            );
        } else {
            CodeAssembler::tail_call_builtin_then_bytecode_dispatch(
                this as *mut CodeAssembler,
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                args,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    /// Call JSFunction or Callable |function| with |args|
    /// arguments (not including receiver), and the final argument being spread.
    /// After the call returns directly dispatches to the next bytecode.
    pub unsafe fn call_js_with_spread_and_dispatch(
        this: *mut Self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        args: *const RegListNodePair,
        slot_id: TNode<UintPtrT>,
    ) {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path((*this).bytecode));
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), ConvertReceiverMode::kAny);
        let maybe_feedback_vector = Self::load_feedback_vector(this);
        rt::object!(
            function_2<TNode<JSAny>>,
            receiver = function_2::<TNode<JSAny>>::construct::<CallJSWithSpreadAndDispatchClosure>(
                CallJSWithSpreadAndDispatchClosure { this_: this }
            )
        );
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            function,
            &mut rt::scoped(function_2::new_copy(receiver)).0,
            context,
            maybe_feedback_vector,
            slot_id,
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"call using CallWithSpread builtin".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_608_VALUE.p() }),
            ),
        );
        let builtin =
            Builtins::InterpreterPushArgsThenCall(ConvertReceiverMode::Any, InterpreterPushArgsMode::WithFinalSpread);
        let args_count = (*args).reg_count();
        CodeAssembler::tail_call_builtin_then_bytecode_dispatch(
            this as *mut CodeAssembler,
            builtin,
            context.to_node_ptr(),
            args_count,
            (*args).base_reg_location(),
            function,
        );
        // TailCallStubThenDispatch updates accumulator with result.
        (*this).implicit_register_use = bitor((*this).implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallJSWithSpreadAndDispatchClosure {
    pub this_: *mut InterpreterAssembler,
}

impl CallJSWithSpreadAndDispatchClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> {
        cast!(this, InterpreterAssembler::load_register_at_operand_index((*this).this_, 1))
    }
}

rt::forward!(CallJSWithSpreadAndDispatchClosure as Call<CodeAssemblerCheckedNode<Object, true>, 0>: call(this: *const Self) -> CodeAssemblerCheckedNode<Object, true> = Self::call);

impl InterpreterAssembler {
    /// Call constructor |target| with |args| arguments (not including receiver).
    /// The |new_target| is the same as the |target| for the new keyword, but
    /// differs for the super keyword.
    pub unsafe fn construct_js_any(
        this: *mut Self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        args: *const RegListNodePair,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: TNode<Union<FeedbackVector, Undefined>>,
    ) -> TNode<Object> {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path((*this).bytecode));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            var_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            return_result =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            try_fast_construct =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            construct_generic =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            construct_array = CodeAssemblerLabel::construct_with_merged_variable(
                this as *mut CodeAssembler,
                var_site as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let args_count = CodeStubAssembler::js_parameter_count(this as *mut CodeStubAssembler, (*args).reg_count());
        // TODO(42200059): Propagate TaggedIndex usage.
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            context,
            target,
            new_target,
            maybe_feedback_vector,
            CodeStubAssembler::int_ptr_to_tagged_index(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed_word_t(this as *mut CodeAssembler, TNode::from_t_node_uint_ptr_t(slot_id)),
            ),
            UpdateFeedbackMode::OptionalFeedback,
            try_fast_construct,
            construct_array,
            var_site,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, try_fast_construct);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"call using FastConstruct builtin".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1117_VALUE.p() }),
            ),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_js_any(target),
            )),
            construct_generic,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeStubAssembler::is_js_function(
                this as *mut CodeStubAssembler,
                cast!(this as *mut CodeAssembler, target, HeapObject),
            )),
            construct_generic,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::assign(
            var_result,
            CodeAssembler::call_builtin_with_5_args::<Object, _, _, _, _, _>(
                this as *mut CodeAssembler,
                builtin::InterpreterPushArgsThenFastConstructFunction,
                TNode::from_t_node_context(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, return_result);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, construct_generic);
        // TODO(bmeurer): Remove the generic type_info parameter from the Construct.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"call using Construct builtin".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1004_VALUE.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(InterpreterPushArgsMode::Other);
        TypedCodeAssemblerVariable::assign(
            var_result,
            CodeAssembler::call_builtin_with_5_args::<Object, _, _, _, _, _>(
                this as *mut CodeAssembler,
                builtin,
                TNode::from_t_node_context(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, return_result);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, construct_array);
        // TODO(bmeurer): Introduce a dedicated builtin to deal with the Array
        // constructor feedback collection inside of Ignition.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"call using ConstructArray builtin".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1725_VALUE.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(InterpreterPushArgsMode::ArrayFunction);
        TypedCodeAssemblerVariable::assign(
            var_result,
            CodeAssembler::call_builtin_with_5_args::<Object, _, _, _, _, _>(
                this as *mut CodeAssembler,
                builtin,
                TNode::from_t_node_context(context),
                args_count,
                (*args).base_reg_location(),
                target,
                new_target,
                TypedCodeAssemblerVariable::value(var_site),
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, return_result);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, return_result);
        TypedCodeAssemblerVariable::<Object>::value_object(var_result)
    }

    /// Call constructor |target| with |args| arguments (not including
    /// receiver). The last argument is always a spread. The |new_target| is the
    /// same as the |target| for the new keyword, but differs for the super
    /// keyword.
    pub unsafe fn construct_with_spread(
        this: *mut Self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        args: *const RegListNodePair,
        slot_id: TNode<UintPtrT>,
    ) -> TNode<Object> {
        // TODO(bmeurer): Unify this with the Construct bytecode feedback
        // above once we have a way to pass the AllocationSite to the Array
        // constructor _and_ spread the last argument at the same time.
        rt::dcheck!(Bytecodes::makes_call_along_critical_path((*this).bytecode));
        // TODO(syg): Is the feedback collection logic here the same as
        // CollectConstructFeedback?
        rt::object!(
            extra_checks = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            construct = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let maybe_feedback_vector =
            TNode::<HeapObject>::from_t_node_feedback_vector_union(Self::load_feedback_vector(this));
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_heap_object(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1715_VALUE.p() }),
            )),
            construct,
            GotoHint::None,
        );
        let feedback_vector = cast!(this as *mut CodeAssembler, maybe_feedback_vector, FeedbackVector);
        // Increment the call count.
        CodeStubAssembler::increment_call_count(this as *mut CodeStubAssembler, feedback_vector, slot_id);
        // Check if we have monomorphic {new_target} feedback already.
        let feedback = cast!(
            this as *mut CodeAssembler,
            CodeStubAssembler::load_feedback_vector_slot(this as *mut CodeStubAssembler, feedback_vector, slot_id, 0),
            HeapObjectReference
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeStubAssembler::is_weak_reference_to_object(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_js_any(new_target),
            )),
            construct,
            extra_checks,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, extra_checks);
        {
            rt::object!(
                check_initialized =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                initialize =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                mark_megamorphic =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            // Check if it is a megamorphic {new_target}.
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"check if megamorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_282_VALUE.p() }),
                ),
            );
            let is_megamorphic = CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_symbol(CodeAssembler::heap_constant_no_hole(
                    this as *mut CodeAssembler,
                    FeedbackVector::megamorphic_sentinel(CodeAssembler::isolate(this as *const CodeAssembler)),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1015_VALUE.p() }),
            );
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(is_megamorphic),
                construct,
                GotoHint::None,
            );
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"check if weak reference".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_895_VALUE.p() }),
                ),
            );
            CodeAssembler::goto_if_not(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeStubAssembler::is_weak_or_cleared_heap_object_reference(
                    this as *mut CodeStubAssembler,
                    feedback,
                )),
                check_initialized,
                GotoHint::None,
            );
            // If the weak reference is cleared, we have a new chance to become
            // monomorphic.
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"check if weak reference is cleared".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_595_VALUE.p() }),
                ),
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeStubAssembler::is_cleared(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_heap_object_reference(feedback),
                )),
                initialize,
                mark_megamorphic,
                BranchHint::None,
            );
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, check_initialized);
            // Check if it is uninitialized.
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"check if uninitialized".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_552_VALUE.p() }),
                ),
            );
            let is_uninitialized = CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_symbol_read_only(CodeStubAssembler::uninitialized_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_231_VALUE.p() }),
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::from_t_node(is_uninitialized),
                initialize,
                mark_megamorphic,
                BranchHint::None,
            );
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, initialize);
            {
                CodeAssembler::comment_message_with_source_location(
                    this as *mut CodeAssembler,
                    MessageWithSourceLocation::new(
                        c"check if function in same native context".as_ptr(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_524_VALUE.p() }),
                    ),
                );
                CodeAssembler::goto_if(
                    this as *mut CodeAssembler,
                    TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                        this as *mut CodeStubAssembler,
                        TNode::from_t_node_js_any(new_target),
                    )),
                    mark_megamorphic,
                    GotoHint::None,
                );
                // Check if the {new_target} is a JSFunction or JSBoundFunction
                // in the current native context.
                rt::object!(
                    TypedCodeAssemblerVariable<HeapObject>,
                    var_current = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                    >(
                        cast!(this as *mut CodeAssembler, new_target, HeapObject),
                        this as *mut CodeAssembler
                    )
                );
                rt::object!(
                    loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                        this as *mut CodeAssembler,
                        var_current as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    done_loop =
                        CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
                );
                CodeAssembler::goto(this as *mut CodeAssembler, loop_);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, loop_);
                {
                    rt::object!(
                        if_boundfunction = CodeAssemblerLabel::construct(
                            this as *mut CodeAssembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        if_function = CodeAssemblerLabel::construct(
                            this as *mut CodeAssembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let current = TypedCodeAssemblerVariable::<HeapObject>::value_heap_object(var_current);
                    let current_instance_type =
                        CodeStubAssembler::load_instance_type(this as *mut CodeStubAssembler, current);
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(CodeStubAssembler::instance_type_equal(
                            this as *mut CodeStubAssembler,
                            TNode::from_t_node_uint16_t(current_instance_type),
                            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
                        )),
                        if_boundfunction,
                        GotoHint::None,
                    );
                    CodeAssembler::branch_integral_t(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(CodeStubAssembler::is_js_function_instance_type(
                            this as *mut CodeStubAssembler,
                            TNode::from_t_node_uint16_t(current_instance_type),
                        )),
                        if_function,
                        mark_megamorphic,
                        BranchHint::None,
                    );
                    CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_function);
                    // Check that the JSFunction {current} is in the current native
                    // context.
                    let current_context = cast!(
                        this as *mut CodeAssembler,
                        CodeStubAssembler::load_object_field(
                            this as *mut CodeStubAssembler,
                            current,
                            offset_of!(JSFunction, context) as i32
                        ),
                        Context
                    );
                    let current_native_context =
                        CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, current_context);
                    CodeAssembler::branch_integral_t(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(CodeStubAssembler::tagged_equal(
                            this as *mut CodeStubAssembler,
                            TNode::from_t_node_native_context(CodeStubAssembler::load_native_context(
                                this as *mut CodeStubAssembler,
                                context,
                            )),
                            TNode::from_t_node_native_context(current_native_context),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1804_VALUE.p() }),
                        )),
                        done_loop,
                        mark_megamorphic,
                        BranchHint::None,
                    );
                    CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_boundfunction);
                    // Continue with the [[BoundTargetFunction]] of {current}.
                    TypedCodeAssemblerVariable::assign(
                        var_current,
                        CodeStubAssembler::load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                            this as *mut CodeStubAssembler,
                            current,
                            offset_of!(JSBoundFunction, bound_target_function) as i32,
                        ),
                    );
                    CodeAssembler::goto(this as *mut CodeAssembler, loop_);
                }
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, done_loop);
                CodeStubAssembler::store_weak_reference_in_feedback_vector(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot_id,
                    cast!(this as *mut CodeAssembler, new_target, HeapObject),
                    0,
                );
                CodeStubAssembler::report_feedback_update(
                    this as *mut CodeStubAssembler,
                    feedback_vector,
                    slot_id,
                    c"ConstructWithSpread:Initialize".as_ptr(),
                );
                CodeAssembler::goto(this as *mut CodeAssembler, construct);
            }
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, mark_megamorphic);
            // megamorphic_sentinel is an immortal immovable object so
            // write-barrier is not needed.
            CodeAssembler::comment_message_with_source_location(
                this as *mut CodeAssembler,
                MessageWithSourceLocation::new(
                    c"transition to megamorphic".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_550_VALUE.p() }),
                ),
            );
            rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::KmegamorphicSymbol));
            CodeStubAssembler::store_feedback_vector_slot(
                this as *mut CodeStubAssembler,
                feedback_vector,
                slot_id,
                TNode::from_t_node_symbol(CodeAssembler::heap_constant_no_hole(
                    this as *mut CodeAssembler,
                    FeedbackVector::megamorphic_sentinel(CodeAssembler::isolate(this as *const CodeAssembler)),
                )),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
                0,
            );
            CodeStubAssembler::report_feedback_update(
                this as *mut CodeStubAssembler,
                feedback_vector,
                slot_id,
                c"ConstructWithSpread:TransitionMegamorphic".as_ptr(),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, construct);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, construct);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"call using ConstructWithSpread builtin".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_883_VALUE.p() }),
            ),
        );
        let builtin = Builtins::InterpreterPushArgsThenConstruct(InterpreterPushArgsMode::WithFinalSpread);
        let args_count = CodeStubAssembler::js_parameter_count(this as *mut CodeStubAssembler, (*args).reg_count());
        CodeAssembler::call_builtin_with_5_args::<Object, _, _, _, _, _>(
            this as *mut CodeAssembler,
            builtin,
            TNode::from_t_node_context(context),
            args_count,
            (*args).base_reg_location(),
            target,
            new_target,
            CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
        )
    }

    /// Call constructor |target|, forwarding all arguments in the current JS
    /// frame.
    /// TODO(v8:13249): Add a FastConstruct variant to avoid pushing arguments twice
    /// (once here, and once again in construct stub).
    pub unsafe fn construct_forward_all_args(
        this: *mut Self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        slot_id: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path((*this).bytecode));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            var_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            construct = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let maybe_feedback_vector = Self::load_feedback_vector(this);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeStubAssembler::is_undefined(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_feedback_vector_union(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1197_VALUE.p() }),
            )),
            construct,
            GotoHint::None,
        );
        TorqueGeneratedExportedMacrosAssembler::CollectConstructFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            context,
            target,
            new_target,
            maybe_feedback_vector,
            slot_id,
            UpdateFeedbackMode::OptionalFeedback,
            construct,
            construct,
            var_site,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, construct);
        CodeAssembler::call_builtin_with_2_args::<Object, _, _>(
            this as *mut CodeAssembler,
            builtin::InterpreterForwardAllArgsThenConstruct,
            TNode::from_t_node_context(context),
            target,
            new_target,
        )
    }

    /// Adjusts the interrupt budget by the provided weight. Returns the new
    /// budget.
    pub unsafe fn update_interrupt_budget(this: *mut Self, weight: TNode<Int32T>) -> TNode<Int32T> {
        let function = Self::load_function_closure(this);
        let feedback_cell = CodeStubAssembler::load_object_field_as::<FeedbackCell, MachineTypeOf_2<FeedbackCell>>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_js_function(function),
            offset_of!(JSFunction, feedback_cell) as i32,
        );
        let old_budget = CodeStubAssembler::load_object_field_as_2::<Int32T>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_feedback_cell(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget) as i32,
        );
        // Update budget by |weight| and check if it reaches zero.
        let new_budget = CodeAssembler::int32_sub(this as *mut CodeAssembler, old_budget, weight);
        // Update budget.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_feedback_cell(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget) as i32,
            new_budget,
        );
        new_budget
    }

    pub unsafe fn decrease_interrupt_budget(
        this: *mut Self,
        weight: TNode<Int32T>,
        stack_check_behavior: InterpreterAssemblerStackCheckBehavior,
    ) {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"[ DecreaseInterruptBudget".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1766_VALUE.p() }),
            ),
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            interrupt_check =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // Assert that the weight is positive.
        // Make sure we include the current bytecode in the budget calculation.
        let weight_after_bytecode = CodeAssembler::int32_add(
            this as *mut CodeAssembler,
            weight,
            CodeAssembler::int32_constant(this as *mut CodeAssembler, Self::current_bytecode_size(this)),
        );
        let new_budget = Self::update_interrupt_budget(this, weight_after_bytecode);
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::int32_greater_than_or_equal(
                this as *mut CodeAssembler,
                TNode::from_t_node_int32_t(new_budget),
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(this as *mut CodeAssembler, 0)),
            )),
            done,
            interrupt_check,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, interrupt_check);
        let function = Self::load_function_closure(this);
        CodeAssembler::call_runtime_with_arg_2::<Object, _>(
            this as *mut CodeAssembler,
            if matches!(stack_check_behavior, InterpreterAssemblerStackCheckBehavior::EnableStackCheck) {
                FunctionId::BytecodeBudgetInterruptWithStackCheck_Ignition
            } else {
                FunctionId::BytecodeBudgetInterrupt_Ignition
            },
            TNode::from_t_node_context(Self::get_context(this)),
            function,
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, done);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] DecreaseInterruptBudget".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_888_VALUE.p() }),
            ),
        );
    }

    /// Updates and returns BytecodeOffset() advanced by the current bytecode's
    /// size. Traces the exit of the current bytecode.
    pub unsafe fn advance(this: *mut Self) -> TNode<IntPtrT> {
        Self::advance_with_delta(this, Self::current_bytecode_size(this))
    }

    /// Updates and returns BytecodeOffset() advanced by delta bytecodes.
    /// Traces the exit of the current bytecode.
    pub unsafe fn advance_with_delta(this: *mut Self, delta: i32) -> TNode<IntPtrT> {
        Self::advance_with_delta_int_ptr_t(
            this,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, delta as isize),
        )
    }

    pub unsafe fn advance_with_delta_int_ptr_t(this: *mut Self, delta: TNode<IntPtrT>) -> TNode<IntPtrT> {
        let next_offset = CodeAssembler::int_ptr_add(this as *mut CodeAssembler, Self::bytecode_offset(this), delta);
        TypedCodeAssemblerVariable::assign(&raw mut (*this).bytecode_offset, next_offset);
        next_offset
    }

    /// Jump to a specific bytecode offset.
    pub unsafe fn jump_to_offset(this: *mut Self, new_bytecode_offset: TNode<IntPtrT>) {
        rt::dcheck!(!Bytecodes::is_star_lookahead((*this).bytecode, (*this).operand_scale));
        TypedCodeAssemblerVariable::assign(&raw mut (*this).bytecode_offset, new_bytecode_offset);
        let target_bytecode = CodeAssembler::unchecked_cast_t_node::<RawPtrT, _>(
            this as *mut CodeAssembler,
            Self::load_bytecode(this, new_bytecode_offset),
        );
        Self::dispatch_to_bytecode(this, TNode::<WordT>::from_t_node_raw_ptr_t(target_bytecode), new_bytecode_offset);
    }

    /// Jump forward relative to the current bytecode by the |jump_offset|.
    pub unsafe fn jump(this: *mut Self, jump_offset: TNode<IntPtrT>) {
        Self::jump_to_offset(
            this,
            CodeAssembler::int_ptr_add(this as *mut CodeAssembler, Self::bytecode_offset(this), jump_offset),
        );
    }

    /// Jump backward relative to the current bytecode by the |jump_offset|.
    pub unsafe fn jump_backward(this: *mut Self, jump_offset: TNode<IntPtrT>) {
        Self::decrease_interrupt_budget(
            this,
            CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, jump_offset),
            InterpreterAssemblerStackCheckBehavior::EnableStackCheck,
        );
        Self::jump_to_offset(
            this,
            CodeAssembler::int_ptr_sub(this as *mut CodeAssembler, Self::bytecode_offset(this), jump_offset),
        );
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// |condition| is true. Helper function for jump_if_tagged_equal and
    /// jump_if_tagged_not_equal.
    pub unsafe fn jump_conditional(this: *mut Self, condition: TNode<BoolT>, jump_offset: TNode<IntPtrT>) {
        rt::object!(
            match_ = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            no_match = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(condition),
            match_,
            no_match,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, match_);
        Self::jump(this, jump_offset);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, no_match);
        Self::dispatch(this);
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the |condition| is true. Helper function for
    /// jump_if_tagged_equal and jump_if_tagged_not_equal.
    pub unsafe fn jump_conditional_by_immediate_operand(this: *mut Self, condition: TNode<BoolT>, operand_index: i32) {
        rt::object!(
            match_ = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            no_match = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(condition),
            match_,
            no_match,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, match_);
        let jump_offset = CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(Self::bytecode_operand_u_imm_word(this, operand_index)),
        );
        Self::jump(this, jump_offset);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, no_match);
        Self::dispatch(this);
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the |condition| is true. The constant's index is specified
    /// in operand |operand_index|. Helper function for jump_if_tagged_equal_constant
    /// and jump_if_tagged_not_equal_constant.
    pub unsafe fn jump_conditional_by_constant_operand(this: *mut Self, condition: TNode<BoolT>, operand_index: i32) {
        rt::object!(
            match_ = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            no_match = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(condition),
            match_,
            no_match,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, match_);
        let jump_offset = Self::load_and_untag_constant_pool_entry_at_operand_index(this, operand_index);
        Self::jump(this, jump_offset);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, no_match);
        Self::dispatch(this);
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// word values |lhs| and |rhs| are equal.
    pub unsafe fn jump_if_tagged_equal(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        jump_offset: TNode<IntPtrT>,
    ) {
        Self::jump_conditional(
            this,
            CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_271_VALUE.p() }),
            ),
            jump_offset,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the word values |lhs| and |rhs| are equal.
    pub unsafe fn jump_if_tagged_equal_i32(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        operand_index: i32,
    ) {
        Self::jump_conditional_by_immediate_operand(
            this,
            CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1552_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the word values |lhs| and |rhs| are equal.
    /// The constant's index is specified in operand |operand_index|.
    pub unsafe fn jump_if_tagged_equal_constant(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        operand_index: i32,
    ) {
        Self::jump_conditional_by_constant_operand(
            this,
            CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_82_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// word values |lhs| and |rhs| are not equal.
    pub unsafe fn jump_if_tagged_not_equal(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        jump_offset: TNode<IntPtrT>,
    ) {
        Self::jump_conditional(
            this,
            CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_286_VALUE.p() }),
            ),
            jump_offset,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the word values |lhs| and |rhs| are not equal.
    pub unsafe fn jump_if_tagged_not_equal_i32(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        operand_index: i32,
    ) {
        Self::jump_conditional_by_immediate_operand(
            this,
            CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_9_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the word values |lhs| and |rhs| are not equal.
    /// The constant's index is specified in operand |operand_index|.
    pub unsafe fn jump_if_tagged_not_equal_constant(
        this: *mut Self,
        lhs: TNode<Object>,
        rhs: TNode<Object>,
        operand_index: i32,
    ) {
        Self::jump_conditional_by_constant_operand(
            this,
            CodeStubAssembler::tagged_not_equal(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_509_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Load the bytecode at |bytecode_offset|.
    pub unsafe fn load_bytecode(this: *mut Self, bytecode_offset: TNode<IntPtrT>) -> TNode<WordT> {
        let bytecode = CodeAssembler::load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
            this as *mut CodeAssembler,
            Self::bytecode_array_tagged_pointer(this).to_node_ptr(),
            TNode::from_t_node_int_ptr_t(bytecode_offset),
        );
        TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint8_t(bytecode),
        ))
    }

    /// Load the parameter count of the current function from its BytecodeArray.
    pub unsafe fn load_parameter_count_without_receiver(this: *mut Self) -> TNode<IntPtrT> {
        let parameter_count = CodeStubAssembler::load_bytecode_array_parameter_count_without_receiver(
            this as *mut CodeStubAssembler,
            Self::bytecode_array_tagged_pointer(this),
        );
        CodeAssembler::change_int32_to_int_ptr(this as *mut CodeAssembler, TNode::from_t_node_int32_t(parameter_count))
    }

    /// Look ahead for short Star and inline it in a branch, including subsequent
    /// dispatch. Anything after this point can assume that the following
    /// instruction was not a short Star.
    pub unsafe fn star_dispatch_lookahead(this: *mut Self, target_bytecode: TNode<WordT>) {
        rt::object!(
            do_inline_star =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // Check whether the following opcode is one of the short Star codes. All
        // opcodes higher than the short Star variants are invalid, and invalid
        // opcodes are never deliberately written, so we can use a one-sided check.
        // This is no less secure than the normal-length Star handler, which performs
        // no validation on its operand.
        const { assert!(Bytecode::LAST_SHORT_STAR as i32 + 1 == Bytecode::Illegal as i32) };
        const { assert!(Bytecode::Illegal as u8 == Bytecode::LAST as u8) };
        let first_short_star_bytecode =
            CodeAssembler::int32_constant(this as *mut CodeAssembler, Bytecode::FIRST_SHORT_STAR as i32);
        let is_star = CodeAssembler::uint32_greater_than_or_equal(
            this as *mut CodeAssembler,
            TNode::from_t_node_int32_t(CodeStubAssembler::truncate_word_to_int32(
                this as *mut CodeStubAssembler,
                target_bytecode,
            )),
            TNode::from_t_node_int32_t(first_short_star_bytecode),
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(is_star),
            do_inline_star,
            done,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, do_inline_star);
        Self::inline_short_star(this, target_bytecode);
        // Rather than merging control flow to a single indirect jump, we can get
        // better branch prediction by duplicating it. This is because the
        // instruction following a merged X + StarN is a bad predictor of the
        // instruction following a non-merged X, and vice versa.
        Self::dispatch_to_bytecode(
            this,
            Self::load_bytecode(this, Self::bytecode_offset(this)),
            Self::bytecode_offset(this),
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, done);
    }

    /// Build code for short Star at the current BytecodeOffset() and Advance() to
    /// the next dispatch offset.
    pub unsafe fn inline_short_star(this: *mut Self, target_bytecode: TNode<WordT>) {
        let previous_bytecode = (*this).bytecode;
        let previous_acc_use = (*this).implicit_register_use;
        // At this point we don't know statically what bytecode we're executing, but
        // Star0 has the right attributes (namely, no operands) for any of the short
        // Star codes.
        (*this).bytecode = Bytecode::Star0;
        (*this).implicit_register_use = implicit_register_use::NONE;
        Self::store_register_for_short_star(this, Self::get_accumulator(this), target_bytecode);
        rt::dcheck!((*this).implicit_register_use == Bytecodes::get_implicit_register_use((*this).bytecode));
        Self::advance(this);
        (*this).bytecode = previous_bytecode;
        (*this).implicit_register_use = previous_acc_use;
    }

    /// Dispatch to the bytecode.
    pub unsafe fn dispatch(this: *mut Self) {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"========= Dispatch".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_228_VALUE.p() }),
            ),
        );
        rt::dcheck!(!Bytecodes::makes_call_along_critical_path((*this).bytecode) || (*this).made_call);
        let target_offset = Self::advance(this);
        let target_bytecode = Self::load_bytecode(this, target_offset);
        Self::dispatch_to_bytecode_with_optional_star_lookahead(this, target_bytecode);
    }

    /// Dispatches to |target_bytecode| at BytecodeOffset(). Includes short-star
    /// lookahead if the current bytecode is likely followed by a short-star
    /// instruction.
    pub unsafe fn dispatch_to_bytecode_with_optional_star_lookahead(this: *mut Self, target_bytecode: TNode<WordT>) {
        if Bytecodes::is_star_lookahead((*this).bytecode, (*this).operand_scale) {
            Self::star_dispatch_lookahead(this, target_bytecode);
        }
        Self::dispatch_to_bytecode(this, target_bytecode, Self::bytecode_offset(this));
    }

    /// Dispatch to |target_bytecode| at |new_bytecode_offset|.
    /// |target_bytecode| should be equivalent to loading from the offset.
    pub unsafe fn dispatch_to_bytecode(
        this: *mut Self,
        target_bytecode: TNode<WordT>,
        new_bytecode_offset: TNode<IntPtrT>,
    ) {
        let target_code_entry = CodeAssembler::load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            this as *mut CodeAssembler,
            Self::dispatch_table_pointer(this).to_node_ptr(),
            CodeStubAssembler::times_system_pointer_size_word_t(this as *mut CodeStubAssembler, target_bytecode),
        );
        Self::dispatch_to_bytecode_handler_entry(this, target_code_entry, new_bytecode_offset);
    }

    /// Dispatch to the bytecode handler with code entry point |handler_entry|.
    pub unsafe fn dispatch_to_bytecode_handler_entry(
        this: *mut Self,
        handler_entry: TNode<RawPtrT>,
        bytecode_offset: TNode<IntPtrT>,
    ) {
        CodeAssembler::tail_call_bytecode_dispatch(
            this as *mut CodeAssembler,
            &InterpreterDispatchDescriptor::new().base.base,
            handler_entry,
            Self::get_accumulator_unchecked(this),
            bytecode_offset,
            Self::bytecode_array_tagged_pointer(this),
            Self::dispatch_table_pointer(this),
        );
    }

    /// Dispatch bytecode as wide operand variant.
    pub unsafe fn dispatch_wide(this: *mut Self, operand_scale: OperandScale) {
        // Dispatching a wide bytecode requires treating the prefix
        // bytecode a base pointer into the dispatch table and dispatching
        // the bytecode that follows relative to this base.
        //
        //   Indices 0-255 correspond to bytecodes with operand_scale == 0
        //   Indices 256-511 correspond to bytecodes with operand_scale == 1
        //   Indices 512-767 correspond to bytecodes with operand_scale == 2
        rt::dcheck!(!Bytecodes::makes_call_along_critical_path((*this).bytecode) || (*this).made_call);
        let next_bytecode_offset = Self::advance_with_delta(this, 1);
        let next_bytecode = Self::load_bytecode(this, next_bytecode_offset);
        let base_index: TNode<IntPtrT> = match operand_scale {
            operand_scale::DOUBLE => {
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, (1i32 << BITS_PER_BYTE) as isize)
            }
            operand_scale::QUADRUPLE => {
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, (2i32 << BITS_PER_BYTE) as isize)
            }
            _ => unreachable!(),
        };
        let target_index = CodeAssembler::int_ptr_add_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(base_index),
            next_bytecode,
        );
        let target_code_entry = CodeAssembler::load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            this as *mut CodeAssembler,
            Self::dispatch_table_pointer(this).to_node_ptr(),
            CodeStubAssembler::times_system_pointer_size_word_t(this as *mut CodeStubAssembler, target_index),
        );
        Self::dispatch_to_bytecode_handler_entry(this, target_code_entry, next_bytecode_offset);
    }

    /// Updates the profiler interrupt budget for a return.
    pub unsafe fn update_interrupt_budget_on_return(this: *mut Self) {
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
        // update_interrupt_budget already handles adding the bytecode size to the
        // length of the back-edge, so we just have to correct for the non-zero offset
        // of the first bytecode.

        let profiling_weight = CodeAssembler::int32_sub(
            this as *mut CodeAssembler,
            CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, Self::bytecode_offset(this)),
            CodeAssembler::int32_constant(this as *mut CodeAssembler, Self::FIRST_BYTECODE_OFFSET),
        );
        Self::decrease_interrupt_budget(
            this,
            profiling_weight,
            InterpreterAssemblerStackCheckBehavior::DisableStackCheck,
        );
    }

    pub unsafe fn load_osr_state(this: *mut Self, feedback_vector: TNode<FeedbackVector>) -> TNode<Int8T> {
        // We're loading an 8-bit field, mask it.
        CodeAssembler::unchecked_cast_t_node::<Int8T, _>(
            this as *mut CodeAssembler,
            CodeAssembler::word32_and_word32_t(
                this as *mut CodeAssembler,
                TNode::from_t_node_int8_t(CodeStubAssembler::load_object_field_as_2::<Int8T>(
                    this as *mut CodeStubAssembler,
                    TNode::from_t_node_feedback_vector(feedback_vector),
                    offset_of!(FeedbackVector, osr_state) as i32,
                )),
                0xFF,
            ),
        )
    }

    /// Abort with the given abort reason.
    pub unsafe fn abort(this: *mut Self, abort_reason: AbortReason) {
        let abort_id = CodeAssembler::smi_constant_abort_reason(this as *mut CodeAssembler, abort_reason);
        CodeAssembler::call_runtime_with_arg_2::<Object, _>(
            this as *mut CodeAssembler,
            FunctionId::Abort,
            TNode::from_t_node_context(Self::get_context(this)),
            abort_id,
        );
    }

    pub unsafe fn abort_if_word_not_equal(
        this: *mut Self,
        lhs: TNode<WordT>,
        rhs: TNode<WordT>,
        abort_reason: AbortReason,
    ) {
        rt::object!(
            ok = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            abort = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::word_equal(this as *mut CodeAssembler, lhs, rhs)),
            ok,
            abort,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, abort);
        Self::abort(this, abort_reason);
        CodeAssembler::goto(this as *mut CodeAssembler, ok);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, ok);
    }

    pub unsafe fn on_stack_replacement(
        this: *mut Self,
        context: TNode<Context>,
        feedback_vector: TNode<FeedbackVector>,
        relative_jump: TNode<IntPtrT>,
        loop_depth: TNode<Int32T>,
        feedback_slot: TNode<IntPtrT>,
        osr_state: TNode<Int8T>,
        params: OnStackReplacementParams,
    ) {
        // Three cases may cause us to attempt OSR, in the following order:
        //
        // 1) Presence of cached OSR Turbofan/Maglev code.
        // 2) The OSR urgency exceeds the current loop depth - in that case, trigger
        //    a Turbofan/Maglev OSR compilation.
        // 3) Presence of cached OSR Sparkplug code.

        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            maybe_target_code = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
                this as *mut CodeAssembler
            )
        );
        rt::object!(
            baseline = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            maybe_osr_to_opt =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            osr_to_opt = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            osr_to_sparkplug =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        // Case 1).
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let maybe_cached_osr_code = CodeStubAssembler::load_feedback_vector_slot(
                this as *mut CodeStubAssembler,
                feedback_vector,
                feedback_slot,
                0,
            );
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeStubAssembler::is_cleared(
                    this as *mut CodeStubAssembler,
                    maybe_cached_osr_code,
                )),
                next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(
                maybe_target_code,
                TNode::<Object>::from_t_node_heap_object(CodeStubAssembler::get_heap_object_assume_weak(
                    this as *mut CodeStubAssembler,
                    maybe_cached_osr_code,
                )),
            );
            // Is it marked_for_deoptimization? If yes, clear the slot.
            let code_wrapper = cast!(
                this as *mut CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value_object(maybe_target_code),
                CodeWrapper
            );
            TypedCodeAssemblerVariable::assign(
                maybe_target_code,
                TNode::<Object>::from_t_node_code(CodeStubAssembler::load_code_pointer_from_object(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_code_wrapper(code_wrapper),
                    offset_of!(CodeWrapper, code) as i32,
                )),
            );
            CodeAssembler::goto_if_not(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeStubAssembler::is_marked_for_deoptimization(
                    this as *mut CodeStubAssembler,
                    CodeAssembler::trusted_cast::<Code, _>(
                        this as *mut CodeAssembler,
                        TypedCodeAssemblerVariable::<Object>::value_object(maybe_target_code),
                        c"read access only".as_ptr(),
                        rt::EMPTY.as_ptr(),
                    ),
                )),
                osr_to_opt,
                GotoHint::None,
            );
            CodeStubAssembler::store_feedback_vector_slot(
                this as *mut CodeStubAssembler,
                feedback_vector,
                CodeAssembler::unsigned_word_t(this as *mut CodeAssembler, TNode::from_t_node_int_ptr_t(feedback_slot)),
                TNode::from_t_node_cleared_weak_value(CodeStubAssembler::cleared_value(this as *mut CodeStubAssembler)),
                WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER,
                0,
            );
            TypedCodeAssemblerVariable::assign(
                maybe_target_code,
                TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 0)),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, next);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
        }
        // Case 2).
        const { assert!(BIT_FIELD_SHIFT_0 == 0) };
        let osr_urgency = CodeAssembler::word32_and(
            this as *mut CodeAssembler,
            TNode::from_t_node_int8_t(osr_state),
            CodeAssembler::int32_constant(this as *mut CodeAssembler, BitField::<u32, 0, 3, u8>::MASK_U32 as i32),
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::uint32_less_than(
                this as *mut CodeAssembler,
                TNode::from_t_node_int32_t(loop_depth),
                TNode::from_t_node_int32_t(osr_urgency),
            )),
            maybe_osr_to_opt,
            GotoHint::None,
        );
        CodeAssembler::goto(this as *mut CodeAssembler, baseline);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, maybe_osr_to_opt);
        let flags = CodeStubAssembler::load_object_field_as_2::<Uint16T>(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_feedback_vector(feedback_vector),
            offset_of!(FeedbackVector, flags) as i32,
        );
        let in_progress = TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint16_t(flags),
            CodeAssembler::int32_constant(this as *mut CodeAssembler, BitField::<bool, 1, 1, u16>::MASK_BOOL as i32),
        ));
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::word32_equal(this as *mut CodeAssembler, in_progress, 0)),
            osr_to_opt,
            GotoHint::None,
        );
        CodeAssembler::goto(this as *mut CodeAssembler, baseline);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, baseline);
        // Case 3).
        if matches!(params, OnStackReplacementParams::BaselineCodeIsCached) {
            CodeAssembler::goto(this as *mut CodeAssembler, osr_to_sparkplug);
        } else {
            rt::dcheck!(matches!(params, OnStackReplacementParams::Default));
            let sfi = CodeStubAssembler::load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_js_function(Self::load_function_closure(this)),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            CodeStubAssembler::goto_if_shared_function_info_has_baseline_code(
                this as *mut CodeStubAssembler,
                sfi,
                osr_to_sparkplug,
            );
            Self::jump_backward(this, relative_jump);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, osr_to_opt);
        let bytecode = Self::bytecode_array_tagged_pointer(this);
        let length = CodeStubAssembler::load_and_untag_bytecode_array_length(this as *mut CodeStubAssembler, bytecode);
        let weight = CodeAssembler::uint32_mul(
            this as *mut CodeAssembler,
            length,
            CodeAssembler::uint32_constant(this as *mut CodeAssembler, V8_FLAGS.osr_to_tierup.to_value()),
        );
        Self::decrease_interrupt_budget(
            this,
            CodeAssembler::signed(this as *mut CodeAssembler, TNode::from_t_node_uint32_t(weight)),
            InterpreterAssemblerStackCheckBehavior::DisableStackCheck,
        );
        let expected_param_count = CodeStubAssembler::smi_from_int32(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_bytecode_array_parameter_count(this as *mut CodeStubAssembler, bytecode),
        );
        CodeAssembler::call_builtin_with_2_args::<Object, _, _>(
            this as *mut CodeAssembler,
            builtin::InterpreterOnStackReplacement,
            TNode::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value_object(maybe_target_code),
            expected_param_count,
        );
        Self::update_interrupt_budget(
            this,
            CodeAssembler::int32_mul(
                this as *mut CodeAssembler,
                CodeAssembler::signed(this as *mut CodeAssembler, TNode::from_t_node_uint32_t(weight)),
                CodeAssembler::int32_constant(this as *mut CodeAssembler, -1),
            ),
        );
        Self::jump_backward(this, relative_jump);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, osr_to_sparkplug);
        // We already compiled the baseline code, so we don't need to handle failed
        // compilation as in the Ignition -> Turbofan case. Therefore we can just
        // tailcall to the OSR builtin.
        Self::save_bytecode_offset(this);
        CodeAssembler::tail_call_builtin_builtin(
            this as *mut CodeAssembler,
            builtin::InterpreterOnStackReplacement_ToBaseline,
            TNode::from_t_node_context(context),
        );
    }

    /// Traces the current bytecode by calling |function_id|.
    pub unsafe fn trace_bytecode(this: *mut Self, function_id: FunctionId) {
        CodeAssembler::call_runtime_function_id_t_node(
            this as *mut CodeAssembler,
            function_id,
            TNode::from_t_node_context(Self::get_context(this)),
            Self::bytecode_array_tagged_pointer(this),
            CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, Self::bytecode_offset(this)),
            Self::get_accumulator_unchecked(this),
        );
    }

    pub unsafe fn target_supports_unaligned_access() -> bool { true }

    /// Abort if |register_count| is invalid for given register file array.
    pub unsafe fn abort_if_register_count_invalid(
        this: *mut Self,
        parameters_and_registers: TNode<FixedArray>,
        parameter_count: TNode<IntPtrT>,
        register_count: TNode<UintPtrT>,
    ) {
        let array_size = CodeStubAssembler::load_fixed_array_base_length(
            this as *mut CodeStubAssembler,
            TNode::from_t_node_fixed_array(parameters_and_registers),
        );
        rt::object!(
            ok = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            abort = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::uint_ptr_less_than_or_equal(
                this as *mut CodeAssembler,
                CodeAssembler::int_ptr_add_word_t(
                    this as *mut CodeAssembler,
                    TNode::from_t_node_int_ptr_t(parameter_count),
                    TNode::from_t_node_uint_ptr_t(register_count),
                ),
                TNode::from_t_node_int_ptr_t(array_size),
            )),
            ok,
            abort,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, abort);
        Self::abort(this, AbortReason::InvalidParametersAndRegistersInGenerator);
        CodeAssembler::goto(this as *mut CodeAssembler, ok);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, ok);
    }

    /// Backup/restore register file to/from a fixed array of the correct length.
    /// There is an asymmetry between suspend/export and resume/import.
    /// - Suspend copies arguments and registers to the generator.
    /// - Resume copies only the registers from the generator, the arguments
    ///   are copied by the resume_generator trampoline.
    pub unsafe fn export_parameters_and_register_file(
        this: *mut Self,
        array: TNode<FixedArray>,
        registers: *const RegListNodePair,
    ) -> TNode<FixedArray> {
        // Store the formal parameters (without receiver) followed by the
        // registers into the generator's internal parameters_and_registers field.
        let parameter_count = Self::load_parameter_count_without_receiver(this);
        let register_count = CodeAssembler::change_uint32_to_word(this as *mut CodeAssembler, (*registers).reg_count());
        if FlagValues::DEBUG_CODE.to_value() {
            Self::abort_if_register_count_invalid(this, array, parameter_count, register_count);
        }
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(this as *mut CodeAssembler)
            );
            TypedCodeAssemblerVariable::assign(
                var_index,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            );
            // Iterate over parameters and write them into the array.
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    this as *mut CodeAssembler,
                    var_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let reg_base = CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                Register::from_parameter_index(0).to_operand().wrapping_add(1) as isize,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, loop_);
            let index = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_index);
            CodeAssembler::goto_if_not(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeAssembler::uint_ptr_less_than(
                    this as *mut CodeAssembler,
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_int_ptr_t(parameter_count),
                )),
                done_loop,
                GotoHint::None,
            );
            let reg_index = CodeAssembler::int_ptr_add(this as *mut CodeAssembler, reg_base, index);
            let value = Self::load_register(this, reg_index);
            CodeStubAssembler::store_fixed_array_element_t_node_object(
                this as *mut CodeStubAssembler,
                array,
                index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            TypedCodeAssemblerVariable::assign(
                var_index,
                CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    index,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, done_loop);
        }
        {
            // Iterate over register file and write values into array.
            // The mapping of register to array index must match that used in
            // BytecodeGraphBuilder::visit_resume_generator.
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(this as *mut CodeAssembler)
            );
            TypedCodeAssemblerVariable::assign(
                var_index,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    this as *mut CodeAssembler,
                    var_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, loop_);
            let index = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_index);
            CodeAssembler::goto_if_not(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeAssembler::uint_ptr_less_than(
                    this as *mut CodeAssembler,
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_uint_ptr_t(register_count),
                )),
                done_loop,
                GotoHint::None,
            );
            let reg_index = CodeAssembler::int_ptr_sub(
                this as *mut CodeAssembler,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, Register::new(0).to_operand() as isize),
                index,
            );
            let value = Self::load_register(this, reg_index);
            let array_index = CodeAssembler::int_ptr_add(this as *mut CodeAssembler, parameter_count, index);
            CodeStubAssembler::store_fixed_array_element_t_node_object(
                this as *mut CodeStubAssembler,
                array,
                array_index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            TypedCodeAssemblerVariable::assign(
                var_index,
                CodeAssembler::int_ptr_add(
                    this as *mut CodeAssembler,
                    index,
                    CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
                ),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, done_loop);
        }
        array
    }

    pub unsafe fn import_register_file(
        this: *mut Self,
        array: TNode<FixedArray>,
        registers: *const RegListNodePair,
    ) -> TNode<FixedArray> {
        let parameter_count = Self::load_parameter_count_without_receiver(this);
        let register_count = CodeAssembler::change_uint32_to_word(this as *mut CodeAssembler, (*registers).reg_count());
        if FlagValues::DEBUG_CODE.to_value() {
            Self::abort_if_register_count_invalid(this, array, parameter_count, register_count);
        }
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0), this as *mut CodeAssembler
            )
        );
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                this as *mut CodeAssembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_loop = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        CodeAssembler::goto(this as *mut CodeAssembler, loop_);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, loop_);
        let index = TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_index);
        CodeAssembler::goto_if_not(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::uint_ptr_less_than(
                this as *mut CodeAssembler,
                TNode::from_t_node_int_ptr_t(index),
                TNode::from_t_node_uint_ptr_t(register_count),
            )),
            done_loop,
            GotoHint::None,
        );
        let array_index = CodeAssembler::int_ptr_add(this as *mut CodeAssembler, parameter_count, index);
        let value = CodeStubAssembler::load_fixed_array_element_t_node(
            this as *mut CodeStubAssembler,
            array,
            array_index,
            0,
            CheckBounds::Always,
        );
        let reg_index = CodeAssembler::int_ptr_sub(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, Register::new(0).to_operand() as isize),
            index,
        );
        Self::store_register_int_ptr_t(this, value, reg_index);
        CodeStubAssembler::store_fixed_array_element_t_node_object(
            this as *mut CodeStubAssembler,
            array,
            array_index,
            TNode::from_t_node_stale_register(CodeStubAssembler::stale_register_constant(
                this as *mut CodeStubAssembler,
            )),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        TypedCodeAssemblerVariable::assign(
            var_index,
            CodeAssembler::int_ptr_add(
                this as *mut CodeAssembler,
                index,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 1),
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, loop_);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, done_loop);
        array
    }

    pub unsafe fn current_bytecode_size(this: *const Self) -> i32 {
        Bytecodes::size((*this).bytecode, (*this).operand_scale)
    }

    pub unsafe fn to_number_or_numeric(this: *mut Self, mode: ObjectConversion) {
        let object = Self::get_accumulator(this);
        let context = Self::get_context(this);
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Numeric>,
            var_result = TypedCodeAssemblerVariable::<Numeric>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMERIC as u8 },
            >(this as *mut CodeAssembler)
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_objectissmi =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_objectisheapnumber =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_objectisother =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::from_t_node_object(object),
            )),
            if_objectissmi,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                cast!(this as *mut CodeAssembler, object, HeapObject),
            )),
            if_objectisheapnumber,
            if_objectisother,
            BranchHint::None,
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_objectissmi);
        TypedCodeAssemblerVariable::assign(var_result, cast!(this as *mut CodeAssembler, object, Numeric));
        TypedCodeAssemblerVariable::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                this as *mut CodeAssembler,
                BinaryOperationFeedbackType::SignedSmall,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, if_done);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_objectisheapnumber);
        TypedCodeAssemblerVariable::assign(var_result, cast!(this as *mut CodeAssembler, object, Numeric));
        TypedCodeAssemblerVariable::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                this as *mut CodeAssembler,
                BinaryOperationFeedbackType::Number,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, if_done);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_objectisother);
        let mut builtin = builtin::NonNumberToNumber;
        if matches!(mode, ObjectConversion::ToNumeric) {
            builtin = builtin::NonNumberToNumeric;
            // Special case for collecting BigInt feedback.
            rt::object!(
                not_bigint =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::goto_if_not(
                this as *mut CodeAssembler,
                TNode::from_t_node(CodeStubAssembler::is_bigint(
                    this as *mut CodeStubAssembler,
                    cast!(this as *mut CodeAssembler, object, HeapObject),
                )),
                not_bigint,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::assign(var_result, cast!(this as *mut CodeAssembler, object, Numeric));
            TypedCodeAssemblerVariable::assign(
                var_type_feedback,
                CodeAssembler::smi_constant_binary_operation_feedback_type(
                    this as *mut CodeAssembler,
                    BinaryOperationFeedbackType::BigInt,
                ),
            );
            CodeAssembler::goto(this as *mut CodeAssembler, if_done);
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, not_bigint);
        }
        // Convert {object} by calling out to the appropriate builtin.
        TypedCodeAssemblerVariable::assign(
            var_result,
            cast!(
                this as *mut CodeAssembler,
                CodeAssembler::call_builtin_with_arg(
                    this as *mut CodeAssembler,
                    builtin,
                    TNode::from_t_node_context(context),
                    object
                ),
                Numeric
            ),
        );
        TypedCodeAssemblerVariable::assign(
            var_type_feedback,
            CodeAssembler::smi_constant_binary_operation_feedback_type(
                this as *mut CodeAssembler,
                BinaryOperationFeedbackType::Any,
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, if_done);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_done);
        // Record the type feedback collected for {object}.
        let slot_index = Self::bytecode_operand_feedback_slot(this, 0);
        let maybe_feedback_vector =
            TNode::<HeapObject>::from_t_node_feedback_vector_union(Self::load_feedback_vector(this));
        CodeStubAssembler::maybe_update_feedback(
            this as *mut CodeStubAssembler,
            TypedCodeAssemblerVariable::<Smi>::value_smi(var_type_feedback),
            maybe_feedback_vector,
            slot_index,
        );
        Self::set_accumulator(this, TNode::from_t_node_numeric(TypedCodeAssemblerVariable::value(var_result)));
        Self::dispatch(this);
    }
}
