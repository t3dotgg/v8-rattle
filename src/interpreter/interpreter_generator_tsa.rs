// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-generator-tsa.cc

use crate::include::v8_internal::{HEAP_OBJECT_TAG, smi_values_are32_bits};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_2;
use crate::lib::source_location::source_location;
use crate::src::base::logging::unimplemented;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow};
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_922_VALUE;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, InterpreterDispatchDescriptor, InterpreterDispatchDescriptorParameterIndices,
};
use crate::src::codegen::turboshaft_builtins_assembler::BuiltinsReducer;
use crate::src::common::globals::{SYSTEM_POINTER_SIZE, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX};
use crate::src::compiler::code_assembler::MessageWithSourceLocation;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, CatchScopeImpl, EmitProjectionReducer, Var,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, OptionalOpIndex, V, Word32, Word64, eq_op_index};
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
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeHandlerReducer {
    pub base: BuiltinsReducer,
    pub isolate: Ptr<Isolate>,
    pub graph_zone: Ptr<ZoneWithName>,
    pub data: Ptr<BytecodeHandlerData>,
    /// TODO(nicohartmann): Replace with Var<T>s.
    pub bytecode_offset_parameter: OpIndex,
    pub dispatch_table_parameter: OpIndex,
    pub accumulator: Var<Object, AssemblerBytecodeHandlerReducer>,
    pub interpreted_frame_pointer: Var<Word64, AssemblerBytecodeHandlerReducer>,
    pub bytecode_offset: Var<Word64, AssemblerBytecodeHandlerReducer>,
    pub bytecode_array: Var<Object, AssemblerBytecodeHandlerReducer>,
    pub dispatch_table: Var<Word64, AssemblerBytecodeHandlerReducer>,
}

rt::derives!(BytecodeHandlerReducer, base: BuiltinsReducer);

