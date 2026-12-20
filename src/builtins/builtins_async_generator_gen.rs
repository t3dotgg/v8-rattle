// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-generator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_23;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::utility::{PairJSFunctionTNode, make_pair};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::{AsyncBuiltinsAssembler, AwaitBehavior};
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1001_VALUE, SOURCE_LOCATION_IMPL_1116_VALUE, SOURCE_LOCATION_IMPL_1176_VALUE,
    SOURCE_LOCATION_IMPL_1178_VALUE, SOURCE_LOCATION_IMPL_1191_VALUE, SOURCE_LOCATION_IMPL_122_VALUE,
    SOURCE_LOCATION_IMPL_1240_VALUE, SOURCE_LOCATION_IMPL_1267_VALUE, SOURCE_LOCATION_IMPL_1274_VALUE,
    SOURCE_LOCATION_IMPL_1287_VALUE, SOURCE_LOCATION_IMPL_1307_VALUE, SOURCE_LOCATION_IMPL_1336_VALUE,
    SOURCE_LOCATION_IMPL_1355_VALUE, SOURCE_LOCATION_IMPL_1485_VALUE, SOURCE_LOCATION_IMPL_1576_VALUE,
    SOURCE_LOCATION_IMPL_1648_VALUE, SOURCE_LOCATION_IMPL_1711_VALUE, SOURCE_LOCATION_IMPL_1725_VALUE,
    SOURCE_LOCATION_IMPL_1774_VALUE, SOURCE_LOCATION_IMPL_1874_VALUE, SOURCE_LOCATION_IMPL_2015_VALUE,
    SOURCE_LOCATION_IMPL_2017_VALUE, SOURCE_LOCATION_IMPL_29_VALUE, SOURCE_LOCATION_IMPL_306_VALUE,
    SOURCE_LOCATION_IMPL_316_VALUE, SOURCE_LOCATION_IMPL_357_VALUE, SOURCE_LOCATION_IMPL_450_VALUE,
    SOURCE_LOCATION_IMPL_470_VALUE, SOURCE_LOCATION_IMPL_639_VALUE, SOURCE_LOCATION_IMPL_645_VALUE,
    SOURCE_LOCATION_IMPL_709_VALUE, SOURCE_LOCATION_IMPL_847_VALUE, SOURCE_LOCATION_IMPL_852_VALUE,
    SOURCE_LOCATION_IMPL_861_VALUE, SOURCE_LOCATION_IMPL_876_VALUE, SOURCE_LOCATION_IMPL_915_VALUE,
    SOURCE_LOCATION_IMPL_962_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::bind_3;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_15, ArrayIncludesHoleyDoublesDescriptorParameterIndices_25,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_26, ArrayIncludesHoleyDoublesDescriptorParameterIndices_34,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_35, ArrayIncludesHoleyDoublesDescriptorParameterIndices_53,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, TNodeTheHole, Word32T,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, Parameter, ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{AsyncGeneratorRequest, JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::{
    AsyncResumeTask, AsyncResumeTaskKind, ObjectTraitsAsyncResumeTask, ObjectTraitsMicrotask,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::roots::roots::RootIndex;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncGeneratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AsyncBuiltinsAssembler::destroy(this as *mut AsyncBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::construct(this as *mut AsyncBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn load_generator_state(this: *mut Self, generator: TNode<JSGeneratorObject>) -> TNode<Smi> {
        CodeStubAssembler::load_object_field_smi(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
        )
    }

    #[inline]
    pub unsafe fn is_generator_state_closed(this: *mut Self, state: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::smi_equal(
            &raw mut (*this).base.base.base,
            state,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                JSGeneratorObject::GENERATOR_CLOSED,
            ),
        )
    }

    #[inline]
    pub unsafe fn is_generator_state_suspended_at_start(this: *mut Self, state: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::smi_equal(
            &raw mut (*this).base.base.base,
            state,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base_code_assembler, 0),
        )
    }

    #[inline]
    pub unsafe fn is_generator_awaiting(this: *mut Self, generator: TNode<JSGeneratorObject>) -> TNode<BoolT> {
        let is_generator_awaiting = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
        );
        CodeStubAssembler::tagged_equal(
            &raw mut (*this).base.base.base,
            TNode::<UnionObject>::from_t_node_object(is_generator_awaiting),
            TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                1,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2015_VALUE.p() }),
        )
    }

    #[inline]
    pub unsafe fn set_generator_awaiting(this: *mut Self, generator: TNode<JSGeneratorObject>) {
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base_code_assembler, 1),
        );
    }

    #[inline]
    pub unsafe fn set_generator_not_awaiting(this: *mut Self, generator: TNode<JSGeneratorObject>) {
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base_code_assembler, 0),
        );
    }

    #[inline]
    pub unsafe fn close_generator(this: *mut Self, generator: TNode<JSGeneratorObject>) {
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                JSGeneratorObject::GENERATOR_CLOSED,
            ),
        );
    }

    #[inline]
    pub unsafe fn load_first_async_generator_request_from_queue(
        this: *mut Self,
        generator: TNode<JSGeneratorObject>,
    ) -> TNode<HeapObject> {
        CodeStubAssembler::load_object_field_heap_object(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
        )
    }

    #[inline]
    pub unsafe fn load_resume_type_from_async_generator_request(
        this: *mut Self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<Smi> {
        CodeStubAssembler::load_object_field_smi(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, resume_mode) as i32,
        )
    }

    #[inline]
    pub unsafe fn load_promise_from_async_generator_request(
        this: *mut Self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<JSPromise> {
        CodeStubAssembler::load_object_field_js_promise(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, promise) as i32,
        )
    }

    #[inline]
    pub unsafe fn load_value_from_async_generator_request(
        this: *mut Self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<Object> {
        CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, value) as i32,
        )
    }

    #[inline]
    pub unsafe fn is_abrupt_resume_type(this: *mut Self, resume_type: TNode<Smi>) -> TNode<BoolT> {
        CodeStubAssembler::smi_not_equal(
            &raw mut (*this).base.base.base,
            resume_type,
            CodeAssembler::smi_constant_resume_mode(
                &raw mut (*this).base.base.base.base_code_assembler,
                ResumeMode::Next,
            ),
        )
    }

    /// Shared implementation for the 3 Async Iterator protocol methods of Async
    /// Generators.
    pub unsafe fn async_generator_enqueue(
        this: *mut Self,
        args: *mut CodeStubArguments,
        context: TNode<Context>,
        receiver: TNode<Object>,
        value: TNode<Object>,
        resume_mode: ResumeMode,
        method_name: *const i8,
    ) {
        // async_generator_enqueue produces a new Promise, and appends it to the list
        // of async generator requests to be executed. If the generator is not
        // presently executing, then this method will loop through, processing each
        // request from front to back.
        // This loop resides in AsyncGeneratorResumeNext.
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_2(
            &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
            context,
        );
        rt::object!(
            if_receiverisincompatible = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_object(receiver),
            )),
            if_receiverisincompatible,
            GotoHint::None,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::has_instance_type(
                &raw mut (*this).base.base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE,
            )),
            if_receiverisincompatible,
            GotoHint::None,
        );
        {
            rt::object!(
                done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let generator = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_generator_object_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let req = Self::allocate_async_generator_request(this, resume_mode, value, promise);
            Self::add_async_generator_request_to_queue(this, generator, req);
            // Let state be generator.[[AsyncGeneratorState]]
            // If state is not "executing", then
            //     Perform AsyncGeneratorResumeNext(Generator)
            // Check if the {receiver} is running or already closed.
            let continuation = Self::load_generator_state(
                this,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base.base,
                    continuation,
                    CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        JSGeneratorObject::GENERATOR_EXECUTING,
                    ),
                )),
                done,
                GotoHint::None,
            );
            CodeAssembler::call_builtin_object::<JSAsyncGeneratorObject>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::AsyncGeneratorResumeNext,
                TNode::<Object>::from_t_node_context(context),
                generator,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
            bind_3!(this, done);
            CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_promise(promise));
        }
        bind_3!(this, if_receiverisincompatible);
        CodeAssembler::call_builtin_t_node_object::<JSPromise, HeapObject, ReadOnly<True>, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::RejectPromise,
            TNode::<Object>::from_t_node_context(context),
            promise,
            CodeStubAssembler::make_type_error_string(
                &raw mut (*this).base.base.base,
                MessageTemplate::IncompatibleMethodReceiver,
                context,
                CodeAssembler::string_constant(&raw mut (*this).base.base.base.base_code_assembler, method_name),
                receiver,
            ),
            CodeStubAssembler::true_constant(&raw mut (*this).base.base.base),
        );
        CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_promise(promise));
    }

    pub unsafe fn allocate_async_generator_request(
        this: *mut Self,
        resume_mode: ResumeMode,
        resume_value: TNode<Object>,
        promise: TNode<JSPromise>,
    ) -> TNode<AsyncGeneratorRequest> {
        let request = CodeStubAssembler::allocate_i32(
            &raw mut (*this).base.base.base,
            size_of::<AsyncGeneratorRequest>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier(
            &raw mut (*this).base.base.base,
            request,
            RootIndex::AsyncGeneratorRequestMap,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            ReadOnly<Undefined>,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, next) as i32,
            CodeStubAssembler::undefined_constant(&raw mut (*this).base.base.base),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, resume_mode) as i32,
            CodeAssembler::smi_constant_resume_mode(&raw mut (*this).base.base.base.base_code_assembler, resume_mode),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, value) as i32,
            resume_value,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSPromise,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(&raw mut (*this).base.base.base, request, offset_of!(AsyncGeneratorRequest, promise) as i32, promise);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base,
            request,
            offset_of!(AsyncGeneratorRequest, next) as i32,
            RootIndex::UndefinedValue,
        );
        <CodeAssemblerCheckedNode<HeapObject, true>>::to_async_generator_request_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base.base_code_assembler,
                request,
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    pub unsafe fn call_resume_generator_trampoline_and_catch(
        this: *mut Self,
        context: TNode<Context>,
        generator: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            CodeAssembler::call_builtin::<Object, JSAsyncGeneratorObject, Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::from_t_node_context(context),
                value,
                generator,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
        }
        bind_3!(this, if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        CodeStubAssembler::set_pending_message(
            &raw mut (*this).base.base.base,
            TNodeTheHole::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        // Close the generator before rejecting so that input_or_debug_pos (which
        // ResumeGeneratorTrampoline already overwrote with the resume value) is not
        // left holding a non-Smi value while the generator appears suspended, and
        // so subsequent requests in the queue see a closed generator.
        Self::close_generator(this, TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator));
        CodeAssembler::call_builtin::<JSAsyncGeneratorObject, Object, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::AsyncGeneratorReject,
            TNode::<Object>::from_t_node_context(context),
            generator,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
        bind_3!(this, done);
    }

    pub unsafe fn async_generator_await_resume(
        this: *mut Self,
        context: TNode<Context>,
        async_generator_object: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
        resume_mode: ResumeMode,
    ) {
        Self::set_generator_not_awaiting(
            this,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(async_generator_object),
        );
        // Remember the {resume_mode} for the {async_generator_object}.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_generator_object(async_generator_object),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            CodeAssembler::smi_constant_resume_mode(&raw mut (*this).base.base.base.base_code_assembler, resume_mode),
        );
        Self::call_resume_generator_trampoline_and_catch(this, context, async_generator_object, value);
        CodeAssembler::tail_call_builtin_object::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::from_t_node_context(context),
            async_generator_object,
        );
    }

    pub unsafe fn async_generator_await_resume_closure(
        this: *mut Self,
        context: TNode<Context>,
        value: TNode<Object>,
        resume_mode: ResumeMode,
    ) {
        let async_generator_object = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_generator_object_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        Self::async_generator_await_resume(this, context, async_generator_object, value, resume_mode);
    }

    /// Shared implementation of the catchable and uncatchable variations of Await
    /// for AsyncGenerators.
    pub unsafe fn async_generator_await(this: *mut Self) {
        let async_generator_object = CodeAssembler::parameter_js_async_generator_object(
            &raw mut (*this).base.base.base.base_code_assembler,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_34::AsyncGeneratorObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_709_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base.base.base_code_assembler,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_34::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_29_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base.base.base_code_assembler,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_34::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_915_VALUE.p() }),
        );
        let request = <CodeAssemblerCheckedNode<HeapObject, true>>::to_async_generator_request_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base.base_code_assembler,
                Self::load_first_async_generator_request_from_queue(
                    this,
                    TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(async_generator_object),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let outer_promise = CodeStubAssembler::load_object_field_js_promise(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, promise) as i32,
        );
        // TODO(jgruber): For non-thenable values, use AsyncResumeTask with a new
        // Await kind to skip AwaitContext + closure allocation.
        AsyncBuiltinsAssembler::await_(
            this as *mut AsyncBuiltinsAssembler,
            context,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(async_generator_object),
            value,
            outer_promise,
            RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun,
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
        );
        Self::set_generator_awaiting(
            this,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(async_generator_object),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    pub unsafe fn add_async_generator_request_to_queue(
        this: *mut Self,
        generator: TNode<JSAsyncGeneratorObject>,
        request: TNode<AsyncGeneratorRequest>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_current = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(&raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base.base_code_assembler,
                var_current as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            var_current,
            CodeStubAssembler::load_object_field_heap_object(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_js_async_generator_object(generator),
                offset_of!(JSAsyncGeneratorObject, queue) as i32,
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base.base,
                TNode::<Object>::from_t_node_heap_object(TypedCodeAssemblerVariable::<HeapObject>::value(var_current)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1176_VALUE.p() }),
            )),
            empty,
            loop_,
            BranchHint::None,
        );
        bind_3!(this, empty);
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
            TNode::<Object>::from_t_node_async_generator_request(request),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
        bind_3!(this, loop_);
        {
            rt::object!(
                loop_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next_empty = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let current = <CodeAssemblerCheckedNode<HeapObject, true>>::to_async_generator_request_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_current),
                    rt::EMPTY.as_ptr(),
                ),
            );
            let next = CodeStubAssembler::load_object_field_heap_object(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_async_generator_request(current),
                offset_of!(AsyncGeneratorRequest, next) as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base.base,
                    TNode::<Object>::from_t_node_heap_object(next),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1274_VALUE.p() }),
                )),
                next_empty,
                loop_next,
                BranchHint::None,
            );
            bind_3!(this, next_empty);
            CodeStubAssembler::store_object_field_object(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::from_t_node_async_generator_request(current),
                offset_of!(AsyncGeneratorRequest, next) as i32,
                TNode::<Object>::from_t_node_async_generator_request(request),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
            bind_3!(this, loop_next);
            TypedCodeAssemblerVariable::<HeapObject>::assign(var_current, next);
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, loop_);
        }
        bind_3!(this, done);
    }

    pub unsafe fn take_first_async_generator_request_from_queue(
        this: *mut Self,
        generator: TNode<JSAsyncGeneratorObject>,
    ) -> TNode<AsyncGeneratorRequest> {
        // Removes and returns the first AsyncGeneratorRequest from a
        // JSAsyncGeneratorObject's queue. Asserts that the queue is not empty.
        let request = CodeStubAssembler::load_object_field_async_generator_request(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
        );
        let next = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, next) as i32,
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
            next,
        );
        request
    }

    pub unsafe fn async_generator_return_closed_reject(
        this: *mut Self,
        context: TNode<Context>,
        generator: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
    ) {
        Self::set_generator_not_awaiting(
            this,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
        );
        // https://tc39.es/proposal-async-iteration/
        //    #async-generator-resume-next-return-processor-rejected step 2:
        // Return ! AsyncGeneratorReject(_F_.[[Generator]], _reason_).
        CodeAssembler::call_builtin::<JSAsyncGeneratorObject, Object, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::AsyncGeneratorReject,
            TNode::<Object>::from_t_node_context(context),
            generator,
            value,
        );
        CodeAssembler::tail_call_builtin_object::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::from_t_node_context(context),
            generator,
        );
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeNextAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorPrototypeNextAssembler {
    pub unsafe fn generate_async_generator_prototype_next_impl(this: *mut Self) {
        let value_arg: i32 = 0;
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base.base.base, argc));
        let generator = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, value_arg));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1240_VALUE.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::async_generator_enqueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            args,
            context,
            generator,
            value,
            ResumeMode::Next,
            c"[AsyncGenerator].prototype.next".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        rt::object!(assembler = AsyncGeneratorPrototypeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            398,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorPrototypeNext,
        );
        AsyncGeneratorPrototypeNextAssembler::generate_async_generator_prototype_next_impl(assembler);
    }
}

