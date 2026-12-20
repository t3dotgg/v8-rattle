// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-generator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_91;
use crate::lib::source_location::source_location;
use crate::src::base::logging::unreachable;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1291_VALUE, SOURCE_LOCATION_IMPL_1487_VALUE, SOURCE_LOCATION_IMPL_1758_VALUE,
    SOURCE_LOCATION_IMPL_1918_VALUE, SOURCE_LOCATION_IMPL_2036_VALUE, SOURCE_LOCATION_IMPL_756_VALUE,
    SOURCE_LOCATION_IMPL_827_VALUE, SOURCE_LOCATION_IMPL_960_VALUE, SOURCE_LOCATION_IMPL_979_VALUE,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, IndexAdvanceMode};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::interface_descriptors::{
    ResumeGeneratorBaselineDescriptorParameterIndices, ResumeGeneratorDescriptorParameterIndices,
    SuspendGeneratorBaselineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_OBJECT, RawPtrT, TNode, Word32T,
    WordT,
};
use crate::src::common::globals::GotoHint;
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_generator::{JSGeneratorObject, ResumeMode};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl GeneratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn load_parameter_count_without_receiver_from_baseline(this: *mut Self) -> TNode<IntPtrT> {
        let parameter_count = CodeStubAssembler::load_bytecode_array_parameter_count_without_receiver(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_bytecode_array_from_baseline(this as *mut CodeStubAssembler),
        );
        CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(parameter_count),
            )),
        )
    }

    /// Currently, AsyncModules in V8 are built on top of JSAsyncFunctionObjects
    /// with an initial yield. Thus, we need some way to 'resume' the
    /// underlying JSAsyncFunctionObject owned by an AsyncModule. To support this
    /// the body of resume is factored out below, and shared by JSGeneratorObject
    /// prototype methods as well as AsyncModuleEvaluate. The only difference
    /// between AsyncModuleEvaluate and JSGeneratorObject::PrototypeNext is
    /// the expected receiver.
    pub unsafe fn inner_resume(
        this: *mut Self,
        args: *mut CodeStubArguments,
        receiver: TNode<JSGeneratorObject>,
        value: TNode<Object>,
        context: TNode<Context>,
        resume_mode: ResumeMode,
        method_name: *const i8,
    ) {
        // Check if the {receiver} is running or already closed.
        let receiver_continuation = CodeStubAssembler::load_object_field_smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
        );
        rt::object!(
            if_receiverisclosed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_receiverisrunning = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let closed = CodeAssembler::smi_constant_i32(
            &raw mut (*this).base.base_code_assembler,
            JSGeneratorObject::GENERATOR_CLOSED,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                this as *mut CodeStubAssembler,
                receiver_continuation,
                closed,
            )),
            if_receiverisclosed,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_less_than(
                this as *mut CodeStubAssembler,
                receiver_continuation,
                closed,
            )),
            if_receiverisrunning,
            GotoHint::None,
        );
        // Remember the {resume_mode} for the {receiver}.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            CodeAssembler::smi_constant_resume_mode(&raw mut (*this).base.base_code_assembler, resume_mode),
        );
        // Resume the {receiver} using our trampoline.
        // Close the generator if there was an exception.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_final_return = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result: TNode<UnionHeapNumberBigInt> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeAssembler::call_builtin::<Object, JSGeneratorObject, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::from_t_node_context(context),
                value,
                receiver,
            )
        };
        // If the generator is not suspended (i.e., its state is 'executing'),
        // close it and wrap the return value in IteratorResult.
        let result_continuation = CodeStubAssembler::load_object_field_smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
        );
        // The generator function should not close the generator by itself, let's
        // check it is indeed not closed yet.
        let executing = CodeAssembler::smi_constant_i32(
            &raw mut (*this).base.base_code_assembler,
            JSGeneratorObject::GENERATOR_EXECUTING,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                this as *mut CodeStubAssembler,
                result_continuation,
                executing,
            )),
            if_final_return,
            GotoHint::None,
        );
        CodeStubArguments::pop_and_return(args, result);
        bind!(this, if_final_return);
        // Close the generator.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
            closed,
        );
        // Return the wrapped result.
        CodeStubArguments::pop_and_return(
            args,
            CodeAssembler::call_builtin::<UnionHeapNumberBigInt, ReadOnly<True>, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                builtin::CreateIterResultObject,
                TNode::<Object>::from_t_node_context(context),
                result,
                CodeStubAssembler::true_constant(this as *mut CodeStubAssembler),
            ),
        );
        bind!(this, if_receiverisclosed);
        // The {receiver} is closed already.
        let builtin_result: TNode<UnionHeapNumberBigInt> = match resume_mode {
            ResumeMode::Next => {
                CodeAssembler::call_builtin::<ReadOnly<Undefined>, ReadOnly<True>, UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::CreateIterResultObject,
                    TNode::<Object>::from_t_node_context(context),
                    CodeStubAssembler::undefined_constant(this as *mut CodeStubAssembler),
                    CodeStubAssembler::true_constant(this as *mut CodeStubAssembler),
                )
            }
            ResumeMode::Return => CodeAssembler::call_builtin::<Object, ReadOnly<True>, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                builtin::CreateIterResultObject,
                TNode::<Object>::from_t_node_context(context),
                value,
                CodeStubAssembler::true_constant(this as *mut CodeStubAssembler),
            ),
            ResumeMode::Throw => CodeAssembler::call_runtime_object_function_id_2::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::Throw,
                TNode::<Object>::from_t_node_context(context),
                value,
            ),
            ResumeMode::Rethrow => {
                // Currently only async generators use this mode.
                unreachable!()
            }
            ResumeMode::NextTrySkipAlloc | ResumeMode::NextAllocSkipped => {
                // Handshake states only set by optimized callers or the generator body.
                unreachable!()
            }
        };
        CodeStubArguments::pop_and_return(args, builtin_result);
        bind!(this, if_receiverisrunning);
        CodeStubAssembler::throw_type_error(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::GeneratorRunning,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
        bind!(this, if_exception);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
            closed,
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
    }

    pub unsafe fn generator_prototype_resume(
        this: *mut Self,
        args: *mut CodeStubArguments,
        receiver: TNode<Object>,
        value: TNode<Object>,
        context: TNode<Context>,
        resume_mode: ResumeMode,
        method_name: *const i8,
    ) {
        // Check if the {receiver} is actually a JSGeneratorObject.
        CodeStubAssembler::throw_if_not_instance_type(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_GENERATOR_OBJECT_TYPE,
            method_name,
        );
        let generator =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_generator_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ));
        Self::inner_resume(this, args, generator, value, context, resume_mode, method_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncModuleEvaluateAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl AsyncModuleEvaluateAssembler {
    pub unsafe fn generate_async_module_evaluate_impl(this: *mut Self) {
        let value_arg: i32 = 0;
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78::JSActualArgumentsCount,
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, value_arg));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1487_VALUE.p() }),
        );
        // AsyncModules act like JSAsyncFunctions. Thus we check here
        // that the {receiver} is a JSAsyncFunction.
        let method_name: *const i8 = c"[AsyncModule].evaluate".as_ptr();
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base,
            context,
            receiver,
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE,
            method_name,
        );
        let async_function = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_function_object_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        GeneratorBuiltinsAssembler::inner_resume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
            TNode::<JSGeneratorObject>::from_t_node_js_async_function_object(async_function),
            value,
            context,
            ResumeMode::Next,
            method_name,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncModuleEvaluate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncModuleEvaluateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncModuleEvaluate".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            156,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AsyncModuleEvaluate);
        AsyncModuleEvaluateAssembler::generate_async_module_evaluate_impl(assembler);
    }
}

impl AsyncModuleEvaluateAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_78,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AsyncModuleEvaluateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncModuleEvaluateAssembler) { AsyncModuleEvaluateAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.next
    pub unsafe fn GeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        rt::object!(assembler = GeneratorPrototypeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GeneratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            177,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::GeneratorPrototypeNext);
        GeneratorPrototypeNextAssembler::generate_generator_prototype_next_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeNextAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl GeneratorPrototypeNextAssembler {
    pub unsafe fn generate_generator_prototype_next_impl(this: *mut Self) {
        let value_arg: i32 = 0;
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98::JSActualArgumentsCount,
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, value_arg));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_827_VALUE.p() }),
        );
        GeneratorBuiltinsAssembler::generator_prototype_resume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
            receiver,
            value,
            context,
            ResumeMode::Next,
            c"[Generator].prototype.next".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-generator.prototype.next
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_98,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.next
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GeneratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeNextAssembler) { GeneratorPrototypeNextAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.return
    pub unsafe fn GeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        rt::object!(assembler = GeneratorPrototypeReturnAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GeneratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::GeneratorPrototypeReturn);
        GeneratorPrototypeReturnAssembler::generate_generator_prototype_return_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeReturnAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl GeneratorPrototypeReturnAssembler {
    pub unsafe fn generate_generator_prototype_return_impl(this: *mut Self) {
        let value_arg: i32 = 0;
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99::JSActualArgumentsCount,
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, value_arg));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_979_VALUE.p() }),
        );
        GeneratorBuiltinsAssembler::generator_prototype_resume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
            receiver,
            value,
            context,
            ResumeMode::Return,
            c"[Generator].prototype.return".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-generator.prototype.return
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_99,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.return
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GeneratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeReturnAssembler) { GeneratorPrototypeReturnAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-generator.prototype.throw
    pub unsafe fn GeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        rt::object!(assembler = GeneratorPrototypeThrowAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GeneratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            209,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::GeneratorPrototypeThrow);
        GeneratorPrototypeThrowAssembler::generate_generator_prototype_throw_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorPrototypeThrowAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl GeneratorPrototypeThrowAssembler {
    pub unsafe fn generate_generator_prototype_throw_impl(this: *mut Self) {
        let exception_arg: i32 = 0;
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100::JSActualArgumentsCount,
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let exception = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(
            args,
            exception_arg,
        ));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1291_VALUE.p() }),
        );
        GeneratorBuiltinsAssembler::generator_prototype_resume(
            this as *mut GeneratorBuiltinsAssembler,
            args,
            receiver,
            exception,
            context,
            ResumeMode::Throw,
            c"[Generator].prototype.throw".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_100,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-generator.prototype.throw
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for GeneratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GeneratorPrototypeThrowAssembler) { GeneratorPrototypeThrowAssembler::destroy(this) }
}