impl BytecodeHandlerReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        BuiltinsReducer::construct(self);
        self.m().isolate = self.asm().data().isolate();
        self.m().graph_zone = self.asm().data().graph_zone();
        self.m().data = (*self.asm().data().bytecode_handler_data()).deref_mut_2();
        self.m().bytecode_offset_parameter = OpIndex::new();
        self.m().dispatch_table_parameter = OpIndex::new();
        self.m().accumulator = Var::<Object, AssemblerBytecodeHandlerReducer>::from_assembler_op_interface(self.p());
        self.m().interpreted_frame_pointer =
            Var::<Word64, AssemblerBytecodeHandlerReducer>::from_assembler_op_interface(self.p());
        self.m().bytecode_offset =
            Var::<Word64, AssemblerBytecodeHandlerReducer>::from_assembler_op_interface(self.p());
        self.m().bytecode_array = Var::<Object, AssemblerBytecodeHandlerReducer>::from_assembler_op_interface(self.p());
        self.m().dispatch_table = Var::<Word64, AssemblerBytecodeHandlerReducer>::from_assembler_op_interface(self.p());
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBytecodeHandlerReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // If the following check fails the handler does not use the
        // accumulator in the way described in the bytecode definitions in
        // bytecodes.h.
        // DCHECK_EQ(data.implicit_register_use, Bytecodes::get_implicit_register_use(data.bytecode));
        BuiltinsReducer::destroy(self);
    }

    #[inline]
    pub unsafe fn initialize_parameters(
        &self,
        accumulator: V<Object>,
        bytecode_array: V<BytecodeArray>,
        bytecode_offset: V<Word64>,
        dispatch_table: V<Word64>,
    ) {
        self.accumulator
            .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(accumulator);
        self.bytecode_array.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            V::<Object>::from_v_bytecode_array(bytecode_array),
        );
        self.bytecode_offset.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(bytecode_offset),
        );
        self.dispatch_table.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(dispatch_table),
        );
    }

    #[inline]
    pub unsafe fn get_accumulator(&self) -> V<Object> {
        // DCHECK(Bytecodes::reads_accumulator(data.bytecode));
        self.track_register_use(implicit_register_use::READ_ACCUMULATOR);
        self.accumulator.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
    }

    #[inline]
    pub unsafe fn set_accumulator(&self, value: V<Object>) {
        // DCHECK(Bytecodes::writes_accumulator(data.bytecode));
        self.track_register_use(implicit_register_use::WRITE_ACCUMULATOR);
        self.accumulator.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(value);
    }

    #[inline]
    pub unsafe fn get_context(&self) -> V<Context> { V::cast(self.load_register(Register::current_context())) }

    #[inline]
    pub unsafe fn dispatch(&self) {
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).code_comment(
            MessageWithSourceLocation::new(
                c"========= Dispatch".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_922_VALUE.p() }),
            ),
        );
        // DCHECK_IMPLIES(Bytecodes::makes_call_along_critical_path(data.bytecode), data.made_call);
        let target_offset =
            self.advance(ConstOrV::<Word64, usize, optional_2<usize>>::new(self.current_bytecode_size() as usize));
        let target_bytecode = self.load_bytecode(target_offset);
        self.dispatch_to_bytecode_with_optional_star_lookahead(target_bytecode);
    }

    #[inline]
    pub unsafe fn dispatch_to_bytecode_with_optional_star_lookahead(&self, target_bytecode: V<Word64>) {
        if Bytecodes::is_star_lookahead(self.data.bytecode, self.operand_scale()) {
            self.star_dispatch_lookahead(target_bytecode);
        }
        self.dispatch_to_bytecode(target_bytecode, self.bytecode_offset());
    }

    #[inline]
    pub unsafe fn dispatch_to_bytecode(&self, target_bytecode: V<Word64>, new_bytecode_offset: V<Word64>) {
        let target_code_entry = V::<Word64>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .load_off_heap_optional_op_index(
                    self.dispatch_table_pointer().base,
                    OptionalOpIndex::from_op_index(target_bytecode.base),
                    0,
                    MemoryRepresentation::uint_ptr(),
                ),
        );
        self.dispatch_to_bytecode_handler_entry(target_code_entry, new_bytecode_offset);
    }

    #[inline]
    pub unsafe fn dispatch_to_bytecode_handler_entry(&self, handler_entry: V<Word64>, bytecode_offset: V<Word64>) {
        self.tail_call_bytecode_dispatch(
            Ptr::to(&mut InterpreterDispatchDescriptor::new().base.base),
            handler_entry,
            self.accumulator.get::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
            bytecode_offset,
            self.bytecode_array_tagged_pointer(),
            self.dispatch_table_pointer(),
        );
    }

    #[inline]
    pub unsafe fn star_dispatch_lookahead(&self, target_bytecode: V<Word64>) { unimplemented!() }

    #[inline]
    pub unsafe fn tail_call_bytecode_dispatch(
        &self,
        descriptor: Ptr<CallInterfaceDescriptor>,
        target: V<Word64>,
        args: V<Object>,
        args_2: V<Word64>,
        args_3: V<BytecodeArray>,
        args_4: V<Word64>,
    ) {
        // DCHECK_EQ(descriptor.GetParameterCount(), sizeof...(Args));
        let call_descriptor = Linkage::get_bytecode_dispatch_call_descriptor(
            self.graph_zone.to_zone_ptr(),
            descriptor,
            descriptor.get_stack_parameter_count(),
        );
        let ts_call_descriptor = TSCallDescriptor::create(
            call_descriptor,
            CanThrow::new(false),
            LazyDeoptOnThrow::new(false),
            self.graph_zone.to_zone_ptr(),
            Ptr::null(),
        );
        let mut t = rt::room!([OpIndex; 4]);
        *t.p().cast::<OpIndex>().m() = args.base;
        *t.p().cast::<OpIndex>().add(1).m() = args_2.base;
        *t.p().cast::<OpIndex>().add(2).m() = args_3.base;
        *t.p().cast::<OpIndex>().add(3).m() = args_4.base;
        let arguments = initializer_list::<OpIndex>::of(t.p().raw());
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).tail_call(
            V::from_v_word64_word_with_bits(target),
            vector_of_initializer_list(arguments),
            ts_call_descriptor,
        );
    }

    #[inline]
    pub unsafe fn advance(&self, delta: ConstOrV<Word64, usize, optional_2<usize>>) -> V<Word64> {
        let next_offset = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .word_ptr_add(ConstOrV::from_v(self.bytecode_offset()), delta);
        self.bytecode_offset.assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
            ConstOrV::<Word64, usize, optional_2<usize>>::from_v(next_offset),
        );
        next_offset
    }

    #[inline]
    pub unsafe fn load_register(&self, reg: Register) -> V<Object> {
        let offset = reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        V::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).load_off_heap_i32(
                self.get_interpreted_frame_pointer().base,
                offset,
                MemoryRepresentation::any_tagged(),
            ),
        )
    }

    #[inline]
    pub unsafe fn get_interpreted_frame_pointer(&self) -> V<Word64> {
        if !self
            .interpreted_frame_pointer
            .get::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .valid()
        {
            self.interpreted_frame_pointer
                .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(ConstOrV::<
                    Word64,
                    usize,
                    optional_2<usize>,
                >::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .parent_frame_pointer(),
                ));
        } else if Bytecodes::makes_call_along_critical_path(self.data.bytecode)
            && self.data.made_call
            && self.data.reloaded_frame_ptr
        {
            self.interpreted_frame_pointer
                .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(ConstOrV::<
                    Word64,
                    usize,
                    optional_2<usize>,
                >::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .parent_frame_pointer(),
                ));
            self.data.m().reloaded_frame_ptr = true;
        }
        self.interpreted_frame_pointer.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
    }

    #[inline]
    pub unsafe fn bytecode_offset(&self) -> V<Word64> {
        if Bytecodes::makes_call_along_critical_path(self.data.bytecode)
            && self.data.made_call
            && eq_op_index(
                self.bytecode_offset
                    .to_optional_op_index::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                self.bytecode_offset_parameter,
            )
        {
            self.bytecode_offset
                .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(ConstOrV::<
                    Word64,
                    usize,
                    optional_2<usize>,
                >::from_v(
                    self.reload_bytecode_offset(),
                ));
        }
        self.bytecode_offset.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
    }

    #[inline]
    pub unsafe fn reload_bytecode_offset(&self) -> V<Word64> {
        let offset = self.load_and_untag_register(Register::bytecode_offset());
        if self.operand_scale() == operand_scale::SINGLE {
            return offset;
        }
        // Add one to the offset such that it points to the actual bytecode rather
        // than the Wide / ExtraWide prefix bytecode.
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .word_ptr_add(ConstOrV::from_v(offset), ConstOrV::<Word64, usize, optional_2<usize>>::new(1))
    }

    #[inline]
    pub unsafe fn load_bytecode(&self, bytecode_offset: V<Word64>) -> V<Word64> {
        let bytecode = V::<Word32>::from_op_index(
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .load_optional_op_index(
                    self.bytecode_array_tagged_pointer().base,
                    OptionalOpIndex::from_op_index(bytecode_offset.base),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::uint8(),
                    HEAP_OBJECT_TAG,
                    0,
                ),
        );
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .change_uint32_to_uint_ptr(bytecode)
    }

    #[inline]
    pub unsafe fn load_and_untag_register(&self, reg: Register) -> V<Word64> {
        let base = self.get_interpreted_frame_pointer();
        let mut index = reg.to_operand().wrapping_mul(SYSTEM_POINTER_SIZE);
        if smi_values_are32_bits() {
            index = index.wrapping_add(4);
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .change_int32_to_int_ptr(ConstOrV::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .load_off_heap_i32(base.base, index, MemoryRepresentation::int32()),
                ))
        } else {
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .change_int32_to_int_ptr(ConstOrV::from_v(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .untag_smi_assembler(V::from_op_index(
                            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                                .load_off_heap_i32(base.base, index, MemoryRepresentation::tagged_signed()),
                        )),
                ))
        }
    }

    /// TODO(nicohartmann): Consider providing a V<ExternalReference>.
    #[inline]
    pub unsafe fn dispatch_table_pointer(&self) -> V<Word64> {
        if Bytecodes::makes_call_along_critical_path(self.data.bytecode)
            && self.data.made_call
            && eq_op_index(
                self.dispatch_table
                    .to_optional_op_index::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>(),
                self.dispatch_table_parameter,
            )
        {
            self.dispatch_table
                .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(ConstOrV::<
                    Word64,
                    usize,
                    optional_2<usize>,
                >::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                        .external_constant(ExternalReference::interpreter_dispatch_table_address(self.isolate)),
                ));
        }
        self.dispatch_table.to_v::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
    }

    #[inline]
    pub unsafe fn bytecode_array_tagged_pointer(&self) -> V<BytecodeArray> {
        // Force a re-load of the bytecode array after every call in case the
        // debugger has been activated.
        if !self.data.bytecode_array_valid {
            self.bytecode_array
                .assign::<_, EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, List1_2>(
                    self.load_register(Register::bytecode_array()),
                );
            self.data.m().bytecode_array_valid = true;
        }
        V::cast_op_index(self.bytecode_array.to_op_index::<List1_2>())
    }

    #[inline]
    pub unsafe fn operand_offset(&self, operand_index: i32) -> i32 {
        Bytecodes::get_operand_offset(self.bytecode(), operand_index, self.operand_scale())
    }

    #[inline]
    pub unsafe fn bytecode(&self) -> Bytecode { self.data.bytecode }

    #[inline]
    pub unsafe fn operand_scale(&self) -> OperandScale { self.data.operand_scale }

    #[inline]
    pub unsafe fn current_bytecode_size(&self) -> i32 { Bytecodes::size(self.data.bytecode, self.data.operand_scale) }

    #[inline]
    pub unsafe fn track_register_use(&self, use_: ImplicitRegisterUse) {
        self.data.m().implicit_register_use = bitor(self.data.implicit_register_use, use_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberBuiltinsBytecodeHandlerAssembler {
    pub base: AssemblerBytecodeHandlerReducer,
}

rt::derives!(NumberBuiltinsBytecodeHandlerAssembler, base: AssemblerBytecodeHandlerReducer);

impl NumberBuiltinsBytecodeHandlerAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { AssemblerBytecodeHandlerReducer::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, data: Ptr<PipelineData>, graph: Ptr<Graph>, phase_zone: Ptr<Zone>) {
        AssemblerBytecodeHandlerReducer::construct(self, data, graph, graph, phase_zone);
    }

    #[inline]
    pub unsafe fn emit_bytecode_handler_prolog(&self) {
        // Bind an entry block.
        self.base_reducer_stack.asm().bind(self.base_reducer_stack.asm().new_block());
        // Initialize parameters.
        let acc =
            rt::base_after!(self.base_reducer_stack.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .parameter::<Object>(InterpreterDispatchDescriptorParameterIndices::Accumulator as i32, Ptr::null());
        let bytecode_offset =
            rt::base_after!(self.base_reducer_stack.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .parameter_word64(InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32, Ptr::null());
        let bytecode_array =
            rt::base_after!(self.base_reducer_stack.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .parameter::<BytecodeArray>(
                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                Ptr::null(),
            );
        let dispatch_table =
            rt::base_after!(self.base_reducer_stack.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .parameter_word64(InterpreterDispatchDescriptorParameterIndices::DispatchTable as i32, Ptr::null());
        rt::base_after!(self.base_reducer_stack.asm(), AssemblerData, BytecodeHandlerReducer).initialize_parameters(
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

rt::derives!(BitwiseNotAssemblerTS, base: NumberBuiltinsBytecodeHandlerAssembler);

impl BitwiseNotAssemblerTS {
    pub unsafe fn generate_bitwise_not_impl(&self) {
        let value = self.base_reducer_stack.get_accumulator();
        let context = self.base_reducer_stack.get_context();
        self.base_reducer_stack.set_embedded_feedback(
            self.base_reducer_stack.bytecode_array_tagged_pointer(),
            rt::base_after!(self.base_reducer_stack.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .word_ptr_add(
                    ConstOrV::from_v(self.base_reducer_stack.bytecode_offset()),
                    ConstOrV::<Word64, usize, optional_2<usize>>::new(
                        self.base_reducer_stack.operand_offset(UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX) as usize,
                    ),
                ),
        );
        let result = self.base_reducer_stack.bitwise_not(context, value);
        self.base_reducer_stack.set_accumulator(result);
        self.base_reducer_stack.update_feedback();
        self.base_reducer_stack.dispatch();
    }

    #[inline]
    pub unsafe fn destroy(&self) { NumberBuiltinsBytecodeHandlerAssembler::destroy(self); }
}

pub unsafe fn bitwise_not_assembler_ts_generate(
    data: Ptr<PipelineData>,
    isolate: Ptr<Isolate>,
    graph: Ptr<Graph>,
    zone: Ptr<Zone>,
) {
    rt::object!(assembler = BitwiseNotAssemblerTS::construct(data, isolate, graph, zone));
    assembler.emit_bytecode_handler_prolog();
    let catch_block = assembler.new_block();
    let _catch_scope =
        rt::scoped(CatchScopeImpl::<AssemblerBytecodeHandlerReducer>::new(assembler.cast(), catch_block));
    assembler.generate_bitwise_not_impl();
    assembler.base_reducer_stack.emit_epilog(catch_block);
}

impl BitwiseNotAssemblerTS {
    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        isolate: Ptr<Isolate>,
        graph: Ptr<Graph>,
        phase_zone: Ptr<Zone>,
    ) {
        NumberBuiltinsBytecodeHandlerAssembler::construct(self, data, graph, phase_zone);
    }
}

impl rt::Destroy for BitwiseNotAssemblerTS {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitwiseNotAssemblerTS) { BitwiseNotAssemblerTS::destroy(&*this) }
}