impl AsyncGeneratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for AsyncGeneratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeNextAssembler) {
        AsyncGeneratorPrototypeNextAssembler::destroy(this)
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeReturnAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorPrototypeReturnAssembler {
    pub unsafe fn generate_async_generator_prototype_return_impl(this: *mut Self) {
        let value_arg: i32 = 0;
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base.base.base, argc));
        let generator = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, value_arg));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1116_VALUE.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::async_generator_enqueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            args,
            context,
            generator,
            value,
            ResumeMode::Return,
            c"[AsyncGenerator].prototype.return".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        rt::object!(assembler = AsyncGeneratorPrototypeReturnAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorPrototypeReturn".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            416,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorPrototypeReturn,
        );
        AsyncGeneratorPrototypeReturnAssembler::generate_async_generator_prototype_return_impl(assembler);
    }
}

impl AsyncGeneratorPrototypeReturnAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for AsyncGeneratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeReturnAssembler) {
        AsyncGeneratorPrototypeReturnAssembler::destroy(this)
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeThrowAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorPrototypeThrowAssembler {
    pub unsafe fn generate_async_generator_prototype_throw_impl(this: *mut Self) {
        let value_arg: i32 = 0;
        let argc = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(Self::unchecked_parameter(
                this,
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77::JSActualArgumentsCount,
            )),
        );
        rt::local!(args = CodeStubArguments::construct(&raw mut (*this).base.base.base.base, argc));
        let generator = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        let value =
            TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_optional_argument_value_i32(args, value_arg));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_306_VALUE.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::async_generator_enqueue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            args,
            context,
            generator,
            value,
            ResumeMode::Throw,
            c"[AsyncGenerator].prototype.throw".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        rt::object!(assembler = AsyncGeneratorPrototypeThrowAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorPrototypeThrow".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            434,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorPrototypeThrow,
        );
        AsyncGeneratorPrototypeThrowAssembler::generate_async_generator_prototype_throw_impl(assembler);
    }
}

impl AsyncGeneratorPrototypeThrowAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
        )
    }
}

impl rt::Destroy for AsyncGeneratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeThrowAssembler) {
        AsyncGeneratorPrototypeThrowAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorAwaitResolveClosureAssembler {
    pub unsafe fn generate_async_generator_await_resolve_closure_impl(this: *mut Self) {
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1725_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1576_VALUE.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::async_generator_await_resume_closure(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            TNode::<Object>::from_t_node_js_any(value),
            ResumeMode::Next,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwaitResolveClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorAwaitResolveClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            450,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorAwaitResolveClosure,
        );
        AsyncGeneratorAwaitResolveClosureAssembler::generate_async_generator_await_resolve_closure_impl(assembler);
    }
}

impl AsyncGeneratorAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitResolveClosureAssembler) {
        AsyncGeneratorAwaitResolveClosureAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitRejectClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorAwaitRejectClosureAssembler {
    pub unsafe fn generate_async_generator_await_reject_closure_impl(this: *mut Self) {
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1178_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_470_VALUE.p() }),
        );
        // Restart in Rethrow mode, as this exception was already thrown and we don't
        // want to trigger a second debug break event or change the message location.
        AsyncGeneratorBuiltinsAssembler::async_generator_await_resume_closure(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            TNode::<Object>::from_t_node_js_any(value),
            ResumeMode::Rethrow,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwaitRejectClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorAwaitRejectClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorAwaitRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            457,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorAwaitRejectClosure,
        );
        AsyncGeneratorAwaitRejectClosureAssembler::generate_async_generator_await_reject_closure_impl(assembler);
    }
}

impl AsyncGeneratorAwaitRejectClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorAwaitRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitRejectClosureAssembler) {
        AsyncGeneratorAwaitRejectClosureAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorAwaitAssembler {
    pub unsafe fn generate_async_generator_await_impl(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::async_generator_await(this as *mut AsyncGeneratorBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwait(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorAwaitAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorAwait".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            466,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base.base, builtin::AsyncGeneratorAwait);
        AsyncGeneratorAwaitAssembler::generate_async_generator_await_impl(assembler);
    }
}

impl AsyncGeneratorAwaitAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }
}

impl rt::Destroy for AsyncGeneratorAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitAssembler) { AsyncGeneratorAwaitAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorResumeNextAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorResumeNextAssembler {
    pub unsafe fn generate_async_generator_resume_next_impl(this: *mut Self) {
        let generator = Self::parameter::<JSAsyncGeneratorObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_53::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_357_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_53::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_861_VALUE.p() }),
        );
        // The penultimate step of
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorresolve and
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorreject both
        // recursively invoke AsyncGeneratorResumeNext() again.
        //
        // This implementation does not implement this recursively, but instead
        // performs a loop in AsyncGeneratorResumeNext, which  continues as long as
        // there is an AsyncGeneratorRequest in the queue, and as long as the
        // generator is not suspended due to an AwaitExpression.
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_state = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(
                AsyncGeneratorBuiltinsAssembler::load_generator_state(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator)
                ),
                &raw mut (*this).base.base.base.base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_next = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                AsyncGeneratorBuiltinsAssembler::load_first_async_generator_request_from_queue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator)
                ),
                &raw mut (*this).base.base.base.base.base_code_assembler
            )
        );
        rt::object!(
            start = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_state as *mut CodeAssemblerVariable, var_next as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, start);
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, start);
        // Stop resuming if suspended for Await.
        CodeAssembler::return_if(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            AsyncGeneratorBuiltinsAssembler::is_generator_awaiting(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            ),
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base.base,
            )),
        );
        // Stop resuming if request queue is empty.
        CodeAssembler::return_if(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base.base.base,
                TNode::<Object>::from_t_node_heap_object(TypedCodeAssemblerVariable::<HeapObject>::value(var_next)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1648_VALUE.p() }),
            ),
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base.base,
            )),
        );
        let next = <CodeAssemblerCheckedNode<HeapObject, true>>::to_async_generator_request_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_next),
                rt::EMPTY.as_ptr(),
            ),
        );
        let resume_type = AsyncGeneratorBuiltinsAssembler::load_resume_type_from_async_generator_request(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            next,
        );
        rt::object!(
            if_abrupt = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_normal = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            resume_generator = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(AsyncGeneratorBuiltinsAssembler::is_abrupt_resume_type(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                resume_type,
            )),
            if_abrupt,
            if_normal,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, if_abrupt);
        {
            rt::object!(
                settle_promise = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_return = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_throw = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(
                    AsyncGeneratorBuiltinsAssembler::is_generator_state_suspended_at_start(
                        this as *mut AsyncGeneratorBuiltinsAssembler,
                        TypedCodeAssemblerVariable::<Smi>::value(var_state),
                    ),
                ),
                settle_promise,
                GotoHint::None,
            );
            AsyncGeneratorBuiltinsAssembler::close_generator(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            );
            TypedCodeAssemblerVariable::<Smi>::assign(
                var_state,
                CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base.base.base_code_assembler,
                    JSGeneratorObject::GENERATOR_CLOSED,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, settle_promise);
            CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, settle_promise);
            let next_value = AsyncGeneratorBuiltinsAssembler::load_value_from_async_generator_request(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                next,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    &raw mut (*this).base.base.base.base,
                    resume_type,
                    CodeAssembler::smi_constant_resume_mode(
                        &raw mut (*this).base.base.base.base.base_code_assembler,
                        ResumeMode::Return,
                    ),
                )),
                if_return,
                if_throw,
                BranchHint::None,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, if_return);
            // For "return" completions, await the sent value. If the Await succeeds,
            // and the generator is not closed, resume the generator with a "return"
            // completion to allow `finally` blocks to be evaluated. Otherwise, perform
            // async_generator_resolve(awaitedValue, true). If the await fails and the
            // generator is not closed, resume the generator with a "throw" completion.
            // If the generator was closed, perform async_generator_reject(thrownValue).
            // In all cases, the last step is to call AsyncGeneratorResumeNext.
            CodeAssembler::tail_call_builtin_builtin::<JSAsyncGeneratorObject, Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                builtin::AsyncGeneratorReturn,
                TNode::<Object>::from_t_node_context(context),
                generator,
                next_value,
            );
            CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, if_throw);
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(AsyncGeneratorBuiltinsAssembler::is_generator_state_closed(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TypedCodeAssemblerVariable::<Smi>::value(var_state),
                )),
                resume_generator,
                GotoHint::None,
            );
            CodeAssembler::call_builtin::<JSAsyncGeneratorObject, Object, Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                builtin::AsyncGeneratorReject,
                TNode::<Object>::from_t_node_context(context),
                generator,
                next_value,
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                var_next,
                AsyncGeneratorBuiltinsAssembler::load_first_async_generator_request_from_queue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, start);
        }
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, if_normal);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(AsyncGeneratorBuiltinsAssembler::is_generator_state_closed(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TypedCodeAssemblerVariable::<Smi>::value(var_state),
            )),
            resume_generator,
            GotoHint::None,
        );
        CodeAssembler::call_builtin_t_node_object::<JSAsyncGeneratorObject, ReadOnly<Undefined>, ReadOnly<True>, Object>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResolve,
            TNode::<Object>::from_t_node_context(context),
            generator,
            CodeStubAssembler::undefined_constant(&raw mut (*this).base.base.base.base),
            CodeStubAssembler::true_constant(&raw mut (*this).base.base.base.base),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_state,
            AsyncGeneratorBuiltinsAssembler::load_generator_state(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            ),
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            var_next,
            AsyncGeneratorBuiltinsAssembler::load_first_async_generator_request_from_queue(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, start);
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, resume_generator);
        // Remember the {resume_type} for the {generator}.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_generator_object(generator),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            resume_type,
        );
        AsyncGeneratorBuiltinsAssembler::call_resume_generator_trampoline_and_catch(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            AsyncGeneratorBuiltinsAssembler::load_value_from_async_generator_request(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                next,
            ),
        );
        TypedCodeAssemblerVariable::<Smi>::assign(
            var_state,
            AsyncGeneratorBuiltinsAssembler::load_generator_state(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            ),
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            var_next,
            AsyncGeneratorBuiltinsAssembler::load_first_async_generator_request_from_queue(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, start);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorResumeNext(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorResumeNextAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorResumeNext".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            470,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorResumeNext,
        );
        AsyncGeneratorResumeNextAssembler::generate_async_generator_resume_next_impl(assembler);
    }
}

impl AsyncGeneratorResumeNextAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_53,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorResumeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorResumeNextAssembler) { AsyncGeneratorResumeNextAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorResolveAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorResolveAssembler {
    pub unsafe fn generate_async_generator_resolve_impl(this: *mut Self) {
        let generator = Self::parameter::<JSAsyncGeneratorObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_639_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_876_VALUE.p() }),
        );
        let done = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_847_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1336_VALUE.p() }),
        );
        // This operation should be called only when the `value` parameter has been
        // Await-ed. Typically, this means `value` is not a JSPromise value. However,
        // it may be a JSPromise value whose "then" method has been overridden to a
        // non-callable value. This can't be checked with assertions due to being
        // observable, but keep it in mind.

        let next = AsyncGeneratorBuiltinsAssembler::take_first_async_generator_request_from_queue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            generator,
        );
        let promise = AsyncGeneratorBuiltinsAssembler::load_promise_from_async_generator_request(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            next,
        );
        // Let iteratorResult be create_iter_result_object(value, done).
        let iter_result = CodeStubAssembler::allocate_i32(
            &raw mut (*this).base.base.base.base,
            JSIteratorResult::SIZE as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(CodeStubAssembler::load_native_context(
                    &raw mut (*this).base.base.base.base,
                    context,
                )),
                ContextField::ITERATOR_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::store_map_no_write_barrier_map(&raw mut (*this).base.base.base.base, iter_result, map);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            iter_result,
            offset_of!(JSIteratorResult, base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            iter_result,
            offset_of!(JSObject, elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            UnionHeapNumberBigInt,
            { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 },
        >(&raw mut (*this).base.base.base.base, iter_result, JSIteratorResult::VALUE_OFFSET as i32, value);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base.base.base,
            iter_result,
            JSIteratorResult::DONE_OFFSET as i32,
            done,
        );
        // We know that {iter_result} itself doesn't have any "then" property (a
        // freshly allocated IterResultObject only has "value" and "done" properties)
        // and we also know that the [[Prototype]] of {iter_result} is the intrinsic
        // %ObjectPrototype%. So we can skip the [[Resolve]] logic here completely
        // and directly call into the FulfillPromise operation if we can prove
        // that the %ObjectPrototype% also doesn't have any "then" property. This
        // is guarded by the Promise#then() protector.
        // If the PromiseHooks are enabled, we cannot take the shortcut here, since
        // the "promiseResolve" hook would not be fired otherwise.
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            return_promise = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::goto_if_force_slow_path(&raw mut (*this).base.base.base.base, if_slow);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(
                CodeStubAssembler::is_isolate_promise_hook_enabled_or_has_async_event_delegate(
                    &raw mut (*this).base.base.base.base,
                ),
            ),
            if_slow,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_promise_then_protector_cell_invalid(
                &raw mut (*this).base.base.base.base,
            )),
            if_slow,
            if_fast,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, if_fast);
        // Skip the "then" on {iter_result} and directly fulfill the {promise}
        // with the {iter_result}.
        CodeAssembler::call_builtin::<JSPromise, HeapObject, Object>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::FulfillPromise,
            TNode::<Object>::from_t_node_context(context),
            promise,
            iter_result,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, return_promise);
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, if_slow);
        // Perform Call(promiseCapability.[[Resolve]], undefined, «iteratorResult»).
        CodeAssembler::call_builtin::<JSPromise, HeapObject, Object>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::ResolvePromise,
            TNode::<Object>::from_t_node_context(context),
            promise,
            iter_result,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, return_promise);
        // Per spec, async_generator_resolve() returns undefined. However, for the
        // benefit of %TraceExit(), return the Promise.
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, return_promise);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_promise(promise),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorResolve(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorResolveAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorResolve".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            560,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorResolve,
        );
        AsyncGeneratorResolveAssembler::generate_async_generator_resolve_impl(assembler);
    }
}

impl AsyncGeneratorResolveAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_15,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorResolveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorResolveAssembler) { AsyncGeneratorResolveAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorRejectAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorRejectAssembler {
    pub unsafe fn generate_async_generator_reject_impl(this: *mut Self) {
        let generator = Self::parameter::<JSAsyncGeneratorObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_25::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1307_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_25::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_852_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_25::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_645_VALUE.p() }),
        );
        let next = AsyncGeneratorBuiltinsAssembler::take_first_async_generator_request_from_queue(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            generator,
        );
        let promise = AsyncGeneratorBuiltinsAssembler::load_promise_from_async_generator_request(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            next,
        );
        // No debug event needed, there was already a debug event that got us here.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            CodeAssembler::call_builtin_t_node_object::<JSPromise, UnionHeapNumberBigInt, ReadOnly<False>, Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                builtin::RejectPromise,
                TNode::<Object>::from_t_node_context(context),
                promise,
                value,
                CodeStubAssembler::false_constant(&raw mut (*this).base.base.base.base),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorRejectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorReject".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            631,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReject,
        );
        AsyncGeneratorRejectAssembler::generate_async_generator_reject_impl(assembler);
    }
}

impl AsyncGeneratorRejectAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_25,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorRejectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorRejectAssembler) { AsyncGeneratorRejectAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorYieldWithAwaitAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorYieldWithAwaitAssembler {
    pub unsafe fn generate_async_generator_yield_with_await_impl(this: *mut Self) {
        let generator = Self::parameter::<JSGeneratorObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_26::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_122_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_26::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_962_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_26::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1774_VALUE.p() }),
        );
        let request = <CodeAssemblerCheckedNode<HeapObject, true>>::to_async_generator_request_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                AsyncGeneratorBuiltinsAssembler::load_first_async_generator_request_from_queue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    generator,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let outer_promise = AsyncGeneratorBuiltinsAssembler::load_promise_from_async_generator_request(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            request,
        );
        // Fast path: for non-thenable values without hooks/debug active, enqueue
        // a specialized AsyncResumeTask instead of going through Await() which
        // allocates closures. This saves ~3 heap allocations per yield.
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            enqueue_resume_task = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        AsyncBuiltinsAssembler::branch_if_non_thenable(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(value),
            enqueue_resume_task,
            slow_path,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, enqueue_resume_task);
        // Allocate and enqueue the specialized task directly.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base.base.base, context);
        let task = CodeStubAssembler::allocate_i32(
            &raw mut (*this).base.base.base.base,
            size_of::<AsyncResumeTask>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier(
            &raw mut (*this).base.base.base.base,
            task,
            RootIndex::AsyncResumeTaskMap,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            task,
            ObjectTraitsMicrotask::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET,
            RootIndex::UndefinedValue,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSGeneratorObject,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(&raw mut (*this).base.base.base.base, task, ObjectTraitsAsyncResumeTask::GENERATOR_OFFSET, generator);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            UnionHeapNumberBigInt,
            { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 },
        >(&raw mut (*this).base.base.base.base, task, ObjectTraitsAsyncResumeTask::VALUE_OFFSET, value);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            task,
            ObjectTraitsAsyncResumeTask::KIND_OFFSET,
            CodeAssembler::smi_constant_async_resume_task_kind(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                AsyncResumeTaskKind::Yield,
            ),
        );
        CodeAssembler::call_builtin_object::<HeapObject>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::EnqueueMicrotask,
            TNode::<Object>::from_t_node_native_context(native_context),
            task,
        );
        AsyncGeneratorBuiltinsAssembler::set_generator_awaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            generator,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base.base,
            )),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, slow_path);
        // Thenable or hooks active: fall back to full Await with closures.
        AsyncBuiltinsAssembler::await_(
            &raw mut (*this).base.base,
            context,
            generator,
            value,
            outer_promise,
            RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
        );
        AsyncGeneratorBuiltinsAssembler::set_generator_awaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            generator,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorYieldWithAwait(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorYieldWithAwaitAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorYieldWithAwait".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            646,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorYieldWithAwait,
        );
        AsyncGeneratorYieldWithAwaitAssembler::generate_async_generator_yield_with_await_impl(assembler);
    }
}

impl AsyncGeneratorYieldWithAwaitAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_26,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorYieldWithAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorYieldWithAwaitAssembler) {
        AsyncGeneratorYieldWithAwaitAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    pub unsafe fn generate_async_generator_yield_with_await_resolve_closure_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1191_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1485_VALUE.p() }),
        );
        let generator = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_generator_object_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        AsyncGeneratorBuiltinsAssembler::set_generator_not_awaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
        );
        // Per https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step
        // 9 Return ! AsyncGeneratorResolve(_F_.[[Generator]], _value_, *false*).
        CodeAssembler::call_builtin_t_node_object::<
            JSAsyncGeneratorObject,
            UnionHeapNumberBigInt,
            ReadOnly<False>,
            Object,
        >(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResolve,
            TNode::<Object>::from_t_node_context(context),
            generator,
            value,
            CodeStubAssembler::false_constant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::tail_call_builtin_object::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::from_t_node_context(context),
            generator,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorYieldWithAwaitResolveClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorYieldWithAwaitResolveClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorYieldWithAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            695,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorYieldWithAwaitResolveClosure,
        );
        AsyncGeneratorYieldWithAwaitResolveClosureAssembler::generate_async_generator_yield_with_await_resolve_closure_impl(assembler);
    }
}

impl AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorYieldWithAwaitResolveClosureAssembler) {
        AsyncGeneratorYieldWithAwaitResolveClosureAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorReturnAssembler {
    pub unsafe fn generate_async_generator_return_impl(this: *mut Self) {
        // AsyncGeneratorReturn is called when resuming requests with "return" resume
        // modes. It is similar to async_generator_await(), but selects different
        // resolve/reject closures depending on whether or not the generator is marked
        // as closed, and handles exception on Await explicitly.
        //
        // In particular, non-closed generators will resume the generator with either
        // "return" or "throw" resume modes, allowing finally blocks or catch blocks
        // to be evaluated, as if the `await` were performed within the body of the
        // generator. (per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.b)
        //
        // Closed generators do not resume the generator in the resolve/reject
        // closures, but instead simply perform async_generator_resolve or
        // async_generator_reject with the awaited value
        // (per https://tc39.es/proposal-async-iteration/#sec-asyncgeneratorresumenext
        // step 10.b.i)
        //
        // In all cases, the final step is to jump back to AsyncGeneratorResumeNext.
        let generator = Self::parameter::<JSAsyncGeneratorObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_35::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1287_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_35::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1874_VALUE.p() }),
        );
        let req = <CodeAssemblerCheckedNode<HeapObject, true>>::to_async_generator_request_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                AsyncGeneratorBuiltinsAssembler::load_first_async_generator_request_from_queue(
                    this as *mut AsyncGeneratorBuiltinsAssembler,
                    TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let state = AsyncGeneratorBuiltinsAssembler::load_generator_state(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
        );
        let make_closures = GenerateAsyncGeneratorReturnImplClosure {
            this_: this,
            generator: &raw const generator,
            state: &raw const state,
        };
        AsyncGeneratorBuiltinsAssembler::set_generator_awaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_35::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1711_VALUE.p() }),
        );
        let outer_promise = AsyncGeneratorBuiltinsAssembler::load_promise_from_async_generator_request(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            req,
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            await_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            closed_await_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base.base.base_code_assembler)
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base.base.base.base_code_assembler,
                    await_exception,
                    var_exception
                )
            );
            {
                rt::temp!(t, function_23);
                AsyncBuiltinsAssembler::await_fn(
                    &raw mut (*this).base.base,
                    context,
                    TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
                    value,
                    outer_promise,
                    {
                        function_23::construct_2::<GenerateAsyncGeneratorReturnImplClosure>(t.p(), make_closures);
                        t.live()
                    },
                    AwaitBehavior::Normal,
                );
            }
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base.base.base_code_assembler, done);
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, await_exception);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(AsyncGeneratorBuiltinsAssembler::is_generator_state_closed(
                this as *mut AsyncGeneratorBuiltinsAssembler,
                state,
            )),
            closed_await_exception,
            GotoHint::None,
        );
        // Tail call to AsyncGeneratorResumeNext
        AsyncGeneratorBuiltinsAssembler::async_generator_await_resume(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
            ResumeMode::Throw,
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, closed_await_exception);
        // Tail call to AsyncGeneratorResumeNext
        AsyncGeneratorBuiltinsAssembler::async_generator_return_closed_reject(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeStubAssembler::bind(&raw mut (*this).base.base.base.base, done);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturn(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorReturnAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorReturn".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            711,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturn,
        );
        AsyncGeneratorReturnAssembler::generate_async_generator_return_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncGeneratorReturnImplClosure {
    pub this_: *mut AsyncGeneratorReturnAssembler,
    pub generator: *const TNode<JSAsyncGeneratorObject>,
    pub state: *const TNode<Smi>,
}

impl GenerateAsyncGeneratorReturnImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> PairJSFunctionTNode {
        let await_context = AsyncBuiltinsAssembler::allocate_await_context(
            &raw mut (*(*this).this_).base.base,
            native_context,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(*(*this).generator),
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSFunction>,
            var_on_resolve = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
            >(&raw mut (*(*this).this_).base.base.base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSFunction>,
            var_on_reject = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
            >(&raw mut (*(*this).this_).base.base.base.base.base_code_assembler)
        );
        rt::object!(
            closed = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_closed = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*(*this).this_).base.base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(AsyncGeneratorBuiltinsAssembler::is_generator_state_closed(
                (*this).this_ as *mut AsyncGeneratorBuiltinsAssembler,
                *(*this).state,
            )),
            closed,
            not_closed,
            BranchHint::None,
        );
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base.base.base, closed);
        TypedCodeAssemblerVariable::<JSFunction>::assign(
            var_on_resolve,
            CodeStubAssembler::allocate_root_function_with_context_root_index(
                &raw mut (*(*this).this_).base.base.base.base,
                RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun,
                await_context,
                optional::<TNode<NativeContext>>::from_v_ref(native_context),
            ),
        );
        TypedCodeAssemblerVariable::<JSFunction>::assign(
            var_on_reject,
            CodeStubAssembler::allocate_root_function_with_context_root_index(
                &raw mut (*(*this).this_).base.base.base.base,
                RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun,
                await_context,
                optional::<TNode<NativeContext>>::from_v_ref(native_context),
            ),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base.base.base_code_assembler, done);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base.base.base, not_closed);
        TypedCodeAssemblerVariable::<JSFunction>::assign(
            var_on_resolve,
            CodeStubAssembler::allocate_root_function_with_context_root_index(
                &raw mut (*(*this).this_).base.base.base.base,
                RootIndex::AsyncGeneratorReturnResolveClosureSharedFun,
                await_context,
                optional::<TNode<NativeContext>>::from_v_ref(native_context),
            ),
        );
        TypedCodeAssemblerVariable::<JSFunction>::assign(
            var_on_reject,
            CodeStubAssembler::allocate_root_function_with_context_root_index(
                &raw mut (*(*this).this_).base.base.base.base,
                RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
                await_context,
                optional::<TNode<NativeContext>>::from_v_ref(native_context),
            ),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base.base.base_code_assembler, done);
        CodeStubAssembler::bind(&raw mut (*(*this).this_).base.base.base.base, done);
        make_pair::<TNode<JSFunction>, TNode<JSFunction>>(
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_resolve),
            TypedCodeAssemblerVariable::<JSFunction>::value(var_on_reject),
        )
    }
}

impl AsyncGeneratorReturnAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_35,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnAssembler) { AsyncGeneratorReturnAssembler::destroy(this) }
}

impl Call<TNode<NativeContext>, PairJSFunctionTNode, 0, (), 0> for GenerateAsyncGeneratorReturnImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, native_context: TNode<NativeContext>) -> PairJSFunctionTNode {
        GenerateAsyncGeneratorReturnImplClosure::call(this, native_context)
    }
}

/// On-resolve closure for Await in AsyncGeneratorReturn
/// Resume the generator with "return" resume_mode, and finally perform
/// AsyncGeneratorResumeNext. Per
/// https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorReturnResolveClosureAssembler {
    pub unsafe fn generate_async_generator_return_resolve_closure_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_316_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_450_VALUE.p() }),
        );
        AsyncGeneratorBuiltinsAssembler::async_generator_await_resume_closure(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            TNode::<Object>::from_t_node_js_any(value),
            ResumeMode::Return,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnResolveClosure(state: *mut CodeAssemblerState) {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        rt::object!(assembler = AsyncGeneratorReturnResolveClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorReturnResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            806,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturnResolveClosure,
        );
        AsyncGeneratorReturnResolveClosureAssembler::generate_async_generator_return_resolve_closure_impl(assembler);
    }
}

impl AsyncGeneratorReturnResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorReturnResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnResolveClosureAssembler) {
        AsyncGeneratorReturnResolveClosureAssembler::destroy(this)
    }
}

/// On-resolve closure for Await in AsyncGeneratorReturn
/// Perform async_generator_resolve({awaited_value}, true) and finally perform
/// AsyncGeneratorResumeNext.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnClosedResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorReturnClosedResolveClosureAssembler {
    pub unsafe fn generate_async_generator_return_closed_resolve_closure_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1267_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1355_VALUE.p() }),
        );
        let generator = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_generator_object_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        AsyncGeneratorBuiltinsAssembler::set_generator_not_awaiting(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator),
        );
        // https://tc39.es/proposal-async-iteration/
        //    #async-generator-resume-next-return-processor-fulfilled step 2:
        //  Return ! AsyncGeneratorResolve(_F_.[[Generator]], _value_, *true*).
        CodeAssembler::call_builtin_t_node_object::<
            JSAsyncGeneratorObject,
            UnionHeapNumberBigInt,
            ReadOnly<True>,
            Object,
        >(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResolve,
            TNode::<Object>::from_t_node_context(context),
            generator,
            value,
            CodeStubAssembler::true_constant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::tail_call_builtin_object::<JSAsyncGeneratorObject>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::AsyncGeneratorResumeNext,
            TNode::<Object>::from_t_node_context(context),
            generator,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnClosedResolveClosure(state: *mut CodeAssemblerState) {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform async_generator_resolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        rt::object!(assembler = AsyncGeneratorReturnClosedResolveClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorReturnClosedResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            816,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturnClosedResolveClosure,
        );
        AsyncGeneratorReturnClosedResolveClosureAssembler::generate_async_generator_return_closed_resolve_closure_impl(
            assembler,
        );
    }
}

impl AsyncGeneratorReturnClosedResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform async_generator_resolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform async_generator_resolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorReturnClosedResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnClosedResolveClosureAssembler) {
        AsyncGeneratorReturnClosedResolveClosureAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnClosedRejectClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

impl AsyncGeneratorReturnClosedRejectClosureAssembler {
    pub unsafe fn generate_async_generator_return_closed_reject_closure_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1001_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2017_VALUE.p() }),
        );
        let generator = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_generator_object_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        AsyncGeneratorBuiltinsAssembler::async_generator_return_closed_reject(
            this as *mut AsyncGeneratorBuiltinsAssembler,
            context,
            generator,
            TNode::<Object>::from_t_node_js_any(value),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncGeneratorBuiltinsAssembler::destroy(this as *mut AsyncGeneratorBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnClosedRejectClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncGeneratorReturnClosedRejectClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncGeneratorReturnClosedRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-generator-gen.cc".as_ptr(),
            834,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncGeneratorReturnClosedRejectClosure,
        );
        AsyncGeneratorReturnClosedRejectClosureAssembler::generate_async_generator_return_closed_reject_closure_impl(
            assembler,
        );
    }
}

impl AsyncGeneratorReturnClosedRejectClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncGeneratorBuiltinsAssembler::construct(this as *mut AsyncGeneratorBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for AsyncGeneratorReturnClosedRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnClosedRejectClosureAssembler) {
        AsyncGeneratorReturnClosedRejectClosureAssembler::destroy(this)
    }
}
