// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator-tsa.cc

use crate::include::v8_internal::{HEAP_OBJECT_TAG, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::src::base::logging::unimplemented;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_1607_VALUE;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::builtins::number_builtins_reducer::NumberBuiltinsReducer;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, InterpreterDispatchDescriptor, InterpreterDispatchDescriptorParameterIndices,
};
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer, FeedbackCollectorReducer};
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX};
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::turboshaft::assembler::{
    Asm_3, AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, CatchScopeImpl, EmitProjectionReducer, Var,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    CallTarget, ConstOrV, OpIndex, OptionalOpIndex, V, Word32, Word64, eq_op_index,
};
use crate::src::compiler::turboshaft::operations::{LoadOpKind, TSCallDescriptor};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::bytecode_operands::{
    ImplicitRegisterUse, OperandScale, bitor, implicit_register_use, operand_scale,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeHandlerReducer {
    pub base: BuiltinsReducer,
    pub isolate: *mut Isolate,
    pub graph_zone: *mut ZoneWithName,
    pub data: *mut BytecodeHandlerData,
    /// TODO(nicohartmann): Replace with Var<T>s.
    pub bytecode_offset_parameter: OpIndex,
    pub dispatch_table_parameter: OpIndex,
    pub accumulator: Var<Object, AssemblerBytecodeHandlerReducer>,
    pub interpreted_frame_pointer: Var<Word64, AssemblerBytecodeHandlerReducer>,
    pub bytecode_offset: Var<Word64, AssemblerBytecodeHandlerReducer>,
    pub bytecode_array: Var<Object, AssemblerBytecodeHandlerReducer>,
    pub dispatch_table: Var<Word64, AssemblerBytecodeHandlerReducer>,
}

impl BytecodeHandlerReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BuiltinsReducer::construct(this as *mut BuiltinsReducer);
        (*this).isolate = PipelineData::isolate(AssemblerBytecodeHandlerReducer::data(Self::asm(this)));
        (*this).graph_zone = PipelineData::graph_zone(AssemblerBytecodeHandlerReducer::data(Self::asm(this)));
        (*this).data = optional::<BytecodeHandlerData>::deref_mut(PipelineData::bytecode_handler_data(
            AssemblerBytecodeHandlerReducer::data(Self::asm(this)),
        ));
        (*this).bytecode_offset_parameter = OpIndex::new();
        (*this).dispatch_table_parameter = OpIndex::new();
        (*this).accumulator = Var::<Object, AssemblerBytecodeHandlerReducer>::new::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
        (*this).interpreted_frame_pointer = Var::<Word64, AssemblerBytecodeHandlerReducer>::new_2::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
        (*this).bytecode_offset = Var::<Word64, AssemblerBytecodeHandlerReducer>::new_2::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
        (*this).bytecode_array = Var::<Object, AssemblerBytecodeHandlerReducer>::new::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
        (*this).dispatch_table = Var::<Word64, AssemblerBytecodeHandlerReducer>::new_2::<
            Self,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(this);
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // If the following check fails the handler does not use the
        // accumulator in the way described in the bytecode definitions in
        // bytecodes.h.
        BuiltinsReducer::destroy(this as *mut BuiltinsReducer);
    }

    #[inline]
    pub unsafe fn initialize_parameters(
        this: *mut Self,
        accumulator: V<Object>,
        bytecode_array: V<BytecodeArray>,
        bytecode_offset: V<Word64>,
        dispatch_table: V<Word64>,
    ) {
        Var::<Object, AssemblerBytecodeHandlerReducer>::assign::<
            V<Object>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(&raw mut (*this).accumulator, accumulator);
        Var::<Object, AssemblerBytecodeHandlerReducer>::assign::<
            V<Object>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(&raw mut (*this).bytecode_array, V::<Object>::from_v::<BytecodeArray>(bytecode_array));
        Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Word64, usize>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(&raw mut (*this).bytecode_offset, ConstOrV::<Word64, usize>::from_v(bytecode_offset));
        Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Word64, usize>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(&raw mut (*this).dispatch_table, ConstOrV::<Word64, usize>::from_v(dispatch_table));
    }

    #[inline]
    pub unsafe fn get_accumulator(this: *mut Self) -> V<Object> {
        Self::track_register_use(this, implicit_register_use::READ_ACCUMULATOR);
        Var::<Object, AssemblerBytecodeHandlerReducer>::to_object_v_2::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(&raw const (*this).accumulator)
    }

    #[inline]
    pub unsafe fn set_accumulator(this: *mut Self, value: V<Object>) {
        Self::track_register_use(this, implicit_register_use::WRITE_ACCUMULATOR);
        Var::<Object, AssemblerBytecodeHandlerReducer>::assign::<
            V<Object>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(&raw mut (*this).accumulator, value);
    }

    #[inline]
    pub unsafe fn get_context(this: *mut Self) -> V<Context> {
        V::<Context>::cast::<Object>(Self::load_register(this, Register::current_context()))
    }

    #[inline]
    pub unsafe fn dispatch(this: *mut Self) {
        AssemblerOpInterfaceBytecodeHandlerReducer::code_comment(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            MessageWithSourceLocation::new(
                c"========= Dispatch".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1607_VALUE.p() }),
            ),
        );
        let target_offset =
            Self::advance(this, ConstOrV::<Word64, usize>::new(Self::current_bytecode_size(this) as usize));
        let target_bytecode = Self::load_bytecode(this, target_offset);
        Self::dispatch_to_bytecode_with_optional_star_lookahead(this, target_bytecode);
    }

    #[inline]
    pub unsafe fn dispatch_to_bytecode_with_optional_star_lookahead(this: *mut Self, target_bytecode: V<Word64>) {
        if Bytecodes::is_star_lookahead((*(*this).data).bytecode, Self::operand_scale(this)) {
            Self::star_dispatch_lookahead(this, target_bytecode);
        }
        Self::dispatch_to_bytecode(this, target_bytecode, Self::bytecode_offset(this));
    }

    #[inline]
    pub unsafe fn dispatch_to_bytecode(this: *mut Self, target_bytecode: V<Word64>, new_bytecode_offset: V<Word64>) {
        let target_code_entry =
            V::<Word64>::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::load_off_heap_optional_op_index(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Self::dispatch_table_pointer(this).base,
                OptionalOpIndex::from_op_index(target_bytecode.base),
                0,
                MemoryRepresentation::uint_ptr(),
            ));
        Self::dispatch_to_bytecode_handler_entry(this, target_code_entry, new_bytecode_offset);
    }

    #[inline]
    pub unsafe fn dispatch_to_bytecode_handler_entry(
        this: *mut Self,
        handler_entry: V<Word64>,
        bytecode_offset: V<Word64>,
    ) {
        Self::tail_call_bytecode_dispatch(
            this,
            &InterpreterDispatchDescriptor::new().base.base,
            handler_entry,
            Var::<Object, AssemblerBytecodeHandlerReducer>::get::<
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            >(&raw const (*this).accumulator),
            bytecode_offset,
            Self::bytecode_array_tagged_pointer(this),
            Self::dispatch_table_pointer(this),
        );
    }

    #[inline]
    pub unsafe fn star_dispatch_lookahead(this: *mut Self, target_bytecode: V<Word64>) { unimplemented!() }

    #[inline]
    pub unsafe fn tail_call_bytecode_dispatch(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: V<Word64>,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<BytecodeArray>,
        args_4: V<Word64>,
    ) {
        let call_descriptor = Linkage::get_bytecode_dispatch_call_descriptor(
            ZoneWithName::to_zone_ptr((*this).graph_zone),
            descriptor,
            (*descriptor).get_stack_parameter_count(),
        );
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            ZoneWithName::to_zone_ptr((*this).graph_zone),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut t = rt::room!([OpIndex; 4]);
        *(&raw mut t as *mut OpIndex) = args.base;
        *(&raw mut t as *mut OpIndex).add(1) = args_2.base;
        *(&raw mut t as *mut OpIndex).add(2) = args_3.base;
        *(&raw mut t as *mut OpIndex).add(3) = args_4.base;
        let arguments = initializer_list::<OpIndex>::of(&raw mut t);
        AssemblerOpInterfaceBytecodeHandlerReducer::tail_call_assembler(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            V::<CallTarget>::from_v::<Word64>(target),
            vector_of_initializer_list::<OpIndex>(arguments),
            ts_call_descriptor,
        );
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self, delta: ConstOrV<Word64, usize>) -> V<Word64> {
        let next_offset = AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(Self::bytecode_offset(this)),
            delta,
        );
        Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
            ConstOrV<Word64, usize>,
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            List1_2,
        >(&raw mut (*this).bytecode_offset, ConstOrV::<Word64, usize>::from_v(next_offset));
        next_offset
    }

    #[inline]
    pub unsafe fn load_register(this: *mut Self, reg: Register) -> V<Object> {
        let offset = reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        V::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::load_off_heap_i32(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            Self::get_interpreted_frame_pointer(this).base,
            offset,
            MemoryRepresentation::any_tagged(),
        ))
    }

    #[inline]
    pub unsafe fn get_interpreted_frame_pointer(this: *mut Self) -> V<Word64> {
        if !Var::<Word64, AssemblerBytecodeHandlerReducer>::get::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(&raw const (*this).interpreted_frame_pointer)
        .base
        .valid()
        {
            Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
                ConstOrV<Word64, usize>,
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                List1_2,
            >(
                &raw mut (*this).interpreted_frame_pointer,
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::parent_frame_pointer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                )),
            );
        } else if Bytecodes::makes_call_along_critical_path((*(*this).data).bytecode)
            && (*(*this).data).made_call
            && (*(*this).data).reloaded_frame_ptr
        {
            Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
                ConstOrV<Word64, usize>,
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                List1_2,
            >(
                &raw mut (*this).interpreted_frame_pointer,
                ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::parent_frame_pointer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                )),
            );
            (*(*this).data).reloaded_frame_ptr = true;
        }
        Var::<Word64, AssemblerBytecodeHandlerReducer>::to_word64_v::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(&raw const (*this).interpreted_frame_pointer)
    }

    #[inline]
    pub unsafe fn bytecode_offset(this: *mut Self) -> V<Word64> {
        if Bytecodes::makes_call_along_critical_path((*(*this).data).bytecode)
            && (*(*this).data).made_call
            && eq_op_index(
                Var::<Word64, AssemblerBytecodeHandlerReducer>::to_optional_op_index::<
                    EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                >(&raw const (*this).bytecode_offset),
                (*this).bytecode_offset_parameter,
            )
        {
            Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
                ConstOrV<Word64, usize>,
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                List1_2,
            >(
                &raw mut (*this).bytecode_offset, ConstOrV::<Word64, usize>::from_v(Self::reload_bytecode_offset(this))
            );
        }
        Var::<Word64, AssemblerBytecodeHandlerReducer>::to_word64_v::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(&raw const (*this).bytecode_offset)
    }

    #[inline]
    pub unsafe fn reload_bytecode_offset(this: *mut Self) -> V<Word64> {
        let offset = Self::load_and_untag_register(this, Register::bytecode_offset());
        if Self::operand_scale(this) == operand_scale::SINGLE {
            return offset;
        }
        // Add one to the offset such that it points to the actual bytecode rather
        // than the Wide / ExtraWide prefix bytecode.
        AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_add(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConstOrV::<Word64, usize>::from_v(offset),
            ConstOrV::<Word64, usize>::new(1),
        )
    }

    #[inline]
    pub unsafe fn load_bytecode(this: *mut Self, bytecode_offset: V<Word64>) -> V<Word64> {
        let bytecode = V::<Word32>::from_op_index(
            AssemblerOpInterfaceBytecodeHandlerReducer::load_optional_op_index_number_builtins_reducer(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                Self::bytecode_array_tagged_pointer(this).base,
                OptionalOpIndex::from_op_index(bytecode_offset.base),
                LoadOpKind::tagged_base(),
                MemoryRepresentation::uint8(),
                HEAP_OBJECT_TAG,
                0,
            ),
        );
        AssemblerOpInterfaceBytecodeHandlerReducer::change_uint32_to_uint_ptr(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            bytecode,
        )
    }

    #[inline]
    pub unsafe fn load_and_untag_register(this: *mut Self, reg: Register) -> V<Word64> {
        let base = Self::get_interpreted_frame_pointer(this);
        let mut index = reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        if smi_values_are32_bits() {
            index = index.wrapping_add(4);
            AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_int_ptr(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::load_off_heap_i32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    base.base,
                    index,
                    MemoryRepresentation::int32(),
                )),
            )
        } else {
            AssemblerOpInterfaceBytecodeHandlerReducer::change_int32_to_int_ptr(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceBytecodeHandlerReducer::untag_smi_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Smi>::from_op_index(AssemblerOpInterfaceBytecodeHandlerReducer::load_off_heap_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        base.base,
                        index,
                        MemoryRepresentation::tagged_signed(),
                    )),
                )),
            )
        }
    }

    /// TODO(nicohartmann): Consider providing a V<ExternalReference>.
    #[inline]
    pub unsafe fn dispatch_table_pointer(this: *mut Self) -> V<Word64> {
        if Bytecodes::makes_call_along_critical_path((*(*this).data).bytecode)
            && (*(*this).data).made_call
            && eq_op_index(
                Var::<Word64, AssemblerBytecodeHandlerReducer>::to_optional_op_index::<
                    EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                >(&raw const (*this).dispatch_table),
                (*this).dispatch_table_parameter,
            )
        {
            Var::<Word64, AssemblerBytecodeHandlerReducer>::assign::<
                ConstOrV<Word64, usize>,
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                List1_2,
            >(
                &raw mut (*this).dispatch_table,
                ConstOrV::<Word64, usize>::from_op_index(
                    AssemblerOpInterfaceBytecodeHandlerReducer::external_constant_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ExternalReference::interpreter_dispatch_table_address((*this).isolate),
                    ),
                ),
            );
        }
        Var::<Word64, AssemblerBytecodeHandlerReducer>::to_word64_v::<
            EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
        >(&raw const (*this).dispatch_table)
    }

    #[inline]
    pub unsafe fn bytecode_array_tagged_pointer(this: *mut Self) -> V<BytecodeArray> {
        // Force a re-load of the bytecode array after every call in case the
        // debugger has been activated.
        if !(*(*this).data).bytecode_array_valid {
            Var::<Object, AssemblerBytecodeHandlerReducer>::assign::<
                V<Object>,
                EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
                List1_2,
            >(&raw mut (*this).bytecode_array, Self::load_register(this, Register::bytecode_array()));
            (*(*this).data).bytecode_array_valid = true;
        }
        V::cast_op_index(Var::<Object, AssemblerBytecodeHandlerReducer>::to_op_index::<List1_2>(
            &raw const (*this).bytecode_array,
        ))
    }

    #[inline]
    pub unsafe fn operand_offset(this: *const Self, operand_index: i32) -> i32 {
        Bytecodes::get_operand_offset(Self::bytecode(this), operand_index, Self::operand_scale(this))
    }

    #[inline]
    pub unsafe fn bytecode(this: *const Self) -> Bytecode { (*(*this).data).bytecode }

    #[inline]
    pub unsafe fn operand_scale(this: *const Self) -> OperandScale { (*(*this).data).operand_scale }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> i32 {
        Bytecodes::size((*(*this).data).bytecode, (*(*this).data).operand_scale)
    }

    #[inline]
    pub unsafe fn track_register_use(this: *mut Self, use_: ImplicitRegisterUse) {
        (*(*this).data).implicit_register_use = bitor((*(*this).data).implicit_register_use, use_);
    }
}

