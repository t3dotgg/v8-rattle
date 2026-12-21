// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-generator-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_13;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::lib::utility::{make_pair, pair};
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
    SOURCE_LOCATION_IMPL_1047_VALUE, SOURCE_LOCATION_IMPL_1052_VALUE, SOURCE_LOCATION_IMPL_1072_VALUE,
    SOURCE_LOCATION_IMPL_1081_VALUE, SOURCE_LOCATION_IMPL_1111_VALUE, SOURCE_LOCATION_IMPL_1112_VALUE,
    SOURCE_LOCATION_IMPL_1141_VALUE, SOURCE_LOCATION_IMPL_1227_VALUE, SOURCE_LOCATION_IMPL_122_VALUE,
    SOURCE_LOCATION_IMPL_1252_VALUE, SOURCE_LOCATION_IMPL_1396_VALUE, SOURCE_LOCATION_IMPL_1416_VALUE,
    SOURCE_LOCATION_IMPL_1466_VALUE, SOURCE_LOCATION_IMPL_1542_VALUE, SOURCE_LOCATION_IMPL_1619_VALUE,
    SOURCE_LOCATION_IMPL_16_VALUE, SOURCE_LOCATION_IMPL_1746_VALUE, SOURCE_LOCATION_IMPL_1816_VALUE,
    SOURCE_LOCATION_IMPL_1832_VALUE, SOURCE_LOCATION_IMPL_1838_VALUE, SOURCE_LOCATION_IMPL_1909_VALUE,
    SOURCE_LOCATION_IMPL_1933_VALUE, SOURCE_LOCATION_IMPL_2020_VALUE, SOURCE_LOCATION_IMPL_2060_VALUE,
    SOURCE_LOCATION_IMPL_2075_VALUE, SOURCE_LOCATION_IMPL_209_VALUE, SOURCE_LOCATION_IMPL_291_VALUE,
    SOURCE_LOCATION_IMPL_2_VALUE, SOURCE_LOCATION_IMPL_303_VALUE, SOURCE_LOCATION_IMPL_468_VALUE,
    SOURCE_LOCATION_IMPL_484_VALUE, SOURCE_LOCATION_IMPL_506_VALUE, SOURCE_LOCATION_IMPL_565_VALUE,
    SOURCE_LOCATION_IMPL_634_VALUE, SOURCE_LOCATION_IMPL_664_VALUE, SOURCE_LOCATION_IMPL_944_VALUE,
    SOURCE_LOCATION_IMPL_967_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubArguments};
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_15, ArrayIncludesHoleyDoublesDescriptorParameterIndices_27,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_28, ArrayIncludesHoleyDoublesDescriptorParameterIndices_37,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_38, ArrayIncludesHoleyDoublesDescriptorParameterIndices_56,
};
use crate::src::codegen::tnode::{
    BoolT, Int32T, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf,
    MachineTypeOfHeapObject, MachineTypeOfSmi, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{AsyncGeneratorRequest, JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::AsyncResumeTaskKind;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::RootIndex;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorBuiltinsAssembler, base: AsyncBuiltinsAssembler);

impl AsyncGeneratorBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { AsyncBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { AsyncBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn load_generator_state(&self, generator: TNode<JSGeneratorObject>) -> TNode<Smi> {
        self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
        )
    }

    #[inline]
    pub unsafe fn is_generator_state_closed(&self, state: TNode<Smi>) -> TNode<BoolT> {
        self.smi_equal(state, self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED))
    }

    #[inline]
    pub unsafe fn is_generator_state_suspended_at_start(&self, state: TNode<Smi>) -> TNode<BoolT> {
        self.smi_equal(state, self.smi_constant_i32(0))
    }

    #[inline]
    pub unsafe fn is_generator_awaiting(&self, generator: TNode<JSGeneratorObject>) -> TNode<BoolT> {
        let is_generator_awaiting = self.load_object_field(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
        );
        self.tagged_equal(
            TNode::from_t_node_object(is_generator_awaiting),
            TNode::from_t_node_smi(self.smi_constant_i32(1)),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_122_VALUE.p() }),
        )
    }

    #[inline]
    pub unsafe fn set_generator_awaiting(&self, generator: TNode<JSGeneratorObject>) {
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            self.smi_constant_i32(1),
        );
    }

    #[inline]
    pub unsafe fn set_generator_not_awaiting(&self, generator: TNode<JSGeneratorObject>) {
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, is_awaiting) as i32,
            self.smi_constant_i32(0),
        );
    }

    #[inline]
    pub unsafe fn close_generator(&self, generator: TNode<JSGeneratorObject>) {
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSGeneratorObject, continuation) as i32,
            self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED),
        );
    }

    #[inline]
    pub unsafe fn load_first_async_generator_request_from_queue(
        &self,
        generator: TNode<JSGeneratorObject>,
    ) -> TNode<HeapObject> {
        self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
            TNode::from_t_node_js_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
        )
    }

    #[inline]
    pub unsafe fn load_resume_type_from_async_generator_request(
        &self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<Smi> {
        self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, resume_mode) as i32,
        )
    }

    #[inline]
    pub unsafe fn load_promise_from_async_generator_request(
        &self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<JSPromise> {
        self.load_object_field_as::<JSPromise, MachineTypeOf_2<JSPromise>>(
            TNode::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, promise) as i32,
        )
    }

    #[inline]
    pub unsafe fn load_value_from_async_generator_request(
        &self,
        request: TNode<AsyncGeneratorRequest>,
    ) -> TNode<Object> {
        self.load_object_field(
            TNode::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, value) as i32,
        )
    }

    #[inline]
    pub unsafe fn is_abrupt_resume_type(&self, resume_type: TNode<Smi>) -> TNode<BoolT> {
        self.smi_not_equal(resume_type, self.smi_constant_resume_mode(ResumeMode::Next))
    }

    /// Shared implementation for the 3 Async Iterator protocol methods of Async
    /// Generators.
    pub unsafe fn async_generator_enqueue(
        &self,
        args: Ptr<CodeStubArguments>,
        context: TNode<Context>,
        receiver: TNode<Object>,
        value: TNode<Object>,
        resume_mode: ResumeMode,
        method_name: Ptr<i8>,
    ) {
        // async_generator_enqueue produces a new Promise, and appends it to the list
        // of async generator requests to be executed. If the generator is not
        // presently executing, then this method will loop through, processing each
        // request from front to back.
        // This loop resides in AsyncGeneratorResumeNext.
        let promise = self.base_torque_generated_exported_macros_assembler.NewJSPromise_2(context);
        rt::object!(
            if_receiverisincompatible =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver))),
            if_receiverisincompatible,
            GotoHint::None,
        );
        self.goto_if_not(
            TNode::from_t_node(self.has_instance_type(
                cast!(self, receiver, Object, HeapObject),
                instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE,
            )),
            if_receiverisincompatible,
            GotoHint::None,
        );
        {
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let generator = cast!(self, receiver, Object, JSAsyncGeneratorObject);
            let req = self.allocate_async_generator_request(resume_mode, value, promise);
            self.add_async_generator_request_to_queue(generator, req);
            // Let state be generator.[[AsyncGeneratorState]]
            // If state is not "executing", then
            //     Perform AsyncGeneratorResumeNext(Generator)
            // Check if the {receiver} is running or already closed.
            let continuation = self.load_generator_state(TNode::from_t_node_js_async_generator_object(generator));
            self.goto_if(
                TNode::from_t_node(
                    self.smi_equal(continuation, self.smi_constant_i32(JSGeneratorObject::GENERATOR_EXECUTING)),
                ),
                done,
                GotoHint::None,
            );
            self.call_builtin_with_arg::<Object, JSAsyncGeneratorObject>(
                builtin::AsyncGeneratorResumeNext,
                TNode::from_t_node_context(context),
                generator,
            );
            self.goto(done);
            self.bind(done);
            args.pop_and_return(TNode::from_t_node_js_promise(promise));
        }
        self.bind(if_receiverisincompatible);
        self.call_builtin_with_3_args::<Object, JSPromise, HeapObject, ReadOnly<True>>(
            builtin::RejectPromise,
            TNode::from_t_node_context(context),
            promise,
            self.make_type_error_string(
                MessageTemplate::IncompatibleMethodReceiver,
                context,
                self.string_constant(method_name),
                receiver,
            ),
            self.true_constant(),
        );
        args.pop_and_return(TNode::from_t_node_js_promise(promise));
    }

    pub unsafe fn allocate_async_generator_request(
        &self,
        resume_mode: ResumeMode,
        resume_value: TNode<Object>,
        promise: TNode<JSPromise>,
    ) -> TNode<AsyncGeneratorRequest> {
        let request = self.allocate_i32(
            size_of::<AsyncGeneratorRequest>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.store_map_no_write_barrier(request, RootIndex::AsyncGeneratorRequestMap);
        self.store_object_field_no_write_barrier_i32::<ReadOnly<Undefined>, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(request, offset_of!(AsyncGeneratorRequest, next) as i32, self.undefined_constant());
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            request,
            offset_of!(AsyncGeneratorRequest, resume_mode) as i32,
            self.smi_constant_resume_mode(resume_mode),
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            request,
            offset_of!(AsyncGeneratorRequest, value) as i32,
            resume_value,
        );
        self.store_object_field_no_write_barrier_i32::<JSPromise, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            request,
            offset_of!(AsyncGeneratorRequest, promise) as i32,
            promise,
        );
        self.store_object_field_root(
            request,
            offset_of!(AsyncGeneratorRequest, next) as i32,
            RootIndex::UndefinedValue,
        );
        cast!(self, request, HeapObject, AsyncGeneratorRequest)
    }

    pub unsafe fn call_resume_generator_trampoline_and_catch(
        &self,
        context: TNode<Context>,
        generator: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
    ) {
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
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.call_builtin_with_2_args::<Object, Object, JSAsyncGeneratorObject>(
                builtin::ResumeGeneratorTrampoline,
                TNode::from_t_node_context(context),
                value,
                generator,
            );
            self.goto(done);
        }
        self.bind(if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        self.set_pending_message(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
        // Close the generator before rejecting so that input_or_debug_pos (which
        // ResumeGeneratorTrampoline already overwrote with the resume value) is not
        // left holding a non-Smi value while the generator appears suspended, and
        // so subsequent requests in the queue see a closed generator.
        self.close_generator(TNode::from_t_node_js_async_generator_object(generator));
        self.call_builtin_with_2_args::<Object, JSAsyncGeneratorObject, Object>(
            builtin::AsyncGeneratorReject,
            TNode::from_t_node_context(context),
            generator,
            var_exception.value(),
        );
        self.goto(done);
        self.bind(done);
    }

    pub unsafe fn async_generator_await_resume(
        &self,
        context: TNode<Context>,
        async_generator_object: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
        resume_mode: ResumeMode,
    ) {
        self.set_generator_not_awaiting(TNode::from_t_node_js_async_generator_object(async_generator_object));
        // Remember the {resume_mode} for the {async_generator_object}.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_generator_object(async_generator_object),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            self.smi_constant_resume_mode(resume_mode),
        );
        self.call_resume_generator_trampoline_and_catch(context, async_generator_object, value);
        self.tail_call_builtin_with_arg::<JSAsyncGeneratorObject>(
            builtin::AsyncGeneratorResumeNext,
            TNode::from_t_node_context(context),
            async_generator_object,
        );
    }

    pub unsafe fn async_generator_await_resume_closure(
        &self,
        context: TNode<Context>,
        value: TNode<Object>,
        resume_mode: ResumeMode,
    ) {
        let async_generator_object = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::EXTENSION_INDEX as i32),
            Object,
            JSAsyncGeneratorObject
        );
        self.async_generator_await_resume(context, async_generator_object, value, resume_mode);
    }

    /// Shared implementation of the catchable and uncatchable variations of Await
    /// for AsyncGenerators.
    pub unsafe fn async_generator_await(&self) {
        let async_generator_object = self.parameter::<JSAsyncGeneratorObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_37::AsyncGeneratorObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1416_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_37::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1466_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_37::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() }),
        );
        let request = cast!(
            self,
            self.load_first_async_generator_request_from_queue(TNode::from_t_node_js_async_generator_object(
                async_generator_object
            )),
            HeapObject,
            AsyncGeneratorRequest
        );
        let outer_promise = self.load_object_field_as::<JSPromise, MachineTypeOf_2<JSPromise>>(
            TNode::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, promise) as i32,
        );
        // TODO(jgruber): For non-thenable values, use AsyncResumeTask with a new
        // Await kind to skip AwaitContext + closure allocation.
        self.await_(
            context,
            TNode::from_t_node_js_async_generator_object(async_generator_object),
            value,
            outer_promise,
            RootIndex::AsyncGeneratorAwaitResolveClosureSharedFun,
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
        );
        self.set_generator_awaiting(TNode::from_t_node_js_async_generator_object(async_generator_object));
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    pub unsafe fn add_async_generator_request_to_queue(
        &self,
        generator: TNode<JSAsyncGeneratorObject>,
        request: TNode<AsyncGeneratorRequest>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_current = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_current.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        var_current.assign(self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
            TNode::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.is_undefined(
                TNode::from_t_node_heap_object(var_current.value()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1832_VALUE.p() }),
            )),
            empty,
            loop_,
            BranchHint::None,
        );
        self.bind(empty);
        self.store_object_field_object(
            TNode::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
            TNode::from_t_node_async_generator_request(request),
        );
        self.goto(done);
        self.bind(loop_);
        {
            rt::object!(
                loop_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                next_empty =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let current = cast!(self, var_current.value(), HeapObject, AsyncGeneratorRequest);
            let next = self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                TNode::from_t_node_async_generator_request(current),
                offset_of!(AsyncGeneratorRequest, next) as i32,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(next),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1816_VALUE.p() }),
                )),
                next_empty,
                loop_next,
                BranchHint::None,
            );
            self.bind(next_empty);
            self.store_object_field_object(
                TNode::from_t_node_async_generator_request(current),
                offset_of!(AsyncGeneratorRequest, next) as i32,
                TNode::from_t_node_async_generator_request(request),
            );
            self.goto(done);
            self.bind(loop_next);
            var_current.assign(next);
            self.goto(loop_);
        }
        self.bind(done);
    }

    pub unsafe fn take_first_async_generator_request_from_queue(
        &self,
        generator: TNode<JSAsyncGeneratorObject>,
    ) -> TNode<AsyncGeneratorRequest> {
        // Removes and returns the first AsyncGeneratorRequest from a
        // JSAsyncGeneratorObject's queue. Asserts that the queue is not empty.
        let request = self.load_object_field_as::<AsyncGeneratorRequest, MachineTypeOf_2<AsyncGeneratorRequest>>(
            TNode::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
        );
        let next = self.load_object_field(
            TNode::from_t_node_async_generator_request(request),
            offset_of!(AsyncGeneratorRequest, next) as i32,
        );
        self.store_object_field_object(
            TNode::from_t_node_js_async_generator_object(generator),
            offset_of!(JSAsyncGeneratorObject, queue) as i32,
            next,
        );
        request
    }

    pub unsafe fn async_generator_return_closed_reject(
        &self,
        context: TNode<Context>,
        generator: TNode<JSAsyncGeneratorObject>,
        value: TNode<Object>,
    ) {
        self.set_generator_not_awaiting(TNode::from_t_node_js_async_generator_object(generator));
        // https://tc39.es/proposal-async-iteration/
        //    #async-generator-resume-next-return-processor-rejected step 2:
        // Return ! AsyncGeneratorReject(_F_.[[Generator]], _reason_).
        self.call_builtin_with_2_args::<Object, JSAsyncGeneratorObject, Object>(
            builtin::AsyncGeneratorReject,
            TNode::from_t_node_context(context),
            generator,
            value,
        );
        self.tail_call_builtin_with_arg::<JSAsyncGeneratorObject>(
            builtin::AsyncGeneratorResumeNext,
            TNode::from_t_node_context(context),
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

rt::derives!(AsyncGeneratorPrototypeNextAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorPrototypeNextAssembler {
    pub unsafe fn generate_async_generator_prototype_next_impl(&self) {
        let value_arg: i32 = 0;
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.base.base.p(), argc));
        let generator = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(value_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_967_VALUE.p() }),
        );
        self.async_generator_enqueue(
            args,
            context,
            generator,
            value,
            ResumeMode::Next,
            c"[AsyncGenerator].prototype.next".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        rt::object!(assembler = AsyncGeneratorPrototypeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorPrototypeNext".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            398,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorPrototypeNext);
        assembler.generate_async_generator_prototype_next_impl();
    }
}

impl AsyncGeneratorPrototypeNextAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_75,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-next
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-next
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncGeneratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeNextAssembler) {
        AsyncGeneratorPrototypeNextAssembler::destroy(&*this)
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeReturnAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorPrototypeReturnAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorPrototypeReturnAssembler {
    pub unsafe fn generate_async_generator_prototype_return_impl(&self) {
        let value_arg: i32 = 0;
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.base.base.p(), argc));
        let generator = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(value_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1909_VALUE.p() }),
        );
        self.async_generator_enqueue(
            args,
            context,
            generator,
            value,
            ResumeMode::Return,
            c"[AsyncGenerator].prototype.return".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeReturn(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        rt::object!(assembler = AsyncGeneratorPrototypeReturnAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorPrototypeReturn".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            416,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorPrototypeReturn);
        assembler.generate_async_generator_prototype_return_impl();
    }
}

impl AsyncGeneratorPrototypeReturnAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_76,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-return
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-return
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncGeneratorPrototypeReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeReturnAssembler) {
        AsyncGeneratorPrototypeReturnAssembler::destroy(&*this)
    }
}