impl Generate {
    /// TODO(cbruni): Merge with corresponding bytecode handler.
    pub unsafe fn SuspendGeneratorBaseline(state: *mut CodeAssemblerState) {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        rt::object!(assembler = SuspendGeneratorBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SuspendGeneratorBaseline".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            225,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::SuspendGeneratorBaseline);
        SuspendGeneratorBaselineAssembler::generate_suspend_generator_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl SuspendGeneratorBaselineAssembler {
    pub unsafe fn generate_suspend_generator_baseline_impl(this: *mut Self) {
        let generator = Self::parameter(
            this,
            SuspendGeneratorBaselineDescriptorParameterIndices::GeneratorObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_756_VALUE.p() }),
        );
        let context = CodeStubAssembler::load_context_from_baseline(&raw mut (*this).base.base);
        TorqueGeneratedExportedMacrosAssembler::StoreJSGeneratorObjectContext(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            generator,
            context,
        );
        let parameter_count = GeneratorBuiltinsAssembler::load_parameter_count_without_receiver_from_baseline(
            this as *mut GeneratorBuiltinsAssembler,
        );
        let suspend_id = CodeStubAssembler::smi_tag(
            &raw mut (*this).base.base,
            Self::unchecked_parameter(this, SuspendGeneratorBaselineDescriptorParameterIndices::SuspendId),
        );
        TorqueGeneratedExportedMacrosAssembler::StoreJSGeneratorObjectContinuation(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            generator,
            suspend_id,
        );
        // Store the bytecode offset in the [input_or_debug_pos] field, to be used by
        // the inspector.
        let bytecode_offset = CodeStubAssembler::smi_tag(
            &raw mut (*this).base.base,
            Self::unchecked_parameter(this, SuspendGeneratorBaselineDescriptorParameterIndices::BytecodeOffset),
        );
        // Avoid the write barrier by using the generic helper.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, input_or_debug_pos) as i32,
            bytecode_offset,
        );
        let parameters_and_registers =
            TorqueGeneratedExportedMacrosAssembler::LoadJSGeneratorObjectParametersAndRegisters(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                generator,
            );
        let parameters_and_registers_length = CodeStubAssembler::load_fixed_array_base_length(
            &raw mut (*this).base.base,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(parameters_and_registers),
        );
        // Copy over the function parameters
        let parameter_base_index = CodeAssembler::int_ptr_constant(
            &raw mut (*this).base.base.base_code_assembler,
            Register::from_parameter_index(0).to_operand().wrapping_add(1) as isize,
        );
        CodeStubAssembler::fast_check(
            &raw mut (*this).base.base,
            CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(parameter_count),
                TNode::<WordT>::from_t_node_int_ptr_t(parameters_and_registers_length),
            ),
        );
        let parent_frame_pointer =
            CodeAssembler::load_parent_frame_pointer(&raw mut (*this).base.base.base_code_assembler);
        {
            rt::temp!(t, function_91);
            CodeStubAssembler::build_fast_loop(
                &raw mut (*this).base.base,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                parameter_count,
                {
                    function_91::construct::<
                        SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure,
                    >(
                        t.p(),
                        SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure {
                            this_: this,
                            parameter_base_index,
                            parent_frame_pointer,
                            parameters_and_registers,
                        },
                    );
                    t.live()
                },
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        // Iterate over register file and write values into array.
        // The mapping of register to array index must match that used in
        // BytecodeGraphBuilder::visit_resume_generator.
        let register_base_index = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            parameter_count,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                Register::new(0).to_operand() as isize,
            ),
        );
        let register_count =
            Self::unchecked_parameter(this, SuspendGeneratorBaselineDescriptorParameterIndices::RegisterCount);
        let end_index =
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base.base_code_assembler, parameter_count, register_count);
        CodeStubAssembler::fast_check(
            &raw mut (*this).base.base,
            CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(end_index),
                TNode::<WordT>::from_t_node_int_ptr_t(parameters_and_registers_length),
            ),
        );
        {
            rt::temp!(t, function_91);
            function_91::construct::<SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2>(
                t.p(),
                SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2 {
                    this_: this,
                    register_base_index,
                    parent_frame_pointer,
                    parameters_and_registers,
                },
            );
            CodeStubAssembler::build_fast_loop(
                &raw mut (*this).base.base,
                parameter_count,
                end_index,
                t.live(),
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        // The return value is unused, defaulting to undefined.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure {
    pub this_: *mut SuspendGeneratorBaselineAssembler,
    pub parameter_base_index: TNode<IntPtrT>,
    pub parent_frame_pointer: TNode<RawPtrT>,
    pub parameters_and_registers: TNode<FixedArray>,
}

impl SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let reg_index = CodeAssembler::int_ptr_add(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            (*this).parameter_base_index,
            index,
        );
        let value = CodeAssembler::load_full_tagged_with_offset(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            (*this).parent_frame_pointer.to_node_ptr(),
            CodeStubAssembler::times_system_pointer_size(&raw mut (*(*this).this_).base.base, reg_index),
        );
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2 {
    pub this_: *mut SuspendGeneratorBaselineAssembler,
    pub register_base_index: TNode<IntPtrT>,
    pub parent_frame_pointer: TNode<RawPtrT>,
    pub parameters_and_registers: TNode<FixedArray>,
}

impl SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let reg_index = CodeAssembler::int_ptr_sub(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            (*this).register_base_index,
            index,
        );
        let value = CodeAssembler::load_full_tagged_with_offset(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            (*this).parent_frame_pointer.to_node_ptr(),
            CodeStubAssembler::times_system_pointer_size(&raw mut (*(*this).this_).base.base, reg_index),
        );
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
            0,
        );
    }
}

