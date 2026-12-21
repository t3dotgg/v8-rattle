// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-generator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::source_location::source_location;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1556_VALUE, SOURCE_LOCATION_IMPL_169_VALUE, SOURCE_LOCATION_IMPL_1701_VALUE,
    SOURCE_LOCATION_IMPL_2035_VALUE, SOURCE_LOCATION_IMPL_22_VALUE, SOURCE_LOCATION_IMPL_562_VALUE,
    SOURCE_LOCATION_IMPL_590_VALUE, SOURCE_LOCATION_IMPL_831_VALUE, SOURCE_LOCATION_IMPL_948_VALUE,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, IndexAdvanceMode};
use crate::src::codegen::interface_descriptors::{
    ResumeGeneratorBaselineDescriptorParameterIndices, ResumeGeneratorDescriptorParameterIndices,
    SuspendGeneratorBaselineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, MachineRepresentationOf, MachineTypeOfSmi, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
};
use crate::src::common::globals::GotoHint;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::contexts::Context;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GeneratorBuiltinsAssembler, base: CodeStubAssembler);

impl GeneratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub unsafe fn load_parameter_count_without_receiver_from_baseline(&self) -> TNode<IntPtrT> {
        let parameter_count =
            self.load_bytecode_array_parameter_count_without_receiver(self.load_bytecode_array_from_baseline());
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_int32_t(parameter_count)),
        ))
    }

    /// Currently, AsyncModules in V8 are built on top of JSAsyncFunctionObjects
    /// with an initial yield. Thus, we need some way to 'resume' the
    /// underlying JSAsyncFunctionObject owned by an AsyncModule. To support this
    /// the body of resume is factored out below, and shared by JSGeneratorObject
    /// prototype methods as well as AsyncModuleEvaluate. The only difference
    /// between AsyncModuleEvaluate and JSGeneratorObject::PrototypeNext is
    /// the expected receiver.
    pub unsafe fn inner_resume(
        &self,
        args: Ptr<CodeStubArguments>,
        receiver: TNode<JSGeneratorObject>,
        value: TNode<Object>,
        context: TNode<Context>,
        resume_mode: ResumeMode,
        method_name: Ptr<i8>,
    ) {
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
        );
        rt::object!(
            if_receiverisclosed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_receiverisrunning =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let closed = self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED);
        self.goto_if(
            TNode::from_t_node(self.smi_equal(receiver_continuation, closed)),
            if_receiverisclosed,
            GotoHint::None,
        );
        rt::dcheck!(JSGeneratorObject::GENERATOR_EXECUTING < JSGeneratorObject::GENERATOR_CLOSED);
        self.goto_if(
            TNode::from_t_node(self.smi_less_than(receiver_continuation, closed)),
            if_receiverisrunning,
            GotoHint::None,
        );
        // Remember the {resume_mode} for the {receiver}.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            self.smi_constant_resume_mode(resume_mode),
        );
        // Resume the {receiver} using our trampoline.
        // Close the generator if there was an exception.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_final_return =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result: TNode<JSAny> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.call_builtin_with_2_args::<JSAny, Object, JSGeneratorObject>(
                builtin::ResumeGeneratorTrampoline,
                TNode::from_t_node_context(context),
                value,
                receiver,
            )
        };
        // If the generator is not suspended (i.e., its state is 'executing'),
        // close it and wrap the return value in IteratorResult.
        let result_continuation = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
        );
        // The generator function should not close the generator by itself, let's
        // check it is indeed not closed yet.
        let executing = self.smi_constant_i32(JSGeneratorObject::GENERATOR_EXECUTING);
        self.goto_if(
            TNode::from_t_node(self.smi_equal(result_continuation, executing)),
            if_final_return,
            GotoHint::None,
        );
        args.pop_and_return(result);
        self.bind(if_final_return);
        // Close the generator.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
            closed,
        );
        // Return the wrapped result.
        args.pop_and_return(self.call_builtin_with_2_args::<JSAny, JSAny, ReadOnly<True>>(
            builtin::CreateIterResultObject,
            TNode::from_t_node_context(context),
            result,
            self.true_constant(),
        ));
        self.bind(if_receiverisclosed);
        // The {receiver} is closed already.
        let builtin_result: TNode<JSAny> = match resume_mode {
            ResumeMode::Next => self.call_builtin_with_2_args::<JSAny, ReadOnly<Undefined>, ReadOnly<True>>(
                builtin::CreateIterResultObject,
                TNode::from_t_node_context(context),
                self.undefined_constant(),
                self.true_constant(),
            ),
            ResumeMode::Return => self.call_builtin_with_2_args::<JSAny, Object, ReadOnly<True>>(
                builtin::CreateIterResultObject,
                TNode::from_t_node_context(context),
                value,
                self.true_constant(),
            ),
            ResumeMode::Throw => {
                self.call_runtime_with_arg::<JSAny>(FunctionId::Throw, TNode::from_t_node_context(context), value)
            }
            ResumeMode::Rethrow => {
                // Currently only async generators use this mode.
                unreachable!()
            }
            ResumeMode::NextTrySkipAlloc | ResumeMode::NextAllocSkipped => {
                // Handshake states only set by optimized callers or the generator body.
                unreachable!()
            }
        };
        args.pop_and_return(builtin_result);
        self.bind(if_receiverisrunning);
        self.throw_type_error(context, MessageTemplate::GeneratorRunning, Ptr::null(), Ptr::null());
        self.bind(if_exception);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
            closed,
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }

    pub unsafe fn generator_prototype_resume(
        &self,
        args: Ptr<CodeStubArguments>,
        receiver: TNode<Object>,
        value: TNode<Object>,
        context: TNode<Context>,
        resume_mode: ResumeMode,
        method_name: Ptr<i8>,
    ) {
        // Check if the {receiver} is actually a JSGeneratorObject.
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_GENERATOR_OBJECT_TYPE, method_name);
        let generator = cast!(self, receiver, Object, JSGeneratorObject);
        self.inner_resume(args, generator, value, context, resume_mode, method_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncModuleEvaluateAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(AsyncModuleEvaluateAssembler, base: GeneratorBuiltinsAssembler);

impl AsyncModuleEvaluateAssembler {
    pub unsafe fn generate_async_module_evaluate_impl(&self) {
        let value_arg: i32 = 0;
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78::JSActualArgumentsCount);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(value_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2035_VALUE.p() }),
        );
        // AsyncModules act like JSAsyncFunctions. Thus we check here
        // that the {receiver} is a JSAsyncFunction.
        let method_name = c"[AsyncModule].evaluate".p();
        self.throw_if_not_instance_type(context, receiver, instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE, method_name);
        let async_function = cast!(self, receiver, Object, JSAsyncFunctionObject);
        self.inner_resume(
            args,
            TNode::from_t_node_js_async_function_object(async_function),
            value,
            context,
            ResumeMode::Next,
            method_name,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncModuleEvaluate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncModuleEvaluateAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncModuleEvaluate".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            156,
        );
        assembler.emit_builtin_prolog(builtin::AsyncModuleEvaluate);
        assembler.generate_async_module_evaluate_impl();
    }
}

impl AsyncModuleEvaluateAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncModuleEvaluateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncModuleEvaluateAssembler) { AsyncModuleEvaluateAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.next
    pub unsafe fn GeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        rt::object!(assembler = GeneratorPrototypeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"GeneratorPrototypeNext".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            177,
        );
        assembler.emit_builtin_prolog(builtin::GeneratorPrototypeNext);
        assembler.generate_generator_prototype_next_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeNextAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(GeneratorPrototypeNextAssembler, base: GeneratorBuiltinsAssembler);

impl GeneratorPrototypeNextAssembler {
    pub unsafe fn generate_generator_prototype_next_impl(&self) {
        let value_arg: i32 = 0;
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98::JSActualArgumentsCount);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(value_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1701_VALUE.p() }),
        );
        self.generator_prototype_resume(
            args,
            receiver,
            value,
            context,
            ResumeMode::Next,
            c"[Generator].prototype.next".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-generator.prototype.next
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for GeneratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeNextAssembler) { GeneratorPrototypeNextAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.return
    pub unsafe fn GeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        rt::object!(assembler = GeneratorPrototypeReturnAssembler::construct(state));
        state.set_initial_debug_information(
            c"GeneratorPrototypeReturn".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            193,
        );
        assembler.emit_builtin_prolog(builtin::GeneratorPrototypeReturn);
        assembler.generate_generator_prototype_return_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeReturnAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(GeneratorPrototypeReturnAssembler, base: GeneratorBuiltinsAssembler);

impl GeneratorPrototypeReturnAssembler {
    pub unsafe fn generate_generator_prototype_return_impl(&self) {
        let value_arg: i32 = 0;
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99::JSActualArgumentsCount);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(value_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_562_VALUE.p() }),
        );
        self.generator_prototype_resume(
            args,
            receiver,
            value,
            context,
            ResumeMode::Return,
            c"[Generator].prototype.return".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-generator.prototype.return
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for GeneratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeReturnAssembler) {
        GeneratorPrototypeReturnAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.throw
    pub unsafe fn GeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        rt::object!(assembler = GeneratorPrototypeThrowAssembler::construct(state));
        state.set_initial_debug_information(
            c"GeneratorPrototypeThrow".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            209,
        );
        assembler.emit_builtin_prolog(builtin::GeneratorPrototypeThrow);
        assembler.generate_generator_prototype_throw_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeThrowAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(GeneratorPrototypeThrowAssembler, base: GeneratorBuiltinsAssembler);

impl GeneratorPrototypeThrowAssembler {
    pub unsafe fn generate_generator_prototype_throw_impl(&self) {
        let exception_arg: i32 = 0;
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100::JSActualArgumentsCount);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let exception = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(exception_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1556_VALUE.p() }),
        );
        self.generator_prototype_resume(
            args,
            receiver,
            exception,
            context,
            ResumeMode::Throw,
            c"[Generator].prototype.throw".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for GeneratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeThrowAssembler) { GeneratorPrototypeThrowAssembler::destroy(&*this) }
}