rt::forward!(BytecodeHandlerReducer as Asm_3<AssemblerBytecodeHandlerReducer>: asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer = Self::asm);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberBuiltinsBytecodeHandlerAssembler {
    pub base: AssemblerBytecodeHandlerReducer,
}

impl NumberBuiltinsBytecodeHandlerAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AssemblerBytecodeHandlerReducer::destroy(this as *mut AssemblerBytecodeHandlerReducer);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, data: *mut PipelineData, graph: *mut Graph, phase_zone: *mut Zone) {
        AssemblerBytecodeHandlerReducer::construct(
            this as *mut AssemblerBytecodeHandlerReducer,
            data,
            graph,
            graph,
            phase_zone,
        );
    }

    #[inline]
    pub unsafe fn emit_bytecode_handler_prolog(this: *mut Self) {
        // Bind an entry block.
        AssemblerBytecodeHandlerReducer::bind(
            NumberBuiltinsReducer::asm(&raw mut (*this).base.base_reducer_stack),
            AssemblerBytecodeHandlerReducer::new_block(NumberBuiltinsReducer::asm(
                &raw mut (*this).base.base_reducer_stack,
            )),
        );
        // Initialize parameters.
        let acc = AssemblerOpInterfaceBytecodeHandlerReducer::parameter_object(
            rt::base_after::<AssemblerData, _, _>(NumberBuiltinsReducer::asm(&raw mut (*this).base.base_reducer_stack)),
            InterpreterDispatchDescriptorParameterIndices::Accumulator as i32,
            std::ptr::null::<i8>(),
        );
        let bytecode_offset = AssemblerOpInterfaceBytecodeHandlerReducer::parameter_word64(
            rt::base_after::<AssemblerData, _, _>(NumberBuiltinsReducer::asm(&raw mut (*this).base.base_reducer_stack)),
            InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
            std::ptr::null::<i8>(),
        );
        let bytecode_array = AssemblerOpInterfaceBytecodeHandlerReducer::parameter_bytecode_array(
            rt::base_after::<AssemblerData, _, _>(NumberBuiltinsReducer::asm(&raw mut (*this).base.base_reducer_stack)),
            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
            std::ptr::null::<i8>(),
        );
        let dispatch_table = AssemblerOpInterfaceBytecodeHandlerReducer::parameter_word64(
            rt::base_after::<AssemblerData, _, _>(NumberBuiltinsReducer::asm(&raw mut (*this).base.base_reducer_stack)),
            InterpreterDispatchDescriptorParameterIndices::DispatchTable as i32,
            std::ptr::null::<i8>(),
        );
        BytecodeHandlerReducer::initialize_parameters(
            rt::base_after::<AssemblerData, _, _>(NumberBuiltinsReducer::asm(&raw mut (*this).base.base_reducer_stack)),
            acc,
            bytecode_array,
            bytecode_offset,
            dispatch_table,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitwiseNotAssemblerTS {
    pub base: NumberBuiltinsBytecodeHandlerAssembler,
}

impl BitwiseNotAssemblerTS {
    pub unsafe fn generate_bitwise_not_impl(this: *mut Self) {
        let value = BytecodeHandlerReducer::get_accumulator(
            &raw mut (*this).base.base.base_reducer_stack as *mut BytecodeHandlerReducer,
        );
        let context = BytecodeHandlerReducer::get_context(
            &raw mut (*this).base.base.base_reducer_stack as *mut BytecodeHandlerReducer,
        );
        FeedbackCollectorReducer::set_embedded_feedback(
            &raw mut (*this).base.base.base_reducer_stack as *mut FeedbackCollectorReducer,
            BytecodeHandlerReducer::bytecode_array_tagged_pointer(
                &raw mut (*this).base.base.base_reducer_stack as *mut BytecodeHandlerReducer,
            ),
            AssemblerOpInterfaceBytecodeHandlerReducer::word_ptr_add(
                rt::base_after::<AssemblerData, _, _>(NumberBuiltinsReducer::asm(
                    &raw mut (*this).base.base.base_reducer_stack,
                )),
                ConstOrV::<Word64, usize>::from_v(BytecodeHandlerReducer::bytecode_offset(
                    &raw mut (*this).base.base.base_reducer_stack as *mut BytecodeHandlerReducer,
                )),
                ConstOrV::<Word64, usize>::new(BytecodeHandlerReducer::operand_offset(
                    &raw mut (*this).base.base.base_reducer_stack as *const BytecodeHandlerReducer,
                    UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
                ) as usize),
            ),
        );
        let result = NumberBuiltinsReducer::bitwise_not(&raw mut (*this).base.base.base_reducer_stack, context, value);
        BytecodeHandlerReducer::set_accumulator(
            &raw mut (*this).base.base.base_reducer_stack as *mut BytecodeHandlerReducer,
            result,
        );
        FeedbackCollectorReducer::update_feedback(
            &raw mut (*this).base.base.base_reducer_stack as *mut FeedbackCollectorReducer,
        );
        BytecodeHandlerReducer::dispatch(&raw mut (*this).base.base.base_reducer_stack as *mut BytecodeHandlerReducer);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NumberBuiltinsBytecodeHandlerAssembler::destroy(this as *mut NumberBuiltinsBytecodeHandlerAssembler);
    }
}

pub unsafe fn bitwise_not_assembler_ts_generate(
    data: *mut PipelineData,
    isolate: *mut Isolate,
    graph: *mut Graph,
    zone: *mut Zone,
) {
    rt::object!(assembler = BitwiseNotAssemblerTS::construct(data, isolate, graph, zone));
    NumberBuiltinsBytecodeHandlerAssembler::emit_bytecode_handler_prolog(
        assembler as *mut NumberBuiltinsBytecodeHandlerAssembler,
    );
    let catch_block = AssemblerBytecodeHandlerReducer::new_block(assembler as *mut AssemblerBytecodeHandlerReducer);
    let _catch_scope = rt::scoped(CatchScopeImpl::<AssemblerBytecodeHandlerReducer>::new(
        assembler as *mut AssemblerBytecodeHandlerReducer,
        catch_block,
    ));
    BitwiseNotAssemblerTS::generate_bitwise_not_impl(assembler);
    BuiltinsReducer::emit_epilog(
        &raw mut (*assembler).base.base.base_reducer_stack as *mut BuiltinsReducer,
        catch_block,
    );
}

impl BitwiseNotAssemblerTS {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        isolate: *mut Isolate,
        graph: *mut Graph,
        phase_zone: *mut Zone,
    ) {
        NumberBuiltinsBytecodeHandlerAssembler::construct(
            this as *mut NumberBuiltinsBytecodeHandlerAssembler,
            data,
            graph,
            phase_zone,
        );
    }
}

impl rt::Destroy for BitwiseNotAssemblerTS {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAssemblerTS) { BitwiseNotAssemblerTS::destroy(this) }
}