impl SuspendGeneratorBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SuspendGeneratorBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::parameter_js_generator_object(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: SuspendGeneratorBaselineDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for SuspendGeneratorBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendGeneratorBaselineAssembler) { SuspendGeneratorBaselineAssembler::destroy(this) }
}

impl Call<TNode<IntPtrT>, ()> for SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure::call(this, index)
    }
}

impl Call<TNode<IntPtrT>, ()> for SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        SuspendGeneratorBaselineAssemblerGenerateSuspendGeneratorBaselineImplClosure_2::call(this, index)
    }
}

impl Generate {
    /// TODO(cbruni): Merge with corresponding bytecode handler.
    pub unsafe fn ResumeGeneratorBaseline(state: *mut CodeAssemblerState) {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        rt::object!(assembler = ResumeGeneratorBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ResumeGeneratorBaseline".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            285,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::ResumeGeneratorBaseline);
        ResumeGeneratorBaselineAssembler::generate_resume_generator_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorBaselineAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl ResumeGeneratorBaselineAssembler {
    pub unsafe fn generate_resume_generator_baseline_impl(this: *mut Self) {
        let generator = Self::parameter(
            this,
            ResumeGeneratorBaselineDescriptorParameterIndices::GeneratorObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_960_VALUE.p() }),
        );
        let parameter_count = GeneratorBuiltinsAssembler::load_parameter_count_without_receiver_from_baseline(
            this as *mut GeneratorBuiltinsAssembler,
        );
        let parameters_and_registers =
            TorqueGeneratedExportedMacrosAssembler::LoadJSGeneratorObjectParametersAndRegisters(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                generator,
            );
        // Iterate over array and write values into register file.  Also erase the
        // array contents to not keep them alive artificially.
        let register_base_index = CodeAssembler::int_ptr_add(
            &raw mut (*this).base.base.base_code_assembler,
            parameter_count,
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base.base_code_assembler,
                Register::new(0).to_operand() as isize,
            ),
        );
        let register_count =
            Self::unchecked_parameter(this, ResumeGeneratorBaselineDescriptorParameterIndices::RegisterCount);
        let end_index =
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base.base_code_assembler, parameter_count, register_count);
        let parameters_and_registers_length = CodeStubAssembler::load_fixed_array_base_length(
            &raw mut (*this).base.base,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(parameters_and_registers),
        );
        CodeStubAssembler::fast_check(
            &raw mut (*this).base.base,
            CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(end_index),
                TNode::<WordT>::from_t_node_int_ptr_t(parameters_and_registers_length),
            ),
        );
        let parent_frame_pointer =
            CodeAssembler::load_parent_frame_pointer(&raw mut (*this).base.base.base_code_assembler);
        {
            rt::temp!(t, function_91);
            function_91::construct::<GenerateResumeGeneratorBaselineImplClosure>(
                t.p(),
                GenerateResumeGeneratorBaselineImplClosure {
                    this_: this,
                    parameters_and_registers,
                    register_base_index,
                    parent_frame_pointer,
                },
            );
            CodeStubAssembler::build_fast_loop(
                &raw mut (*this).base.base,
                parameter_count,
                end_index,
                t.live(),
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadJSGeneratorObjectInputOrDebugPos(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                generator,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateResumeGeneratorBaselineImplClosure {
    pub this_: *mut ResumeGeneratorBaselineAssembler,
    pub parameters_and_registers: TNode<FixedArray>,
    pub register_base_index: TNode<IntPtrT>,
    pub parent_frame_pointer: TNode<RawPtrT>,
}

impl GenerateResumeGeneratorBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let value = CodeStubAssembler::unsafe_load_fixed_array_element(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            0,
        );
        let reg_index = CodeAssembler::int_ptr_sub(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            (*this).register_base_index,
            index,
        );
        CodeAssembler::store_full_tagged_no_write_barrier_int_ptr_t(
            &raw mut (*(*this).this_).base.base.base_code_assembler,
            (*this).parent_frame_pointer,
            CodeStubAssembler::times_system_pointer_size(&raw mut (*(*this).this_).base.base, reg_index),
            value,
        );
        CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
            &raw mut (*(*this).this_).base.base,
            (*this).parameters_and_registers,
            index,
            TNode::<Object>::from_t_node_stale_register(CodeStubAssembler::stale_register_constant(
                &raw mut (*(*this).this_).base.base,
            )),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            0,
        );
    }
}

impl ResumeGeneratorBaselineAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ResumeGeneratorBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSGeneratorObject> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::parameter_js_generator_object(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
        // TODO(cbruni): Merge with corresponding bytecode handler.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: ResumeGeneratorBaselineDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        // TODO(cbruni): Merge with corresponding bytecode handler.
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for ResumeGeneratorBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorBaselineAssembler) { ResumeGeneratorBaselineAssembler::destroy(this) }
}

impl Call<TNode<IntPtrT>, ()> for GenerateResumeGeneratorBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        GenerateResumeGeneratorBaselineImplClosure::call(this, index)
    }
}

impl Generate {
    pub unsafe fn ResumeGeneratorTrampoline_WithCatch(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ResumeGeneratorTrampolineWithCatchAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ResumeGeneratorTrampoline_WithCatch".as_ptr(),
            c"../../src/builtins/builtins-generator-gen.cc".as_ptr(),
            319,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ResumeGeneratorTrampoline_WithCatch,
        );
        ResumeGeneratorTrampolineWithCatchAssembler::generate_resume_generator_trampoline_with_catch_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResumeGeneratorTrampolineWithCatchAssembler {
    pub base: GeneratorBuiltinsAssembler,
}

impl ResumeGeneratorTrampolineWithCatchAssembler {
    pub unsafe fn generate_resume_generator_trampoline_with_catch_impl(this: *mut Self) {
        let value = Self::parameter::<Object>(
            this,
            ResumeGeneratorDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1758_VALUE.p() }),
        );
        let receiver = Self::parameter::<JSGeneratorObject>(
            this,
            ResumeGeneratorDescriptorParameterIndices::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2036_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ResumeGeneratorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1918_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let result: TNode<UnionHeapNumberBigInt> = {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeAssembler::call_builtin::<Object, JSGeneratorObject, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::from_t_node_context(context),
                value,
                receiver,
            )
        };
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(result),
        );
        bind_2!(this, if_exception);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(receiver),
            offset_of!(JSGeneratorObject, continuation) as i32,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base_code_assembler,
                JSGeneratorObject::GENERATOR_CLOSED,
            ),
        );
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GeneratorBuiltinsAssembler::destroy(this as *mut GeneratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ResumeGeneratorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        GeneratorBuiltinsAssembler::construct(this as *mut GeneratorBuiltinsAssembler, state);
    }
}

impl rt::Destroy for ResumeGeneratorTrampolineWithCatchAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResumeGeneratorTrampolineWithCatchAssembler) {
        ResumeGeneratorTrampolineWithCatchAssembler::destroy(this)
    }
}
