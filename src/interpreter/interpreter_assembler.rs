// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-assembler.cc, src/interpreter/interpreter-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_3, function_6};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::utility::{make_pair, pair, swap_mut};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::Builtins;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1167_VALUE, SOURCE_LOCATION_IMPL_1290_VALUE, SOURCE_LOCATION_IMPL_1389_VALUE,
    SOURCE_LOCATION_IMPL_1419_VALUE, SOURCE_LOCATION_IMPL_149_VALUE, SOURCE_LOCATION_IMPL_1596_VALUE,
    SOURCE_LOCATION_IMPL_15_VALUE, SOURCE_LOCATION_IMPL_1651_VALUE, SOURCE_LOCATION_IMPL_170_VALUE,
    SOURCE_LOCATION_IMPL_1787_VALUE, SOURCE_LOCATION_IMPL_1837_VALUE, SOURCE_LOCATION_IMPL_1897_VALUE,
    SOURCE_LOCATION_IMPL_199_VALUE, SOURCE_LOCATION_IMPL_2016_VALUE, SOURCE_LOCATION_IMPL_2040_VALUE,
    SOURCE_LOCATION_IMPL_2076_VALUE, SOURCE_LOCATION_IMPL_259_VALUE, SOURCE_LOCATION_IMPL_279_VALUE,
    SOURCE_LOCATION_IMPL_351_VALUE, SOURCE_LOCATION_IMPL_362_VALUE, SOURCE_LOCATION_IMPL_460_VALUE,
    SOURCE_LOCATION_IMPL_464_VALUE, SOURCE_LOCATION_IMPL_491_VALUE, SOURCE_LOCATION_IMPL_495_VALUE,
    SOURCE_LOCATION_IMPL_684_VALUE, SOURCE_LOCATION_IMPL_714_VALUE, SOURCE_LOCATION_IMPL_78_VALUE,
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
    CheckBounds, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    MessageWithSourceLocation, TypedCodeAssemblerVariable, cast,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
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
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{HeapObjectReference, JSAny, MaybeObject, Numeric, Union};
use crate::src::runtime::runtime::{FunctionId, RuntimeFunction};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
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