/// https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
/// https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorPrototypeThrowAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorPrototypeThrowAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorPrototypeThrowAssembler {
    pub unsafe fn generate_async_generator_prototype_throw_impl(&self) {
        let value_arg: i32 = 0;
        let argc =
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(self.unchecked_parameter(
                BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77::JSActualArgumentsCount,
            )));
        rt::local!(args = CodeStubArguments::construct(self.base.base.base.base.p(), argc));
        let generator = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        let value = TNode::<Object>::from_t_node_js_any(args.get_optional_argument_value_i32(value_arg));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1838_VALUE.p() }),
        );
        self.async_generator_enqueue(
            args,
            context,
            generator,
            value,
            ResumeMode::Throw,
            c"[AsyncGenerator].prototype.throw".p(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorPrototypeThrow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        rt::object!(assembler = AsyncGeneratorPrototypeThrowAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorPrototypeThrow".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            434,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorPrototypeThrow);
        assembler.generate_async_generator_prototype_throw_impl();
    }
}

impl AsyncGeneratorPrototypeThrowAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_77,
    ) -> TNode<Int32T> {
        // https://tc39.es/proposal-async-iteration/#sec-asyncgenerator-prototype-throw
        // https://tc39.es/ecma262/#sec-asyncgenerator-prototype-throw
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for AsyncGeneratorPrototypeThrowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorPrototypeThrowAssembler) {
        AsyncGeneratorPrototypeThrowAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorAwaitResolveClosureAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorAwaitResolveClosureAssembler {
    pub unsafe fn generate_async_generator_await_resolve_closure_impl(&self) {
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1227_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1141_VALUE.p() }),
        );
        self.async_generator_await_resume_closure(context, TNode::from_t_node_js_any(value), ResumeMode::Next);
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwaitResolveClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorAwaitResolveClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorAwaitResolveClosure".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            450,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorAwaitResolveClosure);
        assembler.generate_async_generator_await_resolve_closure_impl();
    }
}