impl Generate {
    /// TODO(cbruni): Merge with corresponding bytecode handler.
    pub unsafe fn SuspendGeneratorBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
        rt::object!(assembler = SuspendGeneratorBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"SuspendGeneratorBaseline".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            225,
        );
        assembler.emit_builtin_prolog(builtin::SuspendGeneratorBaseline);
        assembler.generate_suspend_generator_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(SuspendGeneratorBaselineAssembler, base: GeneratorBuiltinsAssembler);

impl SuspendGeneratorBaselineAssembler {
    pub unsafe fn generate_suspend_generator_baseline_impl(&self) {
        let generator = self.parameter(
            SuspendGeneratorBaselineDescriptorParameterIndices::GeneratorObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_948_VALUE.p() }),
        );
        let context = self.load_context_from_baseline();
        self.base_torque_generated_exported_macros_assembler.StoreJSGeneratorObjectContext(generator, context);
        let parameter_count = self.load_parameter_count_without_receiver_from_baseline();
        let suspend_id =
            self.smi_tag(self.unchecked_parameter(SuspendGeneratorBaselineDescriptorParameterIndices::SuspendId));
        self.base_torque_generated_exported_macros_assembler.StoreJSGeneratorObjectContinuation(generator, suspend_id);
        // Store the bytecode offset in the [input_or_debug_pos] field, to be used by
        // the inspector.
        let bytecode_offset =
            self.smi_tag(self.unchecked_parameter(SuspendGeneratorBaselineDescriptorParameterIndices::BytecodeOffset));
        // Avoid the write barrier by using the generic helper.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            bytecode_offset,
        );
        let parameters_and_registers =
            self.base_torque_generated_exported_macros_assembler.LoadJSGeneratorObjectParametersAndRegisters(generator);
        let parameters_and_registers_length =
            self.load_fixed_array_base_length(TNode::from_t_node_fixed_array(parameters_and_registers));
        // Copy over the function parameters
        let parameter_base_index =
            self.int_ptr_constant(Register::from_parameter_index(0).to_operand().wrapping_add(1) as isize);
        self.fast_check(self.uint_ptr_less_than(
            TNode::from_t_node_int_ptr_t(parameter_count),
            TNode::from_t_node_int_ptr_t(parameters_and_registers_length),
        ));
        let parent_frame_pointer = self.load_parent_frame_pointer();
        self.build_fast_loop(
            self.int_ptr_constant(0),
            parameter_count,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(
                    move |index: *mut TNode<IntPtrT>| {
                        let index = *index;
                        let reg_index = self.int_ptr_add(parameter_base_index, index);
                        let value = self.load_full_tagged_with_offset(
                            parent_frame_pointer.to_node_ptr(),
                            self.times_system_pointer_size(reg_index),
                        );
                        self.unsafe_store_fixed_array_element_int_ptr_t_object(
                            parameters_and_registers,
                            index,
                            value,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            0,
                        );
                    }
                ))
                .0,
            ),
            1,
            CodeStubAssembler::NO_LOOP_UNROLLING,
            IndexAdvanceMode::Post,
        );
        // Iterate over register file and write values into array.
        // The mapping of register to array index must match that used in
        // BytecodeGraphBuilder::visit_resume_generator.
        let register_base_index =
            self.int_ptr_add(parameter_count, self.int_ptr_constant(Register::new(0).to_operand() as isize));
        let register_count =
            self.unchecked_parameter(SuspendGeneratorBaselineDescriptorParameterIndices::RegisterCount);
        let end_index = self.int_ptr_add(parameter_count, register_count);
        self.fast_check(self.uint_ptr_less_than(
            TNode::from_t_node_int_ptr_t(end_index),
            TNode::from_t_node_int_ptr_t(parameters_and_registers_length),
        ));
        self.build_fast_loop(
            parameter_count,
            end_index,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(
                    move |index: *mut TNode<IntPtrT>| {
                        let index = *index;
                        let reg_index = self.int_ptr_sub(register_base_index, index);
                        let value = self.load_full_tagged_with_offset(
                            parent_frame_pointer.to_node_ptr(),
                            self.times_system_pointer_size(reg_index),
                        );
                        self.unsafe_store_fixed_array_element_int_ptr_t_object(
                            parameters_and_registers,
                            index,
                            value,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                            0,
                        );
                    }
                ))
                .0,
            ),
            1,
            CodeStubAssembler::NO_LOOP_UNROLLING,
            IndexAdvanceMode::Post,
        );
        // The return value is unused, defaulting to undefined.
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SuspendGeneratorBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::parameter::<JSGeneratorObject>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: SuspendGeneratorBaselineDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for SuspendGeneratorBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendGeneratorBaselineAssembler) {
        SuspendGeneratorBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    /// TODO(cbruni): Merge with corresponding bytecode handler.
    pub unsafe fn ResumeGeneratorBaseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
        rt::object!(assembler = ResumeGeneratorBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"ResumeGeneratorBaseline".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            285,
        );
        assembler.emit_builtin_prolog(builtin::ResumeGeneratorBaseline);
        assembler.generate_resume_generator_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorBaselineAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(ResumeGeneratorBaselineAssembler, base: GeneratorBuiltinsAssembler);

impl ResumeGeneratorBaselineAssembler {
    pub unsafe fn generate_resume_generator_baseline_impl(&self) {
        let generator = self.parameter(
            ResumeGeneratorBaselineDescriptorParameterIndices::GeneratorObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_169_VALUE.p() }),
        );
        let parameter_count = self.load_parameter_count_without_receiver_from_baseline();
        let parameters_and_registers =
            self.base_torque_generated_exported_macros_assembler.LoadJSGeneratorObjectParametersAndRegisters(generator);
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        let register_base_index =
            self.int_ptr_add(parameter_count, self.int_ptr_constant(Register::new(0).to_operand() as isize));
        let register_count = self.unchecked_parameter(ResumeGeneratorBaselineDescriptorParameterIndices::RegisterCount);
        let end_index = self.int_ptr_add(parameter_count, register_count);
        let parameters_and_registers_length =
            self.load_fixed_array_base_length(TNode::from_t_node_fixed_array(parameters_and_registers));
        self.fast_check(self.uint_ptr_less_than(
            TNode::from_t_node_int_ptr_t(end_index),
            TNode::from_t_node_int_ptr_t(parameters_and_registers_length),
        ));
        let parent_frame_pointer = self.load_parent_frame_pointer();
        self.build_fast_loop(
            parameter_count,
            end_index,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!(
                    move |index: *mut TNode<IntPtrT>| {
                        let index = *index;
                        let value = self.unsafe_load_fixed_array_element(parameters_and_registers, index, 0);
                        let reg_index = self.int_ptr_sub(register_base_index, index);
                        self.store_full_tagged_no_write_barrier_int_ptr_t(
                            parent_frame_pointer,
                            self.times_system_pointer_size(reg_index),
                            value,
                        );
                        self.unsafe_store_fixed_array_element_int_ptr_t_object(
                            parameters_and_registers,
                            index,
                            TNode::from_t_node_stale_register(self.stale_register_constant()),
                            WriteBarrierMode::SKIP_WRITE_BARRIER,
                            0,
                        );
                    }
                ))
                .0,
            ),
            1,
            CodeStubAssembler::NO_LOOP_UNROLLING,
            IndexAdvanceMode::Post,
        );
        self.return_(
            self.base_torque_generated_exported_macros_assembler.LoadJSGeneratorObjectInputOrDebugPos(generator),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ResumeGeneratorBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::parameter::<JSGeneratorObject>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: ResumeGeneratorBaselineDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for ResumeGeneratorBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorBaselineAssembler) { ResumeGeneratorBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ResumeGeneratorTrampoline_WithCatch(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ResumeGeneratorTrampolineWithCatchAssembler::construct(state));
        state.set_initial_debug_information(
            c"ResumeGeneratorTrampoline_WithCatch".p(),
            c"../../src/builtins/builtins-generator-gen.cc".p(),
            319,
        );
        assembler.emit_builtin_prolog(builtin::ResumeGeneratorTrampoline_WithCatch);
        assembler.generate_resume_generator_trampoline_with_catch_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorTrampolineWithCatchAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

rt::derives!(ResumeGeneratorTrampolineWithCatchAssembler, base: GeneratorBuiltinsAssembler);

impl ResumeGeneratorTrampolineWithCatchAssembler {
    pub unsafe fn generate_resume_generator_trampoline_with_catch_impl(&self) {
        let value = self.parameter::<Object>(
            ResumeGeneratorDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_22_VALUE.p() }),
        );
        let receiver = self.parameter::<JSGeneratorObject>(
            ResumeGeneratorDescriptorParameterIndices::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_590_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ResumeGeneratorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_831_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let result: TNode<JSAny> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.call_builtin_with_2_args::<JSAny, Object, JSGeneratorObject>(
                builtin::ResumeGeneratorTrampoline,
                TNode::from_t_node_context(context),
                value,
                receiver,
            )
        };
        self.return_(TNode::from_t_node_js_any(result));
        self.bind(if_exception);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
            self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED),
        );
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { GeneratorBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ResumeGeneratorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        GeneratorBuiltinsAssembler::construct(self, state);
    }
}

impl rt::Destroy for ResumeGeneratorTrampolineWithCatchAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorTrampolineWithCatchAssembler) {
        ResumeGeneratorTrampolineWithCatchAssembler::destroy(&*this)
    }
}