rt::derives!(InterpreterAssembler, base: CodeStubAssembler);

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
    pub unsafe fn load_feedback_vector_or_undefined_if_jitless(&self) -> TNode<Union<FeedbackVector, Undefined>> {
        self.load_feedback_vector()
    }

    /// The BytecodeOffset() is the offset from the ByteCodeArray pointer; to
    /// translate into runtime `BytecodeOffset` (defined in utils.h as the offset
    /// from the start of the bytecode section), this constant has to be applied.
    pub const FIRST_BYTECODE_OFFSET: i32 = BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG;

    #[inline]
    pub unsafe fn bytecode(&self) -> Bytecode { self.bytecode }

    #[inline]
    pub unsafe fn operand_scale(&self) -> OperandScale { self.operand_scale }

    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, bytecode: Bytecode, operand_scale: OperandScale) {
        CodeStubAssembler::construct(self, state);
        self.m().bytecode = bytecode;
        self.m().operand_scale = operand_scale;
        self.interpreted_frame_pointer.construct::<{ PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 }>(self.p().cast());
        self.bytecode_array.construct_with_initial_value::<{ PHI_MACHINE_REPRESENTATION_OF_BYTECODE_ARRAY as u8 }>(
            self.parameter_2::<BytecodeArray>(
                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_199_VALUE.p() }),
            ),
            self.p().cast(),
        );
        self.bytecode_offset.construct_with_initial_value::<{ PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            self.unchecked_parameter::<IntPtrT>(InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32),
            self.p().cast(),
        );
        self.dispatch_table.construct_with_initial_value::<{ PHI_MACHINE_REPRESENTATION_OF_EXTERNAL_REFERENCE as u8 }>(
            self.unchecked_parameter::<ExternalReference>(
                InterpreterDispatchDescriptorParameterIndices::DispatchTable as i32,
            ),
            self.p().cast(),
        );
        self.accumulator.construct_with_initial_value::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
            self.parameter::<Object>(
                InterpreterDispatchDescriptorParameterIndices::Accumulator as i32,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_491_VALUE.p() }),
            ),
            self.p().cast(),
        );
        self.m().implicit_register_use = implicit_register_use::NONE;
        self.m().made_call = false;
        self.m().reloaded_frame_ptr = false;
        self.m().bytecode_array_valid = true;
        self.register_call_generation_callbacks(
            Ptr::to(
                &mut rt::scoped::<function_6>(rt::function!(move || {
                    self.call_prologue();
                }))
                .0,
            ),
            Ptr::to(
                &mut rt::scoped::<function_6>(rt::function!(move || {
                    self.call_epilogue();
                }))
                .0,
            ),
        );
        // Save the bytecode offset immediately if bytecode will make a call along
        // the critical path, or it is a return bytecode.
        if Bytecodes::makes_call_along_critical_path(bytecode) || Bytecodes::returns(bytecode) {
            self.save_bytecode_offset();
        }
    }

    pub unsafe fn destroy(&self) {
        // If the following check fails the handler does not use the
        // accumulator in the way described in the bytecode definitions in
        // bytecodes.h.
        rt::dcheck!(self.implicit_register_use == Bytecodes::get_implicit_register_use(self.bytecode));
        self.unregister_call_generation_callbacks();
        self.accumulator.destroy();
        self.dispatch_table.destroy();
        self.bytecode_offset.destroy();
        self.bytecode_array.destroy();
        self.interpreted_frame_pointer.destroy();
        CodeStubAssembler::destroy(self);
    }

    /// Returns the frame pointer for the interpreted frame of the function being
    /// interpreted.
    pub unsafe fn get_interpreted_frame_pointer(&self) -> TNode<RawPtrT> {
        if !self.interpreted_frame_pointer.is_bound() {
            self.interpreted_frame_pointer.assign(self.load_parent_frame_pointer());
        } else if Bytecodes::makes_call_along_critical_path(self.bytecode) && self.made_call && !self.reloaded_frame_ptr
        {
            self.interpreted_frame_pointer.assign(self.load_parent_frame_pointer());
            self.m().reloaded_frame_ptr = true;
        }
        self.interpreted_frame_pointer.value()
    }

    /// Returns the offset from the BytecodeArrayPointer of the current bytecode.
    pub unsafe fn bytecode_offset(&self) -> TNode<IntPtrT> {
        if Bytecodes::makes_call_along_critical_path(self.bytecode)
            && self.made_call
            && self.bytecode_offset.value().to_node_ptr()
                == self
                    .unchecked_parameter::<IntPtrT>(
                        InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                    )
                    .to_node_ptr()
        {
            self.bytecode_offset.assign(self.reload_bytecode_offset());
        }
        self.bytecode_offset.value()
    }

    /// Reload the bytecode offset from the interpreter frame.
    pub unsafe fn reload_bytecode_offset(&self) -> TNode<IntPtrT> {
        let mut offset = self.load_and_untag_register(Register::bytecode_offset());
        if self.operand_scale() != operand_scale::SINGLE {
            // Add one to the offset such that it points to the actual bytecode rather
            // than the Wide / ExtraWide prefix bytecode.
            offset = self.int_ptr_add(offset, self.int_ptr_constant(1));
        }
        offset
    }

    /// Save the bytecode offset to the interpreter frame.
    pub unsafe fn save_bytecode_offset(&self) {
        let mut bytecode_offset = self.bytecode_offset();
        if self.operand_scale() != operand_scale::SINGLE {
            // Subtract one from the bytecode_offset such that it points to the Wide /
            // ExtraWide prefix bytecode.
            bytecode_offset = self.int_ptr_sub(self.bytecode_offset(), self.int_ptr_constant(1));
        }
        let store_offset = Register::bytecode_offset().to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        let base = self.get_interpreted_frame_pointer();
        if smi_values_are32_bits() {
            let mut zero_offset = store_offset.wrapping_add(4);
            let mut payload_offset = store_offset;
            swap_mut(zero_offset.p(), payload_offset.p());
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word32,
                base.to_node_ptr(),
                self.int_ptr_constant(zero_offset as isize).to_node_ptr(),
                self.int32_constant(0).to_node_ptr(),
            );
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word32,
                base.to_node_ptr(),
                self.int_ptr_constant(payload_offset as isize).to_node_ptr(),
                self.truncate_int_ptr_to_int32(bytecode_offset).to_node_ptr(),
            );
        } else {
            self.store_full_tagged_no_write_barrier_int_ptr_t(
                base,
                self.int_ptr_constant(store_offset as isize),
                TNode::from_t_node_smi(self.smi_tag(bytecode_offset)),
            );
        }
    }

    /// Returns a pointer to the current function's BytecodeArray object.
    pub unsafe fn bytecode_array_tagged_pointer(&self) -> TNode<BytecodeArray> {
        // Force a re-load of the bytecode array after every call in case the debugger
        // has been activated.
        if !self.bytecode_array_valid {
            self.bytecode_array.assign(self.trusted_cast::<BytecodeArray, Object>(
                self.load_register_register(Register::bytecode_array()),
                c"from trusted register".p(),
                Ptr::new(rt::EMPTY.as_ptr()),
            ));
            self.m().bytecode_array_valid = true;
        }
        self.bytecode_array.value()
    }

    /// Update feedback value embedded in BytecodeArray.
    pub unsafe fn update_embedded_feedback<T: Copy, const N: i32>(
        &self,
        feedback: TNode<Smi>,
        feedback_operand_index: i32,
    ) where
        T: EncodeTable + TransitionTable,
    {
        let feedback_index_offset = self.bytecode_operand_offset(feedback_operand_index);
        CodeStubAssembler::update_embedded_feedback::<T, N>(
            self,
            feedback,
            self.bytecode_array_tagged_pointer(),
            feedback_index_offset,
        );
    }

    /// Call runtime function with |args| arguments.
    pub unsafe fn call_runtime_n<T: Copy>(
        &self,
        function_id: TNode<Uint32T>,
        context: TNode<Context>,
        args: Ptr<RegListNodePair>,
        return_count: i32,
    ) -> TNode<T> {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_runtime(bytecode));
        // Get the function entry from the function id.
        let function_table = self.reinterpret_cast::<RawPtrT>(
            self.external_constant(ExternalReference::runtime_function_table_address(self.isolate())).to_node_ptr(),
        );
        let function_offset = self.int32_mul_word32_t(
            TNode::from_t_node_uint32_t(function_id),
            TNode::from_t_node_int32_t(self.int32_constant(size_of::<RuntimeFunction>() as i32)),
        );
        let function = self.int_ptr_add_word_t(
            TNode::<WordT>::from_t_node_raw_ptr_t(function_table),
            TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(function_offset)),
        );
        let function_entry = self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            function.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(offset_of!(RuntimeFunction, entry) as isize)),
        );
        let centry = Builtins::InterpreterCEntry(return_count);
        self.call_builtin_with_3_args::<T, Word32T, IntPtrT, RawPtrT>(
            centry,
            TNode::from_t_node_context(context),
            args.reg_count(),
            args.base_reg_location(),
            function_entry,
        )
    }

    /// Returns a pointer to first entry in the interpreter dispatch table.
    pub unsafe fn dispatch_table_pointer(&self) -> TNode<ExternalReference> {
        if Bytecodes::makes_call_along_critical_path(self.bytecode)
            && self.made_call
            && self.dispatch_table.value().to_node_ptr()
                == self
                    .unchecked_parameter::<ExternalReference>(
                        InterpreterDispatchDescriptorParameterIndices::DispatchTable as i32,
                    )
                    .to_node_ptr()
        {
            self.dispatch_table
                .assign(self.external_constant(ExternalReference::interpreter_dispatch_table_address(self.isolate())));
        }
        self.dispatch_table.value()
    }

    /// Returns the accumulator value without checking whether bytecode
    /// uses it. This is intended to be used only in dispatch and in
    /// tracing as these need to bypass accumulator use validity checks.
    pub unsafe fn get_accumulator_unchecked(&self) -> TNode<Object> { self.accumulator.value() }

    /// Accumulator.
    pub unsafe fn get_accumulator(&self) -> TNode<Object> {
        rt::dcheck!(Bytecodes::reads_accumulator(self.bytecode));
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::READ_ACCUMULATOR);
        self.get_accumulator_unchecked()
    }

    pub unsafe fn set_accumulator(&self, value: TNode<Object>) {
        rt::dcheck!(Bytecodes::writes_accumulator(self.bytecode));
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
        self.accumulator.assign(value);
    }

    pub unsafe fn clobber_accumulator(&self, clobber_value: TNode<Object>) {
        rt::dcheck!(Bytecodes::clobbers_accumulator(self.bytecode));
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::CLOBBER_ACCUMULATOR);
        self.accumulator.assign(clobber_value);
    }

    /// Context.
    pub unsafe fn get_context(&self) -> TNode<Context> {
        cast!(self, self.load_register_register(Register::current_context()), Object, Context)
    }

    pub unsafe fn set_context(&self, value: TNode<Context>) {
        self.store_register(TNode::from_t_node_context(value), Register::current_context());
    }

    /// Context at |depth| in the context chain starting at |context|.
    pub unsafe fn get_context_at_depth(&self, context: TNode<Context>, depth: TNode<Uint32T>) -> TNode<Context> {
        rt::object!(
            TypedCodeAssemblerVariable<Context>,
            cur_context = TypedCodeAssemblerVariable::<Context>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_CONTEXT as u8 },
            >(context, self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            cur_depth = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(depth, self.p().cast())
        );
        rt::object!(
            context_found = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            context_search = CodeAssemblerLabel::construct_with_vars(
                self.p().cast(),
                initializer_list::of(&[cur_depth.cast(), cur_context.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Fast path if the depth is 0.
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(depth),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            context_found,
            context_search,
            BranchHint::None,
        );
        // Loop until the depth is 0.
        self.bind(context_search);
        cur_depth.assign(self.unsigned(self.int32_sub_word32_t(
            TNode::from_t_node_uint32_t(cur_depth.value()),
            TNode::from_t_node_int32_t(self.int32_constant(1)),
        )));
        cur_context.assign(cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(cur_context.value(), ContextField::PREVIOUS_INDEX as i32),
            Object,
            Context
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(cur_depth.value()),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            context_found,
            context_search,
            BranchHint::None,
        );
        self.bind(context_found);
        cur_context.value()
    }

    pub unsafe fn register_location(&self, reg_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.signed_word_t(self.int_ptr_add_word_t(
            TNode::<WordT>::from_t_node_raw_ptr_t(self.get_interpreted_frame_pointer()),
            TNode::from_t_node_int_ptr_t(self.register_frame_offset(reg_index)),
        ))
    }

    /// Operations on registers.
    pub unsafe fn register_location_register(&self, reg: Register) -> TNode<IntPtrT> {
        self.register_location(self.int_ptr_constant(reg.to_operand() as isize))
    }

    /// Returns the offset of register |index| relative to RegisterFilePointer().
    pub unsafe fn register_frame_offset(&self, index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        self.times_system_pointer_size(index)
    }

    pub unsafe fn load_register(&self, reg_index: TNode<IntPtrT>) -> TNode<Object> {
        self.load_full_tagged_with_offset(
            self.get_interpreted_frame_pointer().to_node_ptr(),
            self.register_frame_offset(reg_index),
        )
    }

    /// Loads from and stores to the interpreter register file.
    pub unsafe fn load_register_register(&self, reg: Register) -> TNode<Object> {
        self.load_full_tagged_with_offset(
            self.get_interpreted_frame_pointer().to_node_ptr(),
            self.int_ptr_constant(reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE) as isize),
        )
    }

    pub unsafe fn load_and_untag_register(&self, reg: Register) -> TNode<IntPtrT> {
        let base = self.get_interpreted_frame_pointer();
        let mut index = reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        if smi_values_are32_bits() {
            index = index.wrapping_add(4);
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(
                self.load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
                    base.to_node_ptr(),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(index as isize)),
                ),
            ))
        } else {
            self.smi_to_int_ptr(cast!(
                self,
                self.load_full_tagged_with_offset(base.to_node_ptr(), self.int_ptr_constant(index as isize)),
                Object,
                Smi
            ))
        }
    }

    pub unsafe fn load_register_at_operand_index(&self, operand_index: i32) -> TNode<Object> {
        self.load_register(self.bytecode_operand_reg(operand_index))
    }

    pub unsafe fn load_register_pair_at_operand_index(&self, operand_index: i32) -> pair<TNode<Object>, TNode<Object>> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::RegPair));
        let first_reg_index = self.bytecode_operand_reg(operand_index);
        let second_reg_index = self.next_register(first_reg_index);
        make_pair::<TNode<Object>, TNode<Object>, _, _, _, _>(
            self.load_register(first_reg_index),
            self.load_register(second_reg_index),
        )
    }

    pub unsafe fn get_register_list_at_operand_index(&self, operand_index: i32) -> RegListNodePair {
        rt::dcheck!(Bytecodes::is_register_list_operand_type(Bytecodes::get_operand_type(
            self.bytecode,
            operand_index
        )));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type(self.bytecode, operand_index.wrapping_add(1)),
            OperandType::RegCount
        ));
        let base_reg = self.register_location(self.bytecode_operand_reg(operand_index));
        let reg_count = self.bytecode_operand_count(operand_index.wrapping_add(1));
        RegListNodePair::new(base_reg, TNode::from_t_node_uint32_t(reg_count))
    }

    pub unsafe fn load_register_from_register_list(&self, reg_list: Ptr<RegListNodePair>, index: i32) -> TNode<Object> {
        let location = self.register_location_in_register_list(reg_list, index);
        self.load_full_tagged(location.to_node_ptr())
    }

    pub unsafe fn store_register_from_register_list(
        &self,
        value: TNode<Object>,
        reg_list: Ptr<RegListNodePair>,
        index: TNode<IntPtrT>,
    ) {
        let location = self.signed_word_t(TNode::from_t_node_int_ptr_t(
            self.int_ptr_sub(reg_list.base_reg_location(), self.register_frame_offset(index)),
        ));
        self.store_full_tagged_no_write_barrier_int_ptr_t(
            self.reinterpret_cast::<RawPtrT>(location.to_node_ptr()),
            self.int_ptr_constant(0),
            value,
        );
    }

    pub unsafe fn register_location_in_register_list(
        &self,
        reg_list: Ptr<RegListNodePair>,
        index: i32,
    ) -> TNode<IntPtrT> {
        let offset = self.register_frame_offset(self.int_ptr_constant(index as isize));
        // Register indexes are negative, so subtract index from base location to get
        // location.
        self.signed_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_sub(reg_list.base_reg_location(), offset)))
    }

    pub unsafe fn store_register(&self, value: TNode<Object>, reg: Register) {
        self.store_full_tagged_no_write_barrier_int_ptr_t(
            self.get_interpreted_frame_pointer(),
            self.int_ptr_constant(reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE) as isize),
            value,
        );
    }

    pub unsafe fn store_register_int_ptr_t(&self, value: TNode<Object>, reg_index: TNode<IntPtrT>) {
        self.store_full_tagged_no_write_barrier_int_ptr_t(
            self.get_interpreted_frame_pointer(),
            self.register_frame_offset(reg_index),
            value,
        );
    }

    pub unsafe fn store_register_for_short_star(&self, value: TNode<Object>, opcode: TNode<WordT>) {
        rt::dcheck!(Bytecodes::is_short_star(self.bytecode));
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_SHORT_STAR);
        // Compute the constant that we can add to a Bytecode value to map the range
        // [Bytecode::Star15, Bytecode::Star0] to the range
        // [Register(15).to_operand(), Register(0).to_operand()].
        let short_star_to_operand: i32 = -222;
        // Make sure the values count in the right direction.
        let offset = self.int_ptr_add(
            self.register_frame_offset(self.signed_word_t(opcode)),
            self.int_ptr_constant((short_star_to_operand * SYSTEM_POINTER_SIZE) as isize),
        );
        self.store_full_tagged_no_write_barrier_int_ptr_t(self.get_interpreted_frame_pointer(), offset, value);
    }

    pub unsafe fn store_register_at_operand_index(&self, value: TNode<Object>, operand_index: i32) {
        self.store_register_int_ptr_t(value, self.bytecode_operand_reg(operand_index));
    }

    pub unsafe fn store_register_pair_at_operand_index(
        &self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        operand_index: i32,
    ) {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::RegOutPair));
        let first_reg_index = self.bytecode_operand_reg(operand_index);
        self.store_register_int_ptr_t(value1, first_reg_index);
        let second_reg_index = self.next_register(first_reg_index);
        self.store_register_int_ptr_t(value2, second_reg_index);
    }

    pub unsafe fn store_register_triple_at_operand_index(
        &self,
        value1: TNode<Object>,
        value2: TNode<Object>,
        value3: TNode<Object>,
        operand_index: i32,
    ) {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::RegOutTriple));
        let first_reg_index = self.bytecode_operand_reg(operand_index);
        self.store_register_int_ptr_t(value1, first_reg_index);
        let second_reg_index = self.next_register(first_reg_index);
        self.store_register_int_ptr_t(value2, second_reg_index);
        let third_reg_index = self.next_register(second_reg_index);
        self.store_register_int_ptr_t(value3, third_reg_index);
    }

    pub unsafe fn next_register(&self, reg_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // Register indexes are negative, so the next index is minus one.
        self.signed_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_add(reg_index, self.int_ptr_constant(-1))))
    }

    /// Returns the offset of an operand relative to the current bytecode offset.
    pub unsafe fn operand_offset(&self, operand_index: i32) -> TNode<IntPtrT> {
        self.int_ptr_constant(Bytecodes::get_operand_offset(self.bytecode, operand_index, self.operand_scale()) as isize)
    }

    /// Returns zero- or sign-extended to word32 value of the operand.
    pub unsafe fn bytecode_operand_unsigned_byte(&self, operand_index: i32) -> TNode<Uint8T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale()),
            OperandSize::Byte
        ));
        let operand_offset = self.operand_offset(operand_index);
        self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
            self.bytecode_array_tagged_pointer().to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_add(self.bytecode_offset(), operand_offset)),
        )
    }

    pub unsafe fn bytecode_operand_signed_byte(&self, operand_index: i32) -> TNode<Int8T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale()),
            OperandSize::Byte
        ));
        let operand_offset = self.operand_offset(operand_index);
        self.load_with_offset::<Int8T, MachineTypeOf<Int8T>>(
            self.bytecode_array_tagged_pointer().to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_add(self.bytecode_offset(), operand_offset)),
        )
    }

    /// Returns a value built from an sequence of bytes in the bytecode
    /// array starting at |relative_offset| from the current bytecode.
    /// The |result_type| determines the size and signedness.  of the
    /// value read. This method should only be used on architectures that
    /// do not support unaligned memory accesses.
    pub unsafe fn bytecode_operand_read_unaligned(
        &self,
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
        rt::construct_array(bytes.p().cast::<TNode<Word32T>>(), rt::len(bytes.p()), |e_1| {
            *e_1.m() = TNode::<Word32T>::new()
        });
        for i in 0..count {
            let machine_type: MachineType = if i == 0 { msb_type } else { MachineType::Uint8() };
            let offset =
                self.int_ptr_constant(relative_offset.wrapping_add(msb_offset).wrapping_add(i * step) as isize);
            let array_offset = self.int_ptr_add(self.bytecode_offset(), offset);
            *bytes.p().cast::<TNode<Word32T>>().offset(i as isize).m() =
                self.unchecked_cast::<Word32T>(self.load_machine_type_with_offset(
                    machine_type,
                    self.bytecode_array_tagged_pointer().to_node_ptr(),
                    array_offset.to_node_ptr(),
                ));
        }
        // Pack LSB to MSB.
        count = count.wrapping_sub(1);
        let mut result = *bytes.p().cast::<TNode<Word32T>>().offset(count as isize);
        let mut i: i32 = 1;
        while {
            count = count.wrapping_sub(1);
            count
        } >= 0
        {
            let shift = self.int32_constant(i.wrapping_mul(BITS_PER_BYTE));
            let value = self.word32_shl_word32_t(
                *bytes.p().cast::<TNode<Word32T>>().offset(count as isize),
                TNode::from_t_node_int32_t(shift),
            );
            result = self.word32_or_word32_t(value, result);
            i = i.wrapping_add(1);
        }
        result
    }
}