impl AsyncGeneratorAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_45,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitResolveClosureAssembler) {
        AsyncGeneratorAwaitResolveClosureAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitRejectClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorAwaitRejectClosureAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorAwaitRejectClosureAssembler {
    pub unsafe fn generate_async_generator_await_reject_closure_impl(&self) {
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_209_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_944_VALUE.p() }),
        );
        // Restart in Rethrow mode, as this exception was already thrown and we don't
        // want to trigger a second debug break event or change the message location.
        self.async_generator_await_resume_closure(context, TNode::from_t_node_js_any(value), ResumeMode::Rethrow);
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwaitRejectClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorAwaitRejectClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorAwaitRejectClosure".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            457,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorAwaitRejectClosure);
        assembler.generate_async_generator_await_reject_closure_impl();
    }
}

impl AsyncGeneratorAwaitRejectClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_44,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorAwaitRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitRejectClosureAssembler) {
        AsyncGeneratorAwaitRejectClosureAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorAwaitAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorAwaitAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorAwaitAssembler {
    pub unsafe fn generate_async_generator_await_impl(&self) { self.async_generator_await(); }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorAwait(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorAwaitAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorAwait".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            466,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorAwait);
        assembler.generate_async_generator_await_impl();
    }
}

impl AsyncGeneratorAwaitAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }
}

impl rt::Destroy for AsyncGeneratorAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorAwaitAssembler) { AsyncGeneratorAwaitAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorResumeNextAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorResumeNextAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorResumeNextAssembler {
    pub unsafe fn generate_async_generator_resume_next_impl(&self) {
        let generator = self.parameter::<JSAsyncGeneratorObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_56::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_634_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_56::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_565_VALUE.p() }),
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
                self.load_generator_state(TNode::from_t_node_js_async_generator_object(generator)),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_next = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                self.load_first_async_generator_request_from_queue(TNode::from_t_node_js_async_generator_object(
                    generator
                )),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            start = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_state.cast(), var_next.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(start);
        self.bind(start);
        // Stop resuming if suspended for Await.
        self.return_if(
            self.is_generator_awaiting(TNode::from_t_node_js_async_generator_object(generator)),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
        );
        // Stop resuming if request queue is empty.
        self.return_if(
            self.is_undefined(
                TNode::from_t_node_heap_object(var_next.value()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1111_VALUE.p() }),
            ),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
        );
        let next = cast!(self, var_next.value(), HeapObject, AsyncGeneratorRequest);
        let resume_type = self.load_resume_type_from_async_generator_request(next);
        rt::object!(
            if_abrupt =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_normal =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            resume_generator =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_abrupt_resume_type(resume_type)),
            if_abrupt,
            if_normal,
            BranchHint::None,
        );
        self.bind(if_abrupt);
        {
            rt::object!(
                settle_promise =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_return =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_throw =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_generator_state_suspended_at_start(var_state.value())),
                settle_promise,
                GotoHint::None,
            );
            self.close_generator(TNode::from_t_node_js_async_generator_object(generator));
            var_state.assign(self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED));
            self.goto(settle_promise);
            self.bind(settle_promise);
            let next_value = self.load_value_from_async_generator_request(next);
            self.branch_integral_t(
                TNode::from_t_node(self.smi_equal(resume_type, self.smi_constant_resume_mode(ResumeMode::Return))),
                if_return,
                if_throw,
                BranchHint::None,
            );
            self.bind(if_return);
            // For "return" completions, await the sent value. If the Await succeeds,
            // and the generator is not closed, resume the generator with a "return"
            // completion to allow `finally` blocks to be evaluated. Otherwise, perform
            // async_generator_resolve(awaitedValue, true). If the await fails and the
            // generator is not closed, resume the generator with a "throw" completion.
            // If the generator was closed, perform async_generator_reject(thrownValue).
            // In all cases, the last step is to call AsyncGeneratorResumeNext.
            self.tail_call_builtin_with_2_args::<JSAsyncGeneratorObject, Object>(
                builtin::AsyncGeneratorReturn,
                TNode::from_t_node_context(context),
                generator,
                next_value,
            );
            self.bind(if_throw);
            self.goto_if_not(
                TNode::from_t_node(self.is_generator_state_closed(var_state.value())),
                resume_generator,
                GotoHint::None,
            );
            self.call_builtin_with_2_args::<Object, JSAsyncGeneratorObject, Object>(
                builtin::AsyncGeneratorReject,
                TNode::from_t_node_context(context),
                generator,
                next_value,
            );
            var_next.assign(self.load_first_async_generator_request_from_queue(
                TNode::from_t_node_js_async_generator_object(generator),
            ));
            self.goto(start);
        }
        self.bind(if_normal);
        self.goto_if_not(
            TNode::from_t_node(self.is_generator_state_closed(var_state.value())),
            resume_generator,
            GotoHint::None,
        );
        self.call_builtin_with_3_args::<Object, JSAsyncGeneratorObject, ReadOnly<Undefined>, ReadOnly<True>>(
            builtin::AsyncGeneratorResolve,
            TNode::from_t_node_context(context),
            generator,
            self.undefined_constant(),
            self.true_constant(),
        );
        var_state.assign(self.load_generator_state(TNode::from_t_node_js_async_generator_object(generator)));
        var_next.assign(
            self.load_first_async_generator_request_from_queue(TNode::from_t_node_js_async_generator_object(generator)),
        );
        self.goto(start);
        self.bind(resume_generator);
        // Remember the {resume_type} for the {generator}.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_generator_object(generator),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            resume_type,
        );
        self.call_resume_generator_trampoline_and_catch(
            context,
            generator,
            self.load_value_from_async_generator_request(next),
        );
        var_state.assign(self.load_generator_state(TNode::from_t_node_js_async_generator_object(generator)));
        var_next.assign(
            self.load_first_async_generator_request_from_queue(TNode::from_t_node_js_async_generator_object(generator)),
        );
        self.goto(start);
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorResumeNext(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorResumeNextAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorResumeNext".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            470,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorResumeNext);
        assembler.generate_async_generator_resume_next_impl();
    }
}

impl AsyncGeneratorResumeNextAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_56,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorResumeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorResumeNextAssembler) {
        AsyncGeneratorResumeNextAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorResolveAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorResolveAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorResolveAssembler {
    pub unsafe fn generate_async_generator_resolve_impl(&self) {
        let generator = self.parameter::<JSAsyncGeneratorObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1081_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_664_VALUE.p() }),
        );
        let done = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::Done,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_468_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_15::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1542_VALUE.p() }),
        );
        // This operation should be called only when the `value` parameter has been
        // Await-ed. Typically, this means `value` is not a JSPromise value. However,
        // it may be a JSPromise value whose "then" method has been overridden to a
        // non-callable value. This can't be checked with assertions due to being
        // observable, but keep it in mind.

        let next = self.take_first_async_generator_request_from_queue(generator);
        let promise = self.load_promise_from_async_generator_request(next);
        // Let iteratorResult be create_iter_result_object(value, done).
        let iter_result = self.allocate_i32(
            JSIteratorResult::SIZE as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(self.load_native_context(context)),
                ContextField::ITERATOR_RESULT_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        self.store_map_no_write_barrier_map(iter_result, map);
        self.store_object_field_root(
            iter_result,
            offset_of!(JSIteratorResult, base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.store_object_field_root(iter_result, offset_of!(JSObject, elements) as i32, RootIndex::EmptyFixedArray);
        self.store_object_field_no_write_barrier_i32::<JSAny, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            iter_result,
            JSIteratorResult::VALUE_OFFSET as i32,
            value,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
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
            if_fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            return_promise =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_force_slow_path(if_slow);
        self.goto_if(
            TNode::from_t_node(self.is_isolate_promise_hook_enabled_or_has_async_event_delegate()),
            if_slow,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_promise_then_protector_cell_invalid()),
            if_slow,
            if_fast,
            BranchHint::None,
        );
        self.bind(if_fast);
        // Skip the "then" on {iter_result} and directly fulfill the {promise}
        // with the {iter_result}.
        self.call_builtin_with_2_args::<Object, JSPromise, HeapObject>(
            builtin::FulfillPromise,
            TNode::from_t_node_context(context),
            promise,
            iter_result,
        );
        self.goto(return_promise);
        self.bind(if_slow);
        // Perform Call(promiseCapability.[[Resolve]], undefined, «iteratorResult»).
        self.call_builtin_with_2_args::<Object, JSPromise, HeapObject>(
            builtin::ResolvePromise,
            TNode::from_t_node_context(context),
            promise,
            iter_result,
        );
        self.goto(return_promise);
        // Per spec, async_generator_resolve() returns undefined. However, for the
        // benefit of %TraceExit(), return the Promise.
        self.bind(return_promise);
        self.return_(TNode::from_t_node_js_promise(promise));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorResolve(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorResolveAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorResolve".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            560,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorResolve);
        assembler.generate_async_generator_resolve_impl();
    }
}

impl AsyncGeneratorResolveAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_15,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorResolveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorResolveAssembler) { AsyncGeneratorResolveAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorRejectAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorRejectAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorRejectAssembler {
    pub unsafe fn generate_async_generator_reject_impl(&self) {
        let generator = self.parameter::<JSAsyncGeneratorObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_27::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1252_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_27::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_291_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_27::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1072_VALUE.p() }),
        );
        let next = self.take_first_async_generator_request_from_queue(generator);
        let promise = self.load_promise_from_async_generator_request(next);
        // No debug event needed, there was already a debug event that got us here.
        self.return_(self.call_builtin_with_3_args::<Object, JSPromise, JSAny, ReadOnly<False>>(
            builtin::RejectPromise,
            TNode::from_t_node_context(context),
            promise,
            value,
            self.false_constant(),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorRejectAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorReject".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            631,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorReject);
        assembler.generate_async_generator_reject_impl();
    }
}

impl AsyncGeneratorRejectAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_27,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorRejectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorRejectAssembler) { AsyncGeneratorRejectAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorYieldWithAwaitAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorYieldWithAwaitAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorYieldWithAwaitAssembler {
    pub unsafe fn generate_async_generator_yield_with_await_impl(&self) {
        let generator = self.parameter::<JSGeneratorObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_484_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1396_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_28::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1619_VALUE.p() }),
        );
        let request = cast!(
            self,
            self.load_first_async_generator_request_from_queue(generator),
            HeapObject,
            AsyncGeneratorRequest
        );
        let outer_promise = self.load_promise_from_async_generator_request(request);
        // Fast path: for non-thenable values without hooks/debug active, enqueue
        // a specialized AsyncResumeTask instead of going through Await() which
        // allocates closures. This saves ~3 heap allocations per yield.
        rt::object!(
            slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            enqueue_resume_task =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_non_thenable(context, TNode::from_t_node_js_any(value), enqueue_resume_task, slow_path);
        self.bind(enqueue_resume_task);
        self.enqueue_async_resume_task(
            self.load_native_context(context),
            generator,
            TNode::from_t_node_js_any(value),
            AsyncResumeTaskKind::Yield as i32,
        );
        self.set_generator_awaiting(generator);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(slow_path);
        // Thenable or hooks active: fall back to full Await with closures.
        self.await_(
            context,
            generator,
            value,
            outer_promise,
            RootIndex::AsyncGeneratorYieldWithAwaitResolveClosureSharedFun,
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
        );
        self.set_generator_awaiting(generator);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorYieldWithAwait(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorYieldWithAwaitAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorYieldWithAwait".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            646,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorYieldWithAwait);
        assembler.generate_async_generator_yield_with_await_impl();
    }
}

impl AsyncGeneratorYieldWithAwaitAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_28,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorYieldWithAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorYieldWithAwaitAssembler) {
        AsyncGeneratorYieldWithAwaitAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorYieldWithAwaitResolveClosureAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    pub unsafe fn generate_async_generator_yield_with_await_resolve_closure_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_303_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1047_VALUE.p() }),
        );
        let generator = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::EXTENSION_INDEX as i32),
            Object,
            JSAsyncGeneratorObject
        );
        self.set_generator_not_awaiting(TNode::from_t_node_js_async_generator_object(generator));
        // Per https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step
        // 9 Return ! AsyncGeneratorResolve(_F_.[[Generator]], _value_, *false*).
        self.call_builtin_with_3_args::<Object, JSAsyncGeneratorObject, JSAny, ReadOnly<False>>(
            builtin::AsyncGeneratorResolve,
            TNode::from_t_node_context(context),
            generator,
            value,
            self.false_constant(),
        );
        self.tail_call_builtin_with_arg::<JSAsyncGeneratorObject>(
            builtin::AsyncGeneratorResumeNext,
            TNode::from_t_node_context(context),
            generator,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorYieldWithAwaitResolveClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorYieldWithAwaitResolveClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorYieldWithAwaitResolveClosure".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            682,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorYieldWithAwaitResolveClosure);
        assembler.generate_async_generator_yield_with_await_resolve_closure_impl();
    }
}

impl AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_49,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorYieldWithAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorYieldWithAwaitResolveClosureAssembler) {
        AsyncGeneratorYieldWithAwaitResolveClosureAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorReturnAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorReturnAssembler {
    pub unsafe fn generate_async_generator_return_impl(&self) {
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
        let generator = self.parameter::<JSAsyncGeneratorObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_38::Generator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1933_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_38::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1746_VALUE.p() }),
        );
        let req = cast!(
            self,
            self.load_first_async_generator_request_from_queue(TNode::from_t_node_js_async_generator_object(generator)),
            HeapObject,
            AsyncGeneratorRequest
        );
        let state = self.load_generator_state(TNode::from_t_node_js_async_generator_object(generator));
        let make_closures =
            GenerateAsyncGeneratorReturnImplClosure { this_: self.p(), generator: generator.p(), state: state.p() };
        self.set_generator_awaiting(TNode::from_t_node_js_async_generator_object(generator));
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_38::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_506_VALUE.p() }),
        );
        let outer_promise = self.load_promise_from_async_generator_request(req);
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            await_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            closed_await_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    await_exception,
                    var_exception
                )
            );
            let a = TNode::<JSGeneratorObject>::from_t_node_js_async_generator_object(generator);
            rt::object!(
                function_13,
                t = function_13::construct_2::<GenerateAsyncGeneratorReturnImplClosure>(make_closures)
            );
            self.await_fn(context, a, value, outer_promise, t, AwaitBehavior::Normal);
        }
        self.goto(done);
        self.bind(await_exception);
        self.goto_if(TNode::from_t_node(self.is_generator_state_closed(state)), closed_await_exception, GotoHint::None);
        // Tail call to AsyncGeneratorResumeNext
        self.async_generator_await_resume(context, generator, var_exception.value(), ResumeMode::Throw);
        self.bind(closed_await_exception);
        // Tail call to AsyncGeneratorResumeNext
        self.async_generator_return_closed_reject(context, generator, var_exception.value());
        self.bind(done);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturn(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorReturnAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorReturn".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            698,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorReturn);
        assembler.generate_async_generator_return_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateAsyncGeneratorReturnImplClosure {
    pub this_: Ptr<AsyncGeneratorReturnAssembler>,
    pub generator: Ptr<TNode<JSAsyncGeneratorObject>>,
    pub state: Ptr<TNode<Smi>>,
}

impl GenerateAsyncGeneratorReturnImplClosure {
    #[inline]
    pub unsafe fn call(&self, native_context: TNode<NativeContext>) -> pair<TNode<JSFunction>, TNode<JSFunction>> {
        let await_context = self
            .this_
            .allocate_await_context(native_context, TNode::from_t_node_js_async_generator_object(*self.generator));
        rt::object!(
            TypedCodeAssemblerVariable<JSFunction>,
            var_on_resolve = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
            >(self.this_.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSFunction>,
            var_on_reject = TypedCodeAssemblerVariable::<JSFunction>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_FUNCTION as u8 },
            >(self.this_.base_code_assembler.p())
        );
        rt::object!(
            closed =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_closed =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.branch_integral_t(
            TNode::from_t_node(self.this_.is_generator_state_closed(*self.state)),
            closed,
            not_closed,
            BranchHint::None,
        );
        self.this_.bind(closed);
        var_on_resolve.assign(self.this_.allocate_root_function_with_context_root_index(
            RootIndex::AsyncGeneratorReturnClosedResolveClosureSharedFun,
            await_context,
            optional_3::from_value_2(native_context),
        ));
        var_on_reject.assign(self.this_.allocate_root_function_with_context_root_index(
            RootIndex::AsyncGeneratorReturnClosedRejectClosureSharedFun,
            await_context,
            optional_3::from_value_2(native_context),
        ));
        self.this_.goto(done);
        self.this_.bind(not_closed);
        var_on_resolve.assign(self.this_.allocate_root_function_with_context_root_index(
            RootIndex::AsyncGeneratorReturnResolveClosureSharedFun,
            await_context,
            optional_3::from_value_2(native_context),
        ));
        var_on_reject.assign(self.this_.allocate_root_function_with_context_root_index(
            RootIndex::AsyncGeneratorAwaitRejectClosureSharedFun,
            await_context,
            optional_3::from_value_2(native_context),
        ));
        self.this_.goto(done);
        self.this_.bind(done);
        make_pair::<TNode<JSFunction>, TNode<JSFunction>, _, _, _, _>(var_on_resolve.value(), var_on_reject.value())
    }
}

impl AsyncGeneratorReturnAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_38,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorReturnAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnAssembler) { AsyncGeneratorReturnAssembler::destroy(&*this) }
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

rt::derives!(AsyncGeneratorReturnResolveClosureAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorReturnResolveClosureAssembler {
    pub unsafe fn generate_async_generator_return_resolve_closure_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2020_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2060_VALUE.p() }),
        );
        self.async_generator_await_resume_closure(context, TNode::from_t_node_js_any(value), ResumeMode::Return);
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnResolveClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        rt::object!(assembler = AsyncGeneratorReturnResolveClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorReturnResolveClosure".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            793,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorReturnResolveClosure);
        assembler.generate_async_generator_return_resolve_closure_impl();
    }
}

impl AsyncGeneratorReturnResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_48,
        loc: SourceLocation,
    ) -> TNode<T> {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Resume the generator with "return" resume_mode, and finally perform
        // AsyncGeneratorResumeNext. Per
        // https://tc39.es/proposal-async-iteration/#sec-asyncgeneratoryield step 8.e
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorReturnResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnResolveClosureAssembler) {
        AsyncGeneratorReturnResolveClosureAssembler::destroy(&*this)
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

rt::derives!(AsyncGeneratorReturnClosedResolveClosureAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorReturnClosedResolveClosureAssembler {
    pub unsafe fn generate_async_generator_return_closed_resolve_closure_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1052_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2075_VALUE.p() }),
        );
        let generator = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::EXTENSION_INDEX as i32),
            Object,
            JSAsyncGeneratorObject
        );
        self.set_generator_not_awaiting(TNode::from_t_node_js_async_generator_object(generator));
        // https://tc39.es/proposal-async-iteration/
        //    #async-generator-resume-next-return-processor-fulfilled step 2:
        //  Return ! AsyncGeneratorResolve(_F_.[[Generator]], _value_, *true*).
        self.call_builtin_with_3_args::<Object, JSAsyncGeneratorObject, JSAny, ReadOnly<True>>(
            builtin::AsyncGeneratorResolve,
            TNode::from_t_node_context(context),
            generator,
            value,
            self.true_constant(),
        );
        self.tail_call_builtin_with_arg::<JSAsyncGeneratorObject>(
            builtin::AsyncGeneratorResumeNext,
            TNode::from_t_node_context(context),
            generator,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnClosedResolveClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform async_generator_resolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        rt::object!(assembler = AsyncGeneratorReturnClosedResolveClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorReturnClosedResolveClosure".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            803,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorReturnClosedResolveClosure);
        assembler.generate_async_generator_return_closed_resolve_closure_impl();
    }
}

impl AsyncGeneratorReturnClosedResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform async_generator_resolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_47,
        loc: SourceLocation,
    ) -> TNode<T> {
        // On-resolve closure for Await in AsyncGeneratorReturn
        // Perform async_generator_resolve({awaited_value}, true) and finally perform
        // AsyncGeneratorResumeNext.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorReturnClosedResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnClosedResolveClosureAssembler) {
        AsyncGeneratorReturnClosedResolveClosureAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncGeneratorReturnClosedRejectClosureAssembler {
    pub base: AsyncGeneratorBuiltinsAssembler,
}

rt::derives!(AsyncGeneratorReturnClosedRejectClosureAssembler, base: AsyncGeneratorBuiltinsAssembler);

impl AsyncGeneratorReturnClosedRejectClosureAssembler {
    pub unsafe fn generate_async_generator_return_closed_reject_closure_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1112_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_16_VALUE.p() }),
        );
        let generator = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::EXTENSION_INDEX as i32),
            Object,
            JSAsyncGeneratorObject
        );
        self.async_generator_return_closed_reject(context, generator, TNode::from_t_node_js_any(value));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncGeneratorBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncGeneratorReturnClosedRejectClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncGeneratorReturnClosedRejectClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncGeneratorReturnClosedRejectClosure".p(),
            c"../../src/builtins/builtins-async-generator-gen.cc".p(),
            821,
        );
        assembler.emit_builtin_prolog(builtin::AsyncGeneratorReturnClosedRejectClosure);
        assembler.generate_async_generator_return_closed_reject_closure_impl();
    }
}

impl AsyncGeneratorReturnClosedRejectClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncGeneratorBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_46,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncGeneratorReturnClosedRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncGeneratorReturnClosedRejectClosureAssembler) {
        AsyncGeneratorReturnClosedRejectClosureAssembler::destroy(&*this)
    }
}