pub const MAX_COUNT: i32 = 4;

impl InterpreterAssembler {
    pub unsafe fn bytecode_operand_unsigned_short(&self, operand_index: i32) -> TNode<Uint16T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale()),
            OperandSize::Short
        ));
        let operand_offset = Bytecodes::get_operand_offset(self.bytecode, operand_index, self.operand_scale());
        if Self::target_supports_unaligned_access() {
            self.load_with_offset::<Uint16T, MachineTypeOf<Uint16T>>(
                self.bytecode_array_tagged_pointer().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_add(self.bytecode_offset(), self.int_ptr_constant(operand_offset as isize)),
                ),
            )
        } else {
            self.unchecked_cast_t_node::<Uint16T, Word32T>(
                self.bytecode_operand_read_unaligned(operand_offset, MachineType::Uint16()),
            )
        }
    }

    pub unsafe fn bytecode_operand_signed_short(&self, operand_index: i32) -> TNode<Int16T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale()),
            OperandSize::Short
        ));
        let operand_offset = Bytecodes::get_operand_offset(self.bytecode, operand_index, self.operand_scale());
        if Self::target_supports_unaligned_access() {
            self.load_with_offset::<Int16T, MachineTypeOf<Int16T>>(
                self.bytecode_array_tagged_pointer().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_add(self.bytecode_offset(), self.int_ptr_constant(operand_offset as isize)),
                ),
            )
        } else {
            self.unchecked_cast_t_node::<Int16T, Word32T>(
                self.bytecode_operand_read_unaligned(operand_offset, MachineType::Int16()),
            )
        }
    }

    pub unsafe fn bytecode_operand_unsigned_quad(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale()),
            OperandSize::Quad
        ));
        let operand_offset = Bytecodes::get_operand_offset(self.bytecode, operand_index, self.operand_scale());
        if Self::target_supports_unaligned_access() {
            self.load_with_offset::<Uint32T, MachineTypeOf<Uint32T>>(
                self.bytecode_array_tagged_pointer().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_add(self.bytecode_offset(), self.int_ptr_constant(operand_offset as isize)),
                ),
            )
        } else {
            self.unchecked_cast_t_node::<Uint32T, Word32T>(
                self.bytecode_operand_read_unaligned(operand_offset, MachineType::Uint32()),
            )
        }
    }

    pub unsafe fn bytecode_operand_signed_quad(&self, operand_index: i32) -> TNode<Int32T> {
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.bytecode));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale()),
            OperandSize::Quad
        ));
        let operand_offset = Bytecodes::get_operand_offset(self.bytecode, operand_index, self.operand_scale());
        if Self::target_supports_unaligned_access() {
            self.load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
                self.bytecode_array_tagged_pointer().to_node_ptr(),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_add(self.bytecode_offset(), self.int_ptr_constant(operand_offset as isize)),
                ),
            )
        } else {
            self.unchecked_cast_t_node::<Int32T, Word32T>(
                self.bytecode_operand_read_unaligned(operand_offset, MachineType::Int32()),
            )
        }
    }

    /// Returns zero- or sign-extended to word32 value of the operand of
    /// given size.
    pub unsafe fn bytecode_signed_operand(&self, operand_index: i32, operand_size: OperandSize) -> TNode<Int32T> {
        rt::dcheck!(!Bytecodes::is_unsigned_operand_type(Bytecodes::get_operand_type(self.bytecode, operand_index)));
        match operand_size {
            OperandSize::Byte => TNode::<Int32T>::from_t_node_int8_t(self.bytecode_operand_signed_byte(operand_index)),
            OperandSize::Short => {
                TNode::<Int32T>::from_t_node_int16_t(self.bytecode_operand_signed_short(operand_index))
            }
            OperandSize::Quad => self.bytecode_operand_signed_quad(operand_index),
            OperandSize::None => unreachable!(),
        }
    }

    pub unsafe fn bytecode_unsigned_operand(&self, operand_index: i32, operand_size: OperandSize) -> TNode<Uint32T> {
        rt::dcheck!(Bytecodes::is_unsigned_operand_type(Bytecodes::get_operand_type(self.bytecode, operand_index)));
        match operand_size {
            OperandSize::Byte => {
                TNode::<Uint32T>::from_t_node_uint8_t(self.bytecode_operand_unsigned_byte(operand_index))
            }
            OperandSize::Short => {
                TNode::<Uint32T>::from_t_node_uint16_t(self.bytecode_operand_unsigned_short(operand_index))
            }
            OperandSize::Quad => self.bytecode_operand_unsigned_quad(operand_index),
            OperandSize::None => unreachable!(),
        }
    }

    /// Returns the 32-bit unsigned count immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_count(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::RegCount));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned flag for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_flag8(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::Flag8));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        rt::dcheck!(matches!(operand_size, OperandSize::Byte));
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned 2-byte flag for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_flag16(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::Flag16));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        rt::dcheck!(matches!(operand_size, OperandSize::Short));
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_u_imm(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::UImm));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the word-size unsigned immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_u_imm_word(&self, operand_index: i32) -> TNode<UintPtrT> {
        self.change_uint32_to_word(TNode::from_t_node_uint32_t(self.bytecode_operand_u_imm(operand_index)))
    }

    /// Returns the unsigned smi immediate for bytecode operand |operand_index| in
    /// the current bytecode.
    pub unsafe fn bytecode_operand_u_imm_smi(&self, operand_index: i32) -> TNode<Smi> {
        self.smi_from_uint32(self.bytecode_operand_u_imm(operand_index))
    }

    /// Returns the 32-bit signed immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_imm(&self, operand_index: i32) -> TNode<Int32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::Imm));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.bytecode_signed_operand(operand_index, operand_size)
    }

    /// Returns the word-size signed immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_imm_int_ptr(&self, operand_index: i32) -> TNode<IntPtrT> {
        self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.bytecode_operand_imm(operand_index)))
    }

    /// Returns the smi immediate for bytecode operand |operand_index| in the
    /// current bytecode.
    pub unsafe fn bytecode_operand_imm_smi(&self, operand_index: i32) -> TNode<Smi> {
        self.smi_from_int32(self.bytecode_operand_imm(operand_index))
    }

    /// Returns the word zero-extended index immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_constant_pool_index(&self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type(self.bytecode, operand_index),
            OperandType::ConstantPoolIndex
        ));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.bytecode_unsigned_operand(operand_index, operand_size),
        ))
    }

    pub unsafe fn bytecode_operand_feedback_slot(&self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::FeedbackSlot));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.bytecode_unsigned_operand(operand_index, operand_size),
        ))
    }

    pub unsafe fn bytecode_operand_context_slot(&self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::ContextSlot));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.bytecode_unsigned_operand(operand_index, operand_size),
        ))
    }

    pub unsafe fn bytecode_operand_coverage_slot(&self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::CoverageSlot));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.bytecode_unsigned_operand(operand_index, operand_size),
        ))
    }

    /// Returns the smi index immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_constant_pool_index_smi(&self, operand_index: i32) -> TNode<Smi> {
        self.smi_tag(
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_constant_pool_index(operand_index))),
        )
    }

    pub unsafe fn bytecode_operand_feedback_slot_smi(&self, operand_index: i32) -> TNode<Smi> {
        self.smi_tag(
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_feedback_slot(operand_index))),
        )
    }

    pub unsafe fn bytecode_operand_context_slot_smi(&self, operand_index: i32) -> TNode<Smi> {
        self.smi_tag(
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(operand_index))),
        )
    }

    pub unsafe fn bytecode_operand_coverage_slot_smi(&self, operand_index: i32) -> TNode<Smi> {
        self.smi_tag(
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_coverage_slot(operand_index))),
        )
    }

    /// Returns the TaggedIndex immediate for bytecode operand |operand_index|
    /// in the current bytecode.
    pub unsafe fn bytecode_operand_constant_pool_index_tagged_index(&self, operand_index: i32) -> TNode<TaggedIndex> {
        let index =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_constant_pool_index(operand_index)));
        self.int_ptr_to_tagged_index(index)
    }

    pub unsafe fn bytecode_operand_feedback_slot_tagged_index(&self, operand_index: i32) -> TNode<TaggedIndex> {
        let index =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_feedback_slot(operand_index)));
        self.int_ptr_to_tagged_index(index)
    }

    pub unsafe fn bytecode_operand_context_slot_tagged_index(&self, operand_index: i32) -> TNode<TaggedIndex> {
        let index =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_context_slot(operand_index)));
        self.int_ptr_to_tagged_index(index)
    }

    pub unsafe fn bytecode_operand_coverage_slot_tagged_index(&self, operand_index: i32) -> TNode<TaggedIndex> {
        let index =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_coverage_slot(operand_index)));
        self.int_ptr_to_tagged_index(index)
    }

    /// Returns the 32-bit unsigned abort reason immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_abort_reason(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::AbortReason));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the 32-bit unsigned 2-byte embedded feedback for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_embedded_feedback(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::EmbeddedFeedback));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        rt::dcheck!(matches!(operand_size, OperandSize::Byte));
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the word-size sign-extended register index for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_reg(&self, operand_index: i32) -> TNode<IntPtrT> {
        rt::dcheck!(Bytecodes::is_register_operand_type(Bytecodes::get_operand_type(self.bytecode, operand_index)));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(
            self.bytecode_signed_operand(operand_index, operand_size),
        ))
    }

    /// Returns the 32-bit unsigned runtime id immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_runtime_id(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::RuntimeId));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        rt::dcheck!(matches!(operand_size, OperandSize::Short));
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the word zero-extended native context index immediate for bytecode
    /// operand |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_native_context_index(&self, operand_index: i32) -> TNode<UintPtrT> {
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type(self.bytecode, operand_index),
            OperandType::NativeContextIndex
        ));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.bytecode_unsigned_operand(operand_index, operand_size),
        ))
    }

    /// Returns the 32-bit unsigned intrinsic id immediate for bytecode operand
    /// |operand_index| in the current bytecode.
    pub unsafe fn bytecode_operand_intrinsic_id(&self, operand_index: i32) -> TNode<Uint32T> {
        rt::dcheck!(matches!(Bytecodes::get_operand_type(self.bytecode, operand_index), OperandType::IntrinsicId));
        let operand_size = Bytecodes::get_operand_size(self.bytecode, operand_index, self.operand_scale());
        rt::dcheck!(matches!(operand_size, OperandSize::Byte));
        self.bytecode_unsigned_operand(operand_index, operand_size)
    }

    /// Returns the word-size signed bytecode offset of the operand at
    /// |operand_index|.
    pub unsafe fn bytecode_operand_offset(&self, operand_index: i32) -> TNode<IntPtrT> {
        self.int_ptr_add(self.bytecode_offset(), self.operand_offset(operand_index))
    }

    /// Load constant at |index| in the constant pool.
    pub unsafe fn load_constant_pool_entry(&self, index: TNode<WordT>) -> TNode<Object> {
        let constant_pool = self.load_protected_pointer_field::<TrustedFixedArray>(
            TNode::from_t_node_bytecode_array(self.bytecode_array_tagged_pointer()),
            offset_of!(BytecodeArray, constant_pool) as i32,
        );
        cast!(
            self,
            self.load_array_element_i32::<TrustedFixedArray, IntPtrT, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
                constant_pool,
                TrustedFixedArray::offset_of_data_start(),
                self.unchecked_cast_t_node::<IntPtrT, WordT>(index),
                0
            ),
            MaybeObject,
            Object
        )
    }

    /// Load and untag constant at |index| in the constant pool.
    pub unsafe fn load_and_untag_constant_pool_entry(&self, index: TNode<WordT>) -> TNode<IntPtrT> {
        self.smi_untag(cast!(self, self.load_constant_pool_entry(index), Object, Smi))
    }

    /// Load constant at the index specified in operand |operand_index| from the
    /// constant pool.
    pub unsafe fn load_constant_pool_entry_at_operand_index(&self, operand_index: i32) -> TNode<Object> {
        let index = self.bytecode_operand_constant_pool_index(operand_index);
        self.load_constant_pool_entry(TNode::from_t_node_uint_ptr_t(index))
    }

    /// Load and untag constant at the index specified in operand |operand_index|
    /// from the constant pool.
    pub unsafe fn load_and_untag_constant_pool_entry_at_operand_index(&self, operand_index: i32) -> TNode<IntPtrT> {
        self.smi_untag(cast!(self, self.load_constant_pool_entry_at_operand_index(operand_index), Object, Smi))
    }

    pub unsafe fn load_function_closure(&self) -> TNode<JSFunction> {
        cast!(self, self.load_register_register(Register::function_closure()), Object, JSFunction)
    }

    /// Load the FeedbackVector for the current function. The returned node could
    /// be undefined.
    pub unsafe fn load_feedback_vector(&self) -> TNode<Union<FeedbackVector, Undefined>> {
        cast!(self, self.load_register_register(Register::feedback_vector()), Object, Union<FeedbackVector, Undefined>)
    }

    /// Saves and restores interpreter bytecode offset to the interpreter stack
    /// frame when performing a call.
    pub unsafe fn call_prologue(&self) {
        if !Bytecodes::makes_call_along_critical_path(self.bytecode) {
            // Bytecodes that make a call along the critical path save the bytecode
            // offset in the bytecode handler's prologue. For other bytecodes, if
            // there are multiple calls in the bytecode handler, you need to spill
            // before each of them, unless save_bytecode_offset has explicitly been called
            // in a path that dominates _all_ of those calls (which we don't track).
            self.save_bytecode_offset();
        }
        self.m().bytecode_array_valid = false;
        self.m().made_call = true;
    }

    pub unsafe fn call_epilogue(&self) {}

    /// Call JSFunction or Callable |function| with |args| arguments, possibly
    /// including the receiver depending on |receiver_mode|. After the call returns
    /// directly dispatches to the next bytecode.
    pub unsafe fn call_js_and_dispatch(
        &self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        args: Ptr<RegListNodePair>,
        receiver_mode: ConvertReceiverMode,
    ) {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path(self.bytecode));
        rt::dcheck!(
            Bytecodes::is_call_or_construct(self.bytecode) || matches!(self.bytecode, Bytecode::InvokeIntrinsic)
        );
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let mut args_count = args.reg_count();
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // Add receiver. It is not included in args as it is implicit.
            args_count = self
                .int32_add_word32_t(args_count, TNode::from_t_node_int32_t(self.int32_constant(kJSArgcReceiverSlots)));
        }
        let builtin = Builtins::InterpreterPushArgsThenCall(receiver_mode, InterpreterPushArgsMode::Other);
        self.tail_call_builtin_then_bytecode_dispatch::<Word32T, IntPtrT, JSAny>(
            builtin,
            context.to_node_ptr(),
            args_count,
            args.base_reg_location(),
            function,
        );
        // TailCallStubThenDispatch updates accumulator with result.
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    /// Call JSFunction or Callable |function| with |arg_count| arguments (not
    /// including receiver) passed as |args|, possibly including the receiver
    /// depending on |receiver_mode|. After the call returns directly dispatches to
    /// the next bytecode.
    pub unsafe fn call_js_and_dispatch_word32_t(
        &self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        mut arg_count: TNode<Word32T>,
        receiver_mode: ConvertReceiverMode,
    ) {
        // DCHECK(Bytecodes::makes_call_along_critical_path(bytecode));
        // DCHECK(Bytecodes::is_call_or_construct(bytecode) || bytecode == Bytecode::InvokeIntrinsic);
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), receiver_mode);
        let builtin = Builtins::Call(receiver_mode);
        arg_count = self.js_parameter_count(arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            self.tail_call_builtin_then_bytecode_dispatch::<JSAny, Word32T, ReadOnly<Undefined>>(
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                self.undefined_constant(),
            );
        } else {
            self.tail_call_builtin_then_bytecode_dispatch_word32_t(builtin, context.to_node_ptr(), function, arg_count);
        }
        // TailCallStubThenDispatch updates accumulator with result.
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    pub unsafe fn call_js_and_dispatch_word32_t_with_3_args(
        &self,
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
        arg_count = self.js_parameter_count(arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            self.tail_call_builtin_then_bytecode_dispatch_object(
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                self.undefined_constant(),
                args,
                args_2,
                args_3,
            );
        } else {
            self.tail_call_builtin_then_bytecode_dispatch_builtin::<Object>(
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
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    pub unsafe fn call_js_and_dispatch_word32_t_with_2_args(
        &self,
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
        arg_count = self.js_parameter_count(arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            self.tail_call_builtin_then_bytecode_dispatch_builtin::<ReadOnly<Undefined>>(
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                self.undefined_constant(),
                args,
                args_2,
            );
        } else {
            self.tail_call_builtin_then_bytecode_dispatch_node::<Object>(
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                args,
                args_2,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    pub unsafe fn call_js_and_dispatch_word32_t_with_arg(
        &self,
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
        arg_count = self.js_parameter_count(arg_count);
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The first argument parameter (the receiver) is implied to be undefined.
            self.tail_call_builtin_then_bytecode_dispatch_node::<ReadOnly<Undefined>>(
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                self.undefined_constant(),
                args,
            );
        } else {
            self.tail_call_builtin_then_bytecode_dispatch::<JSAny, Word32T, Object>(
                builtin,
                context.to_node_ptr(),
                function,
                arg_count,
                args,
            );
        }
        // TailCallStubThenDispatch updates accumulator with result.
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }

    /// Call JSFunction or Callable |function| with |args|
    /// arguments (not including receiver), and the final argument being spread.
    /// After the call returns directly dispatches to the next bytecode.
    pub unsafe fn call_js_with_spread_and_dispatch(
        &self,
        function: TNode<JSAny>,
        context: TNode<Context>,
        args: Ptr<RegListNodePair>,
        slot_id: TNode<UintPtrT>,
    ) {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path(self.bytecode));
        // DCHECK_EQ(Bytecodes::GetReceiverMode(bytecode), ConvertReceiverMode::kAny);
        let maybe_feedback_vector = self.load_feedback_vector();
        rt::object!(
            function_3<TNode<JSAny>>,
            receiver = function_3::<TNode<JSAny>>::construct::<CallJSWithSpreadAndDispatchClosure>(
                CallJSWithSpreadAndDispatchClosure { this_: self.p() }
            )
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            function,
            Ptr::to(&mut rt::scoped(function_3::new_copy(receiver)).0),
            context,
            maybe_feedback_vector,
            slot_id,
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"call using CallWithSpread builtin".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1651_VALUE.p() }),
        ));
        let builtin =
            Builtins::InterpreterPushArgsThenCall(ConvertReceiverMode::Any, InterpreterPushArgsMode::WithFinalSpread);
        let args_count = args.reg_count();
        self.tail_call_builtin_then_bytecode_dispatch::<Word32T, IntPtrT, JSAny>(
            builtin,
            context.to_node_ptr(),
            args_count,
            args.base_reg_location(),
            function,
        );
        // TailCallStubThenDispatch updates accumulator with result.
        self.m().implicit_register_use = bitor(self.implicit_register_use, implicit_register_use::WRITE_ACCUMULATOR);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallJSWithSpreadAndDispatchClosure {
    pub this_: Ptr<InterpreterAssembler>,
}

impl CallJSWithSpreadAndDispatchClosure {
    #[inline]
    pub unsafe fn call(&self) -> CodeAssemblerCheckedNode<Object, true> {
        cast!(self, self.this_.load_register_at_operand_index(1))
    }
}

impl InterpreterAssembler {
    /// Call constructor |target| with |args| arguments (not including receiver).
    /// The |new_target| is the same as the |target| for the new keyword, but
    /// differs for the super keyword.
    pub unsafe fn construct_js_any(
        &self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        args: Ptr<RegListNodePair>,
        slot_id: TNode<UintPtrT>,
        maybe_feedback_vector: TNode<Union<FeedbackVector, Undefined>>,
    ) -> TNode<Object> {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path(self.bytecode));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            var_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(self.p().cast())
        );
        rt::object!(
            return_result = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            try_fast_construct = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            construct_generic = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            construct_array = CodeAssemblerLabel::construct_with_merged_variable(
                self.p().cast(),
                var_site.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let args_count = self.js_parameter_count(args.reg_count());
        // TODO(42200059): Propagate TaggedIndex usage.
        self.base_torque_generated_exported_macros_assembler.CollectConstructFeedback(
            context,
            target,
            new_target,
            maybe_feedback_vector,
            self.int_ptr_to_tagged_index(self.signed_word_t(TNode::from_t_node_uint_ptr_t(slot_id))),
            UpdateFeedbackMode::OptionalFeedback,
            try_fast_construct,
            construct_array,
            var_site,
        );
        self.bind(try_fast_construct);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"call using FastConstruct builtin".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1389_VALUE.p() }),
        ));
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(target))),
            construct_generic,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_js_function(cast!(self, target, JSAny, HeapObject))),
            construct_generic,
            GotoHint::None,
        );
        var_result.assign(
            self.call_builtin_with_5_args::<Object, Word32T, IntPtrT, JSAny, JSAny, ReadOnly<Undefined>>(
                builtin::InterpreterPushArgsThenFastConstructFunction,
                TNode::from_t_node_context(context),
                args_count,
                args.base_reg_location(),
                target,
                new_target,
                self.undefined_constant(),
            ),
        );
        self.goto(return_result);
        self.bind(construct_generic);
        // TODO(bmeurer): Remove the generic type_info parameter from the Construct.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"call using Construct builtin".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1787_VALUE.p() }),
        ));
        let builtin = Builtins::InterpreterPushArgsThenConstruct(InterpreterPushArgsMode::Other);
        var_result.assign(
            self.call_builtin_with_5_args::<Object, Word32T, IntPtrT, JSAny, JSAny, ReadOnly<Undefined>>(
                builtin,
                TNode::from_t_node_context(context),
                args_count,
                args.base_reg_location(),
                target,
                new_target,
                self.undefined_constant(),
            ),
        );
        self.goto(return_result);
        self.bind(construct_array);
        // TODO(bmeurer): Introduce a dedicated builtin to deal with the Array
        // constructor feedback collection inside of Ignition.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"call using ConstructArray builtin".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1290_VALUE.p() }),
        ));
        let builtin = Builtins::InterpreterPushArgsThenConstruct(InterpreterPushArgsMode::ArrayFunction);
        var_result.assign(self.call_builtin_with_5_args::<Object, Word32T, IntPtrT, JSAny, JSAny, AllocationSite>(
            builtin,
            TNode::from_t_node_context(context),
            args_count,
            args.base_reg_location(),
            target,
            new_target,
            var_site.value(),
        ));
        self.goto(return_result);
        self.bind(return_result);
        var_result.value()
    }

    /// Call constructor |target| with |args| arguments (not including
    /// receiver). The last argument is always a spread. The |new_target| is the
    /// same as the |target| for the new keyword, but differs for the super
    /// keyword.
    pub unsafe fn construct_with_spread(
        &self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        args: Ptr<RegListNodePair>,
        slot_id: TNode<UintPtrT>,
    ) -> TNode<Object> {
        // TODO(bmeurer): Unify this with the Construct bytecode feedback
        // above once we have a way to pass the AllocationSite to the Array
        // constructor _and_ spread the last argument at the same time.
        rt::dcheck!(Bytecodes::makes_call_along_critical_path(self.bytecode));
        // TODO(syg): Is the feedback collection logic here the same as
        // CollectConstructFeedback?
        rt::object!(extra_checks = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        rt::object!(construct = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let maybe_feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1596_VALUE.p() }),
            )),
            construct,
            GotoHint::None,
        );
        let feedback_vector = cast!(self, maybe_feedback_vector, HeapObject, FeedbackVector);
        // Increment the call count.
        self.increment_call_count(feedback_vector, slot_id);
        // Check if we have monomorphic {new_target} feedback already.
        let feedback = cast!(
            self,
            self.load_feedback_vector_slot::<UintPtrT>(feedback_vector, slot_id, 0),
            MaybeObject,
            HeapObjectReference
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_weak_reference_to_object(
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_js_any(new_target),
            )),
            construct,
            extra_checks,
            BranchHint::None,
        );
        self.bind(extra_checks);
        {
            rt::object!(
                check_initialized = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                initialize = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                mark_megamorphic = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            // Check if it is a megamorphic {new_target}.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"check if megamorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1419_VALUE.p() }),
            ));
            let is_megamorphic = self.tagged_equal(
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_symbol(self.heap_constant_no_hole::<Symbol, Handle_2<Symbol>>(
                    FeedbackVector::megamorphic_sentinel(self.isolate()),
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1837_VALUE.p() }),
            );
            self.goto_if(TNode::from_t_node(is_megamorphic), construct, GotoHint::None);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"check if weak reference".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1897_VALUE.p() }),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.is_weak_or_cleared_heap_object_reference(feedback)),
                check_initialized,
                GotoHint::None,
            );
            // If the weak reference is cleared, we have a new chance to become
            // monomorphic.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"check if weak reference is cleared".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_279_VALUE.p() }),
            ));
            self.branch_integral_t(
                TNode::from_t_node(self.is_cleared(TNode::from_t_node_heap_object_reference(feedback))),
                initialize,
                mark_megamorphic,
                BranchHint::None,
            );
            self.bind(check_initialized);
            // Check if it is uninitialized.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"check if uninitialized".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_78_VALUE.p() }),
            ));
            let is_uninitialized = self.tagged_equal(
                TNode::from_t_node_heap_object_reference(feedback),
                TNode::from_t_node_symbol_read_only(self.uninitialized_symbol_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1167_VALUE.p() }),
            );
            self.branch_integral_t(
                TNode::from_t_node(is_uninitialized),
                initialize,
                mark_megamorphic,
                BranchHint::None,
            );
            self.bind(initialize);
            {
                self.comment_message_with_source_location(MessageWithSourceLocation::new(
                    c"check if function in same native context".p(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2016_VALUE.p() }),
                ));
                self.goto_if(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(new_target))),
                    mark_megamorphic,
                    GotoHint::None,
                );
                // Check if the {new_target} is a JSFunction or JSBoundFunction
                // in the current native context.
                rt::object!(
                    TypedCodeAssemblerVariable<HeapObject>,
                    var_current = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                    >(cast!(self, new_target, JSAny, HeapObject), self.p().cast())
                );
                rt::object!(
                    loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                        self.p().cast(),
                        var_current.cast(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    done_loop = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                );
                self.goto(loop_);
                self.bind(loop_);
                {
                    rt::object!(
                        if_boundfunction =
                            CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                    );
                    rt::object!(
                        if_function =
                            CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
                    );
                    let current = var_current.value();
                    let current_instance_type = self.load_instance_type(current);
                    self.goto_if(
                        TNode::from_t_node(self.instance_type_equal(
                            TNode::from_t_node_uint16_t(current_instance_type),
                            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
                        )),
                        if_boundfunction,
                        GotoHint::None,
                    );
                    self.branch_integral_t(
                        TNode::from_t_node(
                            self.is_js_function_instance_type(TNode::from_t_node_uint16_t(current_instance_type)),
                        ),
                        if_function,
                        mark_megamorphic,
                        BranchHint::None,
                    );
                    self.bind(if_function);
                    // Check that the JSFunction {current} is in the current native
                    // context.
                    let current_context = cast!(
                        self,
                        self.load_object_field(current, offset_of!(JSFunction, context) as i32),
                        Object,
                        Context
                    );
                    let current_native_context = self.load_native_context(current_context);
                    self.branch_integral_t(
                        TNode::from_t_node(self.tagged_equal(
                            TNode::from_t_node_native_context(self.load_native_context(context)),
                            TNode::from_t_node_native_context(current_native_context),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2076_VALUE.p() }),
                        )),
                        done_loop,
                        mark_megamorphic,
                        BranchHint::None,
                    );
                    self.bind(if_boundfunction);
                    // Continue with the [[BoundTargetFunction]] of {current}.
                    var_current.assign(self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                        current,
                        offset_of!(JSBoundFunction, bound_target_function) as i32,
                    ));
                    self.goto(loop_);
                }
                self.bind(done_loop);
                self.store_weak_reference_in_feedback_vector(
                    feedback_vector,
                    slot_id,
                    cast!(self, new_target, JSAny, HeapObject),
                    0,
                );
                self.report_feedback_update(feedback_vector, slot_id, c"ConstructWithSpread:Initialize".p());
                self.goto(construct);
            }
            self.bind(mark_megamorphic);
            // megamorphic_sentinel is an immortal immovable object so
            // write-barrier is not needed.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"transition to megamorphic".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_464_VALUE.p() }),
            ));
            rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::KmegamorphicSymbol));
            self.store_feedback_vector_slot(
                feedback_vector,
                slot_id,
                TNode::from_t_node_symbol(self.heap_constant_no_hole::<Symbol, Handle_2<Symbol>>(
                    FeedbackVector::megamorphic_sentinel(self.isolate()),
                )),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
                0,
            );
            self.report_feedback_update(feedback_vector, slot_id, c"ConstructWithSpread:TransitionMegamorphic".p());
            self.goto(construct);
        }
        self.bind(construct);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"call using ConstructWithSpread builtin".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_351_VALUE.p() }),
        ));
        let builtin = Builtins::InterpreterPushArgsThenConstruct(InterpreterPushArgsMode::WithFinalSpread);
        let args_count = self.js_parameter_count(args.reg_count());
        self.call_builtin_with_5_args::<Object, Word32T, IntPtrT, JSAny, JSAny, ReadOnly<Undefined>>(
            builtin,
            TNode::from_t_node_context(context),
            args_count,
            args.base_reg_location(),
            target,
            new_target,
            self.undefined_constant(),
        )
    }

    /// Call constructor |target|, forwarding all arguments in the current JS
    /// frame.
    /// TODO(v8:13249): Add a FastConstruct variant to avoid pushing arguments twice
    /// (once here, and once again in construct stub).
    pub unsafe fn construct_forward_all_args(
        &self,
        target: TNode<JSAny>,
        context: TNode<Context>,
        new_target: TNode<JSAny>,
        slot_id: TNode<TaggedIndex>,
    ) -> TNode<Object> {
        rt::dcheck!(Bytecodes::makes_call_along_critical_path(self.bytecode));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_result = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<AllocationSite>,
            var_site = TypedCodeAssemblerVariable::<AllocationSite>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_ALLOCATION_SITE as u8 },
            >(self.p().cast())
        );
        rt::object!(construct = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let maybe_feedback_vector = self.load_feedback_vector();
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_feedback_vector_union(maybe_feedback_vector),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_259_VALUE.p() }),
            )),
            construct,
            GotoHint::None,
        );
        self.base_torque_generated_exported_macros_assembler.CollectConstructFeedback(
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
        self.bind(construct);
        self.call_builtin_with_2_args::<Object, JSAny, JSAny>(
            builtin::InterpreterForwardAllArgsThenConstruct,
            TNode::from_t_node_context(context),
            target,
            new_target,
        )
    }

    /// Adjusts the interrupt budget by the provided weight. Returns the new
    /// budget.
    pub unsafe fn update_interrupt_budget(&self, weight: TNode<Int32T>) -> TNode<Int32T> {
        let function = self.load_function_closure();
        let feedback_cell = self.load_object_field_as::<FeedbackCell, MachineTypeOf_2<FeedbackCell>>(
            TNode::from_t_node_js_function(function),
            offset_of!(JSFunction, feedback_cell) as i32,
        );
        let old_budget = self.load_object_field_as_2::<Int32T>(
            TNode::from_t_node_feedback_cell(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget) as i32,
        );
        // Update budget by |weight| and check if it reaches zero.
        let new_budget = self.int32_sub(old_budget, weight);
        // Update budget.
        self.store_object_field_no_write_barrier_i32::<Int32T, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            TNode::from_t_node_feedback_cell(feedback_cell),
            offset_of!(FeedbackCell, interrupt_budget) as i32,
            new_budget,
        );
        new_budget
    }

    pub unsafe fn decrease_interrupt_budget(
        &self,
        weight: TNode<Int32T>,
        stack_check_behavior: InterpreterAssemblerStackCheckBehavior,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"[ DecreaseInterruptBudget".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_684_VALUE.p() }),
        ));
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            interrupt_check = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        // Assert that the weight is positive.
        // Make sure we include the current bytecode in the budget calculation.
        let weight_after_bytecode = self.int32_add(weight, self.int32_constant(self.current_bytecode_size()));
        let new_budget = self.update_interrupt_budget(weight_after_bytecode);
        self.branch_integral_t(
            TNode::from_t_node(self.int32_greater_than_or_equal(
                TNode::from_t_node_int32_t(new_budget),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            done,
            interrupt_check,
            BranchHint::None,
        );
        self.bind(interrupt_check);
        let function = self.load_function_closure();
        self.call_runtime_with_arg_2::<Object, JSFunction>(
            if matches!(stack_check_behavior, InterpreterAssemblerStackCheckBehavior::EnableStackCheck) {
                FunctionId::BytecodeBudgetInterruptWithStackCheck_Ignition
            } else {
                FunctionId::BytecodeBudgetInterrupt_Ignition
            },
            TNode::from_t_node_context(self.get_context()),
            function,
        );
        self.goto(done);
        self.bind(done);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"] DecreaseInterruptBudget".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_15_VALUE.p() }),
        ));
    }

    /// Updates and returns BytecodeOffset() advanced by the current bytecode's
    /// size. Traces the exit of the current bytecode.
    pub unsafe fn advance(&self) -> TNode<IntPtrT> { self.advance_with_delta(self.current_bytecode_size()) }

    /// Updates and returns BytecodeOffset() advanced by delta bytecodes.
    /// Traces the exit of the current bytecode.
    pub unsafe fn advance_with_delta(&self, delta: i32) -> TNode<IntPtrT> {
        self.advance_with_delta_int_ptr_t(self.int_ptr_constant(delta as isize))
    }

    pub unsafe fn advance_with_delta_int_ptr_t(&self, delta: TNode<IntPtrT>) -> TNode<IntPtrT> {
        let next_offset = self.int_ptr_add(self.bytecode_offset(), delta);
        self.bytecode_offset.assign(next_offset);
        next_offset
    }

    /// Jump to a specific bytecode offset.
    pub unsafe fn jump_to_offset(&self, new_bytecode_offset: TNode<IntPtrT>) {
        rt::dcheck!(!Bytecodes::is_star_lookahead(self.bytecode, self.operand_scale));
        self.bytecode_offset.assign(new_bytecode_offset);
        let target_bytecode = self.unchecked_cast_t_node::<RawPtrT, WordT>(self.load_bytecode(new_bytecode_offset));
        self.dispatch_to_bytecode(TNode::<WordT>::from_t_node_raw_ptr_t(target_bytecode), new_bytecode_offset);
    }

    /// Jump forward relative to the current bytecode by the |jump_offset|.
    pub unsafe fn jump(&self, jump_offset: TNode<IntPtrT>) {
        self.jump_to_offset(self.int_ptr_add(self.bytecode_offset(), jump_offset));
    }

    /// Jump backward relative to the current bytecode by the |jump_offset|.
    pub unsafe fn jump_backward(&self, jump_offset: TNode<IntPtrT>) {
        self.decrease_interrupt_budget(
            self.truncate_int_ptr_to_int32(jump_offset),
            InterpreterAssemblerStackCheckBehavior::EnableStackCheck,
        );
        self.jump_to_offset(self.int_ptr_sub(self.bytecode_offset(), jump_offset));
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// |condition| is true. Helper function for jump_if_tagged_equal and
    /// jump_if_tagged_not_equal.
    pub unsafe fn jump_conditional(&self, condition: TNode<BoolT>, jump_offset: TNode<IntPtrT>) {
        rt::object!(match_ = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(no_match = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), match_, no_match, BranchHint::None);
        self.bind(match_);
        self.jump(jump_offset);
        self.bind(no_match);
        self.dispatch();
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the |condition| is true. Helper function for
    /// jump_if_tagged_equal and jump_if_tagged_not_equal.
    pub unsafe fn jump_conditional_by_immediate_operand(&self, condition: TNode<BoolT>, operand_index: i32) {
        rt::object!(match_ = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(no_match = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), match_, no_match, BranchHint::None);
        self.bind(match_);
        let jump_offset =
            self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.bytecode_operand_u_imm_word(operand_index)));
        self.jump(jump_offset);
        self.bind(no_match);
        self.dispatch();
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the |condition| is true. The constant's index is specified
    /// in operand |operand_index|. Helper function for jump_if_tagged_equal_constant
    /// and jump_if_tagged_not_equal_constant.
    pub unsafe fn jump_conditional_by_constant_operand(&self, condition: TNode<BoolT>, operand_index: i32) {
        rt::object!(match_ = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(no_match = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.branch_integral_t(TNode::from_t_node(condition), match_, no_match, BranchHint::None);
        self.bind(match_);
        let jump_offset = self.load_and_untag_constant_pool_entry_at_operand_index(operand_index);
        self.jump(jump_offset);
        self.bind(no_match);
        self.dispatch();
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// word values |lhs| and |rhs| are equal.
    pub unsafe fn jump_if_tagged_equal(&self, lhs: TNode<Object>, rhs: TNode<Object>, jump_offset: TNode<IntPtrT>) {
        self.jump_conditional(
            self.tagged_equal(
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_170_VALUE.p() }),
            ),
            jump_offset,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the word values |lhs| and |rhs| are equal.
    pub unsafe fn jump_if_tagged_equal_i32(&self, lhs: TNode<Object>, rhs: TNode<Object>, operand_index: i32) {
        self.jump_conditional_by_immediate_operand(
            self.tagged_equal(
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_460_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the word values |lhs| and |rhs| are equal.
    /// The constant's index is specified in operand |operand_index|.
    pub unsafe fn jump_if_tagged_equal_constant(&self, lhs: TNode<Object>, rhs: TNode<Object>, operand_index: i32) {
        self.jump_conditional_by_constant_operand(
            self.tagged_equal(
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_714_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by |jump_offset| if the
    /// word values |lhs| and |rhs| are not equal.
    pub unsafe fn jump_if_tagged_not_equal(&self, lhs: TNode<Object>, rhs: TNode<Object>, jump_offset: TNode<IntPtrT>) {
        self.jump_conditional(
            self.tagged_not_equal(
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2040_VALUE.p() }),
            ),
            jump_offset,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified in
    /// operand |operand_index| if the word values |lhs| and |rhs| are not equal.
    pub unsafe fn jump_if_tagged_not_equal_i32(&self, lhs: TNode<Object>, rhs: TNode<Object>, operand_index: i32) {
        self.jump_conditional_by_immediate_operand(
            self.tagged_not_equal(
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_495_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Jump forward relative to the current bytecode by offest specified from the
    /// constant pool if the word values |lhs| and |rhs| are not equal.
    /// The constant's index is specified in operand |operand_index|.
    pub unsafe fn jump_if_tagged_not_equal_constant(&self, lhs: TNode<Object>, rhs: TNode<Object>, operand_index: i32) {
        self.jump_conditional_by_constant_operand(
            self.tagged_not_equal(
                TNode::from_t_node_object(lhs),
                TNode::from_t_node_object(rhs),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_362_VALUE.p() }),
            ),
            operand_index,
        );
    }

    /// Load the bytecode at |bytecode_offset|.
    pub unsafe fn load_bytecode(&self, bytecode_offset: TNode<IntPtrT>) -> TNode<WordT> {
        let bytecode = self.load_with_offset::<Uint8T, MachineTypeOf<Uint8T>>(
            self.bytecode_array_tagged_pointer().to_node_ptr(),
            TNode::from_t_node_int_ptr_t(bytecode_offset),
        );
        TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_uint8_t(bytecode)))
    }

    /// Load the parameter count of the current function from its BytecodeArray.
    pub unsafe fn load_parameter_count_without_receiver(&self) -> TNode<IntPtrT> {
        let parameter_count =
            self.load_bytecode_array_parameter_count_without_receiver(self.bytecode_array_tagged_pointer());
        self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(parameter_count))
    }

    /// Look ahead for short Star and inline it in a branch, including subsequent
    /// dispatch. Anything after this point can assume that the following
    /// instruction was not a short Star.
    pub unsafe fn star_dispatch_lookahead(&self, target_bytecode: TNode<WordT>) {
        rt::object!(
            do_inline_star = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        // Check whether the following opcode is one of the short Star codes. All
        // opcodes higher than the short Star variants are invalid, and invalid
        // opcodes are never deliberately written, so we can use a one-sided check.
        // This is no less secure than the normal-length Star handler, which performs
        // no validation on its operand.
        const { assert!(Bytecode::LAST_SHORT_STAR as i32 + 1 == Bytecode::Illegal as i32) };
        const { assert!(Bytecode::Illegal as u8 == Bytecode::LAST as u8) };
        let first_short_star_bytecode = self.int32_constant(Bytecode::FIRST_SHORT_STAR as i32);
        let is_star = self.uint32_greater_than_or_equal(
            TNode::from_t_node_int32_t(self.truncate_word_to_int32(target_bytecode)),
            TNode::from_t_node_int32_t(first_short_star_bytecode),
        );
        self.branch_integral_t(TNode::from_t_node(is_star), do_inline_star, done, BranchHint::None);
        self.bind(do_inline_star);
        self.inline_short_star(target_bytecode);
        // Rather than merging control flow to a single indirect jump, we can get
        // better branch prediction by duplicating it. This is because the
        // instruction following a merged X + StarN is a bad predictor of the
        // instruction following a non-merged X, and vice versa.
        self.dispatch_to_bytecode(self.load_bytecode(self.bytecode_offset()), self.bytecode_offset());
        self.bind(done);
    }

    /// Build code for short Star at the current BytecodeOffset() and Advance() to
    /// the next dispatch offset.
    pub unsafe fn inline_short_star(&self, target_bytecode: TNode<WordT>) {
        let previous_bytecode = self.bytecode;
        let previous_acc_use = self.implicit_register_use;
        // At this point we don't know statically what bytecode we're executing, but
        // Star0 has the right attributes (namely, no operands) for any of the short
        // Star codes.
        self.m().bytecode = Bytecode::Star0;
        self.m().implicit_register_use = implicit_register_use::NONE;
        self.store_register_for_short_star(self.get_accumulator(), target_bytecode);
        rt::dcheck!(self.implicit_register_use == Bytecodes::get_implicit_register_use(self.bytecode));
        self.advance();
        self.m().bytecode = previous_bytecode;
        self.m().implicit_register_use = previous_acc_use;
    }

    /// Dispatch to the bytecode.
    pub unsafe fn dispatch(&self) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"========= Dispatch".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_149_VALUE.p() }),
        ));
        rt::dcheck!(!Bytecodes::makes_call_along_critical_path(self.bytecode) || self.made_call);
        let target_offset = self.advance();
        let target_bytecode = self.load_bytecode(target_offset);
        self.dispatch_to_bytecode_with_optional_star_lookahead(target_bytecode);
    }

    /// Dispatches to |target_bytecode| at BytecodeOffset(). Includes short-star
    /// lookahead if the current bytecode is likely followed by a short-star
    /// instruction.
    pub unsafe fn dispatch_to_bytecode_with_optional_star_lookahead(&self, target_bytecode: TNode<WordT>) {
        if Bytecodes::is_star_lookahead(self.bytecode, self.operand_scale) {
            self.star_dispatch_lookahead(target_bytecode);
        }
        self.dispatch_to_bytecode(target_bytecode, self.bytecode_offset());
    }

    /// Dispatch to |target_bytecode| at |new_bytecode_offset|.
    /// |target_bytecode| should be equivalent to loading from the offset.
    pub unsafe fn dispatch_to_bytecode(&self, target_bytecode: TNode<WordT>, new_bytecode_offset: TNode<IntPtrT>) {
        let target_code_entry = self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            self.dispatch_table_pointer().to_node_ptr(),
            self.times_system_pointer_size_word_t(target_bytecode),
        );
        self.dispatch_to_bytecode_handler_entry(target_code_entry, new_bytecode_offset);
    }

    /// Dispatch to the bytecode handler with code entry point |handler_entry|.
    pub unsafe fn dispatch_to_bytecode_handler_entry(
        &self,
        handler_entry: TNode<RawPtrT>,
        bytecode_offset: TNode<IntPtrT>,
    ) {
        self.tail_call_bytecode_dispatch(
            Ptr::to(&mut InterpreterDispatchDescriptor::new().base.base),
            handler_entry,
            self.get_accumulator_unchecked(),
            bytecode_offset,
            self.bytecode_array_tagged_pointer(),
            self.dispatch_table_pointer(),
        );
    }

    /// Dispatch bytecode as wide operand variant.
    pub unsafe fn dispatch_wide(&self, operand_scale: OperandScale) {
        // Dispatching a wide bytecode requires treating the prefix
        // bytecode a base pointer into the dispatch table and dispatching
        // the bytecode that follows relative to this base.
        //
        //   Indices 0-255 correspond to bytecodes with operand_scale == 0
        //   Indices 256-511 correspond to bytecodes with operand_scale == 1
        //   Indices 512-767 correspond to bytecodes with operand_scale == 2
        rt::dcheck!(!Bytecodes::makes_call_along_critical_path(self.bytecode) || self.made_call);
        let next_bytecode_offset = self.advance_with_delta(1);
        let next_bytecode = self.load_bytecode(next_bytecode_offset);
        let base_index: TNode<IntPtrT> = match operand_scale {
            operand_scale::DOUBLE => self.int_ptr_constant((1i32 << BITS_PER_BYTE) as isize),
            operand_scale::QUADRUPLE => self.int_ptr_constant((2i32 << BITS_PER_BYTE) as isize),
            _ => unreachable!(),
        };
        let target_index = self.int_ptr_add_word_t(TNode::from_t_node_int_ptr_t(base_index), next_bytecode);
        let target_code_entry = self.load_with_offset::<RawPtrT, MachineTypeOf<RawPtrT>>(
            self.dispatch_table_pointer().to_node_ptr(),
            self.times_system_pointer_size_word_t(target_index),
        );
        self.dispatch_to_bytecode_handler_entry(target_code_entry, next_bytecode_offset);
    }

    /// Updates the profiler interrupt budget for a return.
    pub unsafe fn update_interrupt_budget_on_return(&self) {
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

        let profiling_weight = self.int32_sub(
            self.truncate_int_ptr_to_int32(self.bytecode_offset()),
            self.int32_constant(Self::FIRST_BYTECODE_OFFSET),
        );
        self.decrease_interrupt_budget(profiling_weight, InterpreterAssemblerStackCheckBehavior::DisableStackCheck);
    }

    pub unsafe fn load_osr_state(&self, feedback_vector: TNode<FeedbackVector>) -> TNode<Int8T> {
        // We're loading an 8-bit field, mask it.
        self.unchecked_cast_t_node::<Int8T, Word32T>(self.word32_and_word32_t(
            TNode::from_t_node_int8_t(self.load_object_field_as_2::<Int8T>(
                TNode::from_t_node_feedback_vector(feedback_vector),
                offset_of!(FeedbackVector, osr_state) as i32,
            )),
            0xFF,
        ))
    }

    /// Abort with the given abort reason.
    pub unsafe fn abort(&self, abort_reason: AbortReason) {
        let abort_id = self.smi_constant_abort_reason(abort_reason);
        self.call_runtime_with_arg_2::<Object, Smi>(
            FunctionId::Abort,
            TNode::from_t_node_context(self.get_context()),
            abort_id,
        );
    }

    pub unsafe fn abort_if_word_not_equal(&self, lhs: TNode<WordT>, rhs: TNode<WordT>, abort_reason: AbortReason) {
        rt::object!(ok = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(abort = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.branch_integral_t(TNode::from_t_node(self.word_equal(lhs, rhs)), ok, abort, BranchHint::None);
        self.bind(abort);
        self.abort(abort_reason);
        self.goto(ok);
        self.bind(ok);
    }

    pub unsafe fn on_stack_replacement(
        &self,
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
            maybe_target_code =
                TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(TNode::<Object>::from_t_node_smi(self.smi_constant_i32(0)), self.p().cast())
        );
        rt::object!(baseline = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            maybe_osr_to_opt = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(osr_to_opt = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            osr_to_sparkplug = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        // Case 1).
        {
            rt::object!(next = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
            let maybe_cached_osr_code = self.load_feedback_vector_slot::<IntPtrT>(feedback_vector, feedback_slot, 0);
            self.goto_if(TNode::from_t_node(self.is_cleared(maybe_cached_osr_code)), next, GotoHint::None);
            maybe_target_code.assign(TNode::<Object>::from_t_node_heap_object(
                self.get_heap_object_assume_weak(maybe_cached_osr_code),
            ));
            // Is it marked_for_deoptimization? If yes, clear the slot.
            let code_wrapper = cast!(self, maybe_target_code.value(), Object, CodeWrapper);
            maybe_target_code.assign(TNode::<Object>::from_t_node_code(self.load_code_pointer_from_object(
                TNode::<HeapObject>::from_t_node_code_wrapper(code_wrapper),
                offset_of!(CodeWrapper, code) as i32,
            )));
            self.goto_if_not(
                TNode::from_t_node(self.is_marked_for_deoptimization(self.trusted_cast::<Code, Object>(
                    maybe_target_code.value(),
                    c"read access only".p(),
                    Ptr::new(rt::EMPTY.as_ptr()),
                ))),
                osr_to_opt,
                GotoHint::None,
            );
            self.store_feedback_vector_slot(
                feedback_vector,
                self.unsigned_word_t(TNode::from_t_node_int_ptr_t(feedback_slot)),
                TNode::from_t_node_cleared_weak_value(self.cleared_value()),
                WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER,
                0,
            );
            maybe_target_code.assign(TNode::<Object>::from_t_node_smi(self.smi_constant_i32(0)));
            self.goto(next);
            self.bind(next);
        }
        // Case 2).
        const { assert!(BIT_FIELD_SHIFT_0 == 0) };
        let osr_urgency = self.word32_and(
            TNode::from_t_node_int8_t(osr_state),
            self.int32_constant(BitField::<u32, 0, 3, u8>::MASK_U32 as i32),
        );
        self.goto_if(
            TNode::from_t_node(
                self.uint32_less_than(TNode::from_t_node_int32_t(loop_depth), TNode::from_t_node_int32_t(osr_urgency)),
            ),
            maybe_osr_to_opt,
            GotoHint::None,
        );
        self.goto(baseline);
        self.bind(maybe_osr_to_opt);
        let flags = self.load_object_field_as_2::<Uint8T>(
            TNode::from_t_node_feedback_vector(feedback_vector),
            offset_of!(FeedbackVector, flags) as i32,
        );
        let in_progress = TNode::<Word32T>::from_t_node_int32_t(self.word32_and(
            TNode::from_t_node_uint8_t(flags),
            self.int32_constant(BitField::<bool, 1, 1, u8>::MASK_BOOL as i32),
        ));
        self.goto_if(TNode::from_t_node(self.word32_equal(in_progress, 0)), osr_to_opt, GotoHint::None);
        self.goto(baseline);
        self.bind(baseline);
        // Case 3).
        if matches!(params, OnStackReplacementParams::BaselineCodeIsCached) {
            self.goto(osr_to_sparkplug);
        } else {
            rt::dcheck!(matches!(params, OnStackReplacementParams::Default));
            let sfi = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
                TNode::from_t_node_js_function(self.load_function_closure()),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            self.goto_if_shared_function_info_has_baseline_code(sfi, osr_to_sparkplug);
            self.jump_backward(relative_jump);
        }
        self.bind(osr_to_opt);
        let bytecode = self.bytecode_array_tagged_pointer();
        let length = self.load_and_untag_bytecode_array_length(bytecode);
        let weight = self.uint32_mul(length, self.uint32_constant(V8_FLAGS.osr_to_tierup.to_value()));
        self.decrease_interrupt_budget(
            self.signed(TNode::from_t_node_uint32_t(weight)),
            InterpreterAssemblerStackCheckBehavior::DisableStackCheck,
        );
        let expected_param_count = self.smi_from_int32(self.load_bytecode_array_parameter_count(bytecode));
        self.call_builtin_with_2_args::<Object, Object, Smi>(
            builtin::InterpreterOnStackReplacement,
            TNode::from_t_node_context(context),
            maybe_target_code.value(),
            expected_param_count,
        );
        self.update_interrupt_budget(
            self.int32_mul(self.signed(TNode::from_t_node_uint32_t(weight)), self.int32_constant(-1)),
        );
        self.jump_backward(relative_jump);
        self.bind(osr_to_sparkplug);
        // We already compiled the baseline code, so we don't need to handle failed
        // compilation as in the Ignition -> Turbofan case. Therefore we can just
        // tailcall to the OSR builtin.
        self.save_bytecode_offset();
        self.tail_call_builtin_builtin(
            builtin::InterpreterOnStackReplacement_ToBaseline,
            TNode::from_t_node_context(context),
        );
    }

    /// Traces the current bytecode by calling |function_id|.
    pub unsafe fn trace_bytecode(&self, function_id: FunctionId) {
        self.call_runtime_t_node_function_id::<BytecodeArray, Smi>(
            function_id,
            TNode::from_t_node_context(self.get_context()),
            self.bytecode_array_tagged_pointer(),
            self.smi_tag(self.bytecode_offset()),
            self.get_accumulator_unchecked(),
        );
    }

    pub unsafe fn target_supports_unaligned_access() -> bool { true }

    /// Abort if |register_count| is invalid for given register file array.
    pub unsafe fn abort_if_register_count_invalid(
        &self,
        parameters_and_registers: TNode<FixedArray>,
        parameter_count: TNode<IntPtrT>,
        register_count: TNode<UintPtrT>,
    ) {
        let array_size = self.load_fixed_array_base_length(TNode::from_t_node_fixed_array(parameters_and_registers));
        rt::object!(ok = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(abort = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        self.branch_integral_t(
            TNode::from_t_node(self.uint_ptr_less_than_or_equal(
                self.int_ptr_add_word_t(
                    TNode::from_t_node_int_ptr_t(parameter_count),
                    TNode::from_t_node_uint_ptr_t(register_count),
                ),
                TNode::from_t_node_int_ptr_t(array_size),
            )),
            ok,
            abort,
            BranchHint::None,
        );
        self.bind(abort);
        self.abort(AbortReason::InvalidParametersAndRegistersInGenerator);
        self.goto(ok);
        self.bind(ok);
    }

    /// Backup/restore register file to/from a fixed array of the correct length.
    /// There is an asymmetry between suspend/export and resume/import.
    /// - Suspend copies arguments and registers to the generator.
    /// - Resume copies only the registers from the generator, the arguments
    ///   are copied by the resume_generator trampoline.
    pub unsafe fn export_parameters_and_register_file(
        &self,
        array: TNode<FixedArray>,
        registers: Ptr<RegListNodePair>,
    ) -> TNode<FixedArray> {
        // Store the formal parameters (without receiver) followed by the
        // registers into the generator's internal parameters_and_registers field.
        let parameter_count = self.load_parameter_count_without_receiver();
        let register_count = self.change_uint32_to_word(registers.reg_count());
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_register_count_invalid(array, parameter_count, register_count);
        }
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.p().cast())
            );
            var_index.assign(self.int_ptr_constant(0));
            // Iterate over parameters and write them into the array.
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    self.p().cast(),
                    var_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            let reg_base =
                self.int_ptr_constant(Register::from_parameter_index(0).to_operand().wrapping_add(1) as isize);
            self.goto(loop_);
            self.bind(loop_);
            let index = var_index.value();
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_int_ptr_t(parameter_count),
                )),
                done_loop,
                GotoHint::None,
            );
            let reg_index = self.int_ptr_add(reg_base, index);
            let value = self.load_register(reg_index);
            self.store_fixed_array_element_t_node_object::<IntPtrT>(
                array,
                index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            var_index.assign(self.int_ptr_add(index, self.int_ptr_constant(1)));
            self.goto(loop_);
            self.bind(done_loop);
        }
        {
            // Iterate over register file and write values into array.
            // The mapping of register to array index must match that used in
            // BytecodeGraphBuilder::visit_resume_generator.
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.p().cast())
            );
            var_index.assign(self.int_ptr_constant(0));
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    self.p().cast(),
                    var_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto(loop_);
            self.bind(loop_);
            let index = var_index.value();
            self.goto_if_not(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(index),
                    TNode::from_t_node_uint_ptr_t(register_count),
                )),
                done_loop,
                GotoHint::None,
            );
            let reg_index = self.int_ptr_sub(self.int_ptr_constant(Register::new(0).to_operand() as isize), index);
            let value = self.load_register(reg_index);
            let array_index = self.int_ptr_add(parameter_count, index);
            self.store_fixed_array_element_t_node_object::<IntPtrT>(
                array,
                array_index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
            var_index.assign(self.int_ptr_add(index, self.int_ptr_constant(1)));
            self.goto(loop_);
            self.bind(done_loop);
        }
        array
    }

    pub unsafe fn import_register_file(
        &self,
        array: TNode<FixedArray>,
        registers: Ptr<RegListNodePair>,
    ) -> TNode<FixedArray> {
        let parameter_count = self.load_parameter_count_without_receiver();
        let register_count = self.change_uint32_to_word(registers.reg_count());
        if FlagValues::DEBUG_CODE.to_value() {
            self.abort_if_register_count_invalid(array, parameter_count, register_count);
        }
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.p().cast())
        );
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.p().cast(),
                var_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(done_loop = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        self.goto(loop_);
        self.bind(loop_);
        let index = var_index.value();
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(index),
                TNode::from_t_node_uint_ptr_t(register_count),
            )),
            done_loop,
            GotoHint::None,
        );
        let array_index = self.int_ptr_add(parameter_count, index);
        let value = self.load_fixed_array_element_t_node::<IntPtrT>(array, array_index, 0, CheckBounds::Always);
        let reg_index = self.int_ptr_sub(self.int_ptr_constant(Register::new(0).to_operand() as isize), index);
        self.store_register_int_ptr_t(value, reg_index);
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            array,
            array_index,
            TNode::from_t_node_stale_register(self.stale_register_constant()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        var_index.assign(self.int_ptr_add(index, self.int_ptr_constant(1)));
        self.goto(loop_);
        self.bind(done_loop);
        array
    }

    pub unsafe fn current_bytecode_size(&self) -> i32 { Bytecodes::size(self.bytecode, self.operand_scale) }

    pub unsafe fn to_number_or_numeric(&self, mode: ObjectConversion) {
        let object = self.get_accumulator();
        let context = self.get_context();
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_type_feedback = TypedCodeAssemblerVariable::<Smi>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Numeric>,
            var_result = TypedCodeAssemblerVariable::<Numeric>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMERIC as u8 },
            >(self.p().cast())
        );
        rt::object!(if_done = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            if_objectissmi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_objectisheapnumber = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_objectisother = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_objectissmi,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsHeapNumber(cast!(self, object, Object, HeapObject)),
            ),
            if_objectisheapnumber,
            if_objectisother,
            BranchHint::None,
        );
        self.bind(if_objectissmi);
        var_result.assign(cast!(self, object, Object, Numeric));
        var_type_feedback
            .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::SignedSmall));
        self.goto(if_done);
        self.bind(if_objectisheapnumber);
        var_result.assign(cast!(self, object, Object, Numeric));
        var_type_feedback.assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Number));
        self.goto(if_done);
        self.bind(if_objectisother);
        let mut builtin = builtin::NonNumberToNumber;
        if matches!(mode, ObjectConversion::ToNumeric) {
            builtin = builtin::NonNumberToNumeric;
            // Special case for collecting BigInt feedback.
            rt::object!(
                not_bigint = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_bigint(cast!(self, object, Object, HeapObject))),
                not_bigint,
                GotoHint::None,
            );
            var_result.assign(cast!(self, object, Object, Numeric));
            var_type_feedback
                .assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::BigInt));
            self.goto(if_done);
            self.bind(not_bigint);
        }
        // Convert {object} by calling out to the appropriate builtin.
        var_result.assign(cast!(
            self,
            self.call_builtin_with_arg::<Object, Object>(builtin, TNode::from_t_node_context(context), object),
            Object,
            Numeric
        ));
        var_type_feedback.assign(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
        self.goto(if_done);
        self.bind(if_done);
        // Record the type feedback collected for {object}.
        let slot_index = self.bytecode_operand_feedback_slot(0);
        let maybe_feedback_vector = TNode::<HeapObject>::from_t_node_feedback_vector_union(self.load_feedback_vector());
        self.maybe_update_feedback(var_type_feedback.value(), maybe_feedback_vector, slot_index);
        self.set_accumulator(TNode::from_t_node_numeric(var_result.value()));
        self.dispatch();
    }
}
