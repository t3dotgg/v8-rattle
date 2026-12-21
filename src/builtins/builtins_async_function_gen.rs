// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-function-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1109_VALUE, SOURCE_LOCATION_IMPL_116_VALUE, SOURCE_LOCATION_IMPL_1173_VALUE,
    SOURCE_LOCATION_IMPL_1210_VALUE, SOURCE_LOCATION_IMPL_1363_VALUE, SOURCE_LOCATION_IMPL_1547_VALUE,
    SOURCE_LOCATION_IMPL_159_VALUE, SOURCE_LOCATION_IMPL_1827_VALUE, SOURCE_LOCATION_IMPL_1829_VALUE,
    SOURCE_LOCATION_IMPL_196_VALUE, SOURCE_LOCATION_IMPL_207_VALUE, SOURCE_LOCATION_IMPL_217_VALUE,
    SOURCE_LOCATION_IMPL_280_VALUE, SOURCE_LOCATION_IMPL_315_VALUE, SOURCE_LOCATION_IMPL_702_VALUE,
    SOURCE_LOCATION_IMPL_738_VALUE, SOURCE_LOCATION_IMPL_770_VALUE, SOURCE_LOCATION_IMPL_941_VALUE,
};
use crate::src::codegen::code_stub_assembler::AllocationFlag;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_24, ArrayIncludesHoleyDoublesDescriptorParameterIndices_25,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_26, ArrayIncludesHoleyDoublesDescriptorParameterIndices_36,
    AsyncFunctionStackParameterDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf, MachineTypeOfSmi,
    MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint32T,
};
use crate::src::common::globals::{GotoHint, TAGGED_SIZE_LOG2};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::AsyncResumeTaskKind;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::False;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, Union4};
use crate::src::roots::roots::RootIndex;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

rt::derives!(AsyncFunctionBuiltinsAssembler, base: AsyncBuiltinsAssembler);

impl AsyncFunctionBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { AsyncBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { AsyncBuiltinsAssembler::construct(self, state); }

    pub unsafe fn async_function_await_resume_closure(
        &self,
        context: TNode<Context>,
        sent_value: TNode<Object>,
        resume_mode: ResumeMode,
    ) {
        rt::dcheck!(matches!(resume_mode, ResumeMode::Next | ResumeMode::Throw));
        let async_function_object = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::EXTENSION_INDEX as i32),
            Object,
            JSAsyncFunctionObject
        );
        // Inline version of GeneratorPrototypeNext / GeneratorPrototypeReturn with
        // unnecessary runtime checks removed.

        // Ensure that the {async_function_object} is neither closed nor running.
        // Remember the {resume_mode} for the {async_function_object}.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            self.smi_constant_resume_mode(resume_mode),
        );
        // Resume the {receiver} using our trampoline.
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
            self.call_builtin_with_2_args::<Object, Object, JSAsyncFunctionObject>(
                builtin::ResumeGeneratorTrampoline,
                TNode::from_t_node_context(context),
                sent_value,
                async_function_object,
            );
            self.goto(done);
        }
        self.bind(if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        self.set_pending_message(TNode::from_t_node_the_hole_read_only(self.the_hole_constant()));
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSGeneratorObject, continuation) as i32,
            self.smi_constant_i32(JSGeneratorObject::GENERATOR_CLOSED),
        );
        self.call_builtin_with_2_args::<Object, JSAsyncFunctionObject, Object>(
            builtin::AsyncFunctionReject,
            TNode::from_t_node_context(context),
            async_function_object,
            var_exception.value(),
        );
        self.goto(done);
        self.bind(done);
        // The resulting Promise is a throwaway, so it doesn't matter what it
        // resolves to. What is important is that we don't end up keeping the
        // whole chain of intermediate Promises alive by returning the return value
        // of resume_generator, as that would create a memory leak.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionEnterAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionEnterAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionEnterAssembler {
    pub unsafe fn generate_async_function_enter_impl(&self) {
        let closure = self.parameter::<JSFunction>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_24::Closure,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_217_VALUE.p() }),
        );
        let receiver = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_24::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1547_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_24::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_116_VALUE.p() }),
        );
        // Compute the number of registers and parameters.
        let shared = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            TNode::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        let formal_parameter_count = self.change_int32_to_int_ptr(TNode::from_t_node_uint16_t(
            self.base_torque_generated_exported_macros_assembler
                .LoadSharedFunctionInfoFormalParameterCountWithoutReceiver(shared),
        ));
        let bytecode_array = self.load_shared_function_info_bytecode_array(shared);
        let frame_size =
            self.change_int32_to_int_ptr(TNode::from_t_node_uint32_t(self.load_object_field_as_2::<Uint32T>(
                TNode::from_t_node_bytecode_array(bytecode_array),
                offset_of!(BytecodeArray, frame_size) as i32,
            )));
        let parameters_and_register_length = self.signed_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_add(
            self.word_sar(frame_size, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(TAGGED_SIZE_LOG2 as isize))),
            formal_parameter_count,
        )));
        // Allocate and initialize the register file.
        let parameters_and_registers = self.allocate_fixed_array_int_ptr_t(
            ElementsKind::HOLEY_ELEMENTS,
            parameters_and_register_length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
            ElementsKind::HOLEY_ELEMENTS,
            parameters_and_registers,
            self.int_ptr_constant(0),
            parameters_and_register_length,
            RootIndex::UndefinedValue,
        );
        // Allocate and initialize the promise.
        let promise = self.base_torque_generated_exported_macros_assembler.NewJSPromise_2(context);
        // Allocate and initialize the async function object.
        let native_context = self.load_native_context(context);
        let async_function_object_map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        let async_function_object =
            self.unchecked_cast_t_node::<JSAsyncFunctionObject, HeapObject>(self.allocate_in_new_space_i32(
                size_of::<JSAsyncFunctionObject>() as i32,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ));
        self.store_map_no_write_barrier_map(
            TNode::from_t_node_js_async_function_object(async_function_object),
            async_function_object_map,
        );
        self.store_object_field_root(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.store_object_field_root(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.store_object_field_no_write_barrier_i32::<JSFunction, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.function) as i32,
            closure,
        );
        self.store_object_field_no_write_barrier_i32::<Context, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.context) as i32,
            context,
        );
        self.store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.receiver) as i32,
            receiver,
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.input_or_debug_pos) as i32,
            self.smi_constant_i32(0),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.resume_mode) as i32,
            self.smi_constant_resume_mode(ResumeMode::Next),
        );
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.continuation) as i32,
            self.smi_constant_i32(JSGeneratorObject::GENERATOR_EXECUTING),
        );
        self.store_object_field_no_write_barrier_i32::<FixedArrayBase, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.parameters_and_registers) as i32,
            parameters_and_registers,
        );
        self.store_object_field_no_write_barrier_i32::<JSPromise, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
            promise,
        );
        // Initialize closure fields to undefined. They will be lazily allocated
        // on first await. This saves memory for async functions that never suspend
        // (e.g., conditional awaits, early returns).
        self.store_object_field_root(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
            RootIndex::UndefinedValue,
        );
        self.store_object_field_root(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
            RootIndex::UndefinedValue,
        );
        self.return_(TNode::from_t_node_js_async_function_object(async_function_object));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionEnter(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncFunctionEnterAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionEnter".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            112,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionEnter);
        assembler.generate_async_function_enter_impl();
    }
}

impl AsyncFunctionEnterAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_24,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionEnterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionEnterAssembler) { AsyncFunctionEnterAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionRejectAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionRejectAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionRejectAssembler {
    pub unsafe fn generate_async_function_reject_impl(&self) {
        let async_function_object = self.parameter::<JSAsyncFunctionObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_25::AsyncFunctionObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_315_VALUE.p() }),
        );
        let reason = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_25::Reason,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_159_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_25::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_207_VALUE.p() }),
        );
        let promise = self.load_object_field_as::<JSPromise, MachineTypeOf_2<JSPromise>>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
        );
        // Reject the {promise} for the given {reason}, disabling the
        // additional debug event for the rejection since a debug event
        // already happend for the exception that got us here.
        self.call_builtin_with_3_args::<Object, JSPromise, Object, ReadOnly<False>>(
            builtin::RejectPromise,
            TNode::from_t_node_context(context),
            promise,
            reason,
            self.false_constant(),
        );
        self.return_(TNode::from_t_node_js_promise(promise));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionReject(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncFunctionRejectAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionReject".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            193,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionReject);
        assembler.generate_async_function_reject_impl();
    }
}

impl AsyncFunctionRejectAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_25,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionRejectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionRejectAssembler) { AsyncFunctionRejectAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionResolveAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionResolveAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionResolveAssembler {
    pub unsafe fn generate_async_function_resolve_impl(&self) {
        let async_function_object = self.parameter::<JSAsyncFunctionObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_26::AsyncFunctionObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1109_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_26::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_196_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_26::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1363_VALUE.p() }),
        );
        let promise = self.load_object_field_as::<JSPromise, MachineTypeOf_2<JSPromise>>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
        );
        self.call_builtin_with_2_args::<Object, JSPromise, Object>(
            builtin::ResolvePromise,
            TNode::from_t_node_context(context),
            promise,
            value,
        );
        self.return_(TNode::from_t_node_js_promise(promise));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionResolve(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncFunctionResolveAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionResolve".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            210,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionResolve);
        assembler.generate_async_function_resolve_impl();
    }
}

impl AsyncFunctionResolveAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_26,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionResolveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionResolveAssembler) { AsyncFunctionResolveAssembler::destroy(&*this) }
}

/// async_function_reject and async_function_resolve are both required to return
/// the promise instead of the result of reject_promise or resolve_promise
/// respectively from a lazy deoptimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionLazyDeoptContinuationAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionLazyDeoptContinuationAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionLazyDeoptContinuationAssembler {
    pub unsafe fn generate_async_function_lazy_deopt_continuation_impl(&self) {
        let promise = self.parameter(
            AsyncFunctionStackParameterDescriptorParameterIndices::Promise,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_702_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_promise(promise));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // async_function_reject and async_function_resolve are both required to return
        // the promise instead of the result of reject_promise or resolve_promise
        // respectively from a lazy deoptimization.
        rt::object!(assembler = AsyncFunctionLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            226,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionLazyDeoptContinuation);
        assembler.generate_async_function_lazy_deopt_continuation_impl();
    }
}

impl AsyncFunctionLazyDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
        // async_function_reject and async_function_resolve are both required to return
        // the promise instead of the result of reject_promise or resolve_promise
        // respectively from a lazy deoptimization.
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: AsyncFunctionStackParameterDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSPromise> {
        // async_function_reject and async_function_resolve are both required to return
        // the promise instead of the result of reject_promise or resolve_promise
        // respectively from a lazy deoptimization.
        CodeAssembler::parameter::<JSPromise>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionLazyDeoptContinuationAssembler) {
        AsyncFunctionLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitRejectClosureAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionAwaitRejectClosureAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionAwaitRejectClosureAssembler {
    pub unsafe fn generate_async_function_await_reject_closure_impl(&self) {
        let sent_error = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42::SentError,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_941_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1210_VALUE.p() }),
        );
        self.async_function_await_resume_closure(context, sent_error, ResumeMode::Throw);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitRejectClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncFunctionAwaitRejectClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionAwaitRejectClosure".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            231,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionAwaitRejectClosure);
        assembler.generate_async_function_await_reject_closure_impl();
    }
}

impl AsyncFunctionAwaitRejectClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionAwaitRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitRejectClosureAssembler) {
        AsyncFunctionAwaitRejectClosureAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitResolveClosureAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionAwaitResolveClosureAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionAwaitResolveClosureAssembler {
    pub unsafe fn generate_async_function_await_resolve_closure_impl(&self) {
        let sent_value = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43::SentValue,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_280_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1173_VALUE.p() }),
        );
        self.async_function_await_resume_closure(context, sent_value, ResumeMode::Next);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitResolveClosure(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AsyncFunctionAwaitResolveClosureAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionAwaitResolveClosure".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            241,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionAwaitResolveClosure);
        assembler.generate_async_function_await_resolve_closure_impl();
    }
}

impl AsyncFunctionAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitResolveClosureAssembler) {
        AsyncFunctionAwaitResolveClosureAssembler::destroy(&*this)
    }
}

impl AsyncFunctionBuiltinsAssembler {
    /// ES#abstract-ops-async-function-await
    /// async_function_await ( value )
    /// Shared logic for the core of await. The parser desugars
    ///   await value
    /// into
    ///   yield async_function_await{Caught,Uncaught}(.generator_object, value)
    /// The 'value' parameter is the value; the .generator_object stands in
    /// for the asyncContext.
    pub unsafe fn async_function_await(&self) {
        let async_function_object = self.parameter::<JSAsyncFunctionObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_36::AsyncFunctionObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1829_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_36::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_770_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_36::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_738_VALUE.p() }),
        );
        let outer_promise = self.load_object_field_as::<JSPromise, MachineTypeOf_2<JSPromise>>(
            TNode::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
        );
        // Fast paths without closures, for when no promise hooks and no debug support
        // are active. The microtask loop resumes the function itself then.
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_not_promise =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_not_fulfilled =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            resume_later =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_sent_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(TNode::<Object>::from_t_node_js_any(value), self.base_code_assembler.p())
        );
        self.goto_if(TNode::from_t_node(self.needs_any_promise_hooks()), slow_path, GotoHint::None);
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(value))),
            resume_later,
            GotoHint::None,
        );
        let value_obj = cast!(self, value, JSAny, HeapObject);
        let value_map = self.load_map(value_obj);
        let native_context = self.load_native_context(context);
        // Checking for the initial map of the promises of this native context
        // (rather than just the instance type) guarantees:
        //   - no custom "constructor" property on the instance, and
        //   - the promise was created in the current native context (initial
        //     maps are per-context), so microtasks enqueue on the right queue.
        let promise_fun = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::PROMISE_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let initial_promise_map = cast!(self, self.load_js_function_prototype_or_initial_map(promise_fun), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(value_map),
                TNode::from_t_node_map(initial_promise_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1827_VALUE.p() }),
            )),
            if_not_promise,
            GotoHint::None,
        );
        // Species protector must be intact.  Together with the initial map check
        // above this ensures the "constructor" lookup resolves to %Promise%, so
        // promise_resolve(Promise, value) returns value unchanged.
        // TODO(jgruber): fold the species-protector bit into PromiseHookFlags()
        // so both checks can be combined into a single load.
        self.goto_if(TNode::from_t_node(self.is_promise_species_protector_cell_invalid()), slow_path, GotoHint::None);
        let js_promise = cast!(self, value_obj, HeapObject, JSPromise);
        let promise_flags = self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_set_smi(promise_flags, PromiseState::Fulfilled as i32)),
            if_not_fulfilled,
            GotoHint::None,
        );
        // The promise is fulfilled. Mark it as handled and take its value.
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
            self.smi_or(promise_flags, self.smi_constant_i32(<BitField<bool, 3, 1>>::MASK_BOOL as i32)),
        );
        var_sent_value.assign(self.load_object_field(
            TNode::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, reactions_or_result) as i32,
        ));
        self.goto(resume_later);
        self.bind(if_not_fulfilled);
        // The function itself is the handler of the reaction, so that neither
        // closures nor a context for them are needed.
        self.base_torque_generated_exported_macros_assembler.PerformPromiseThenImpl(
            context,
            js_promise,
            TNode::from_t_node_js_async_function_object(async_function_object),
            TNode::from_t_node_js_async_function_object(async_function_object),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
        );
        self.return_(TNode::from_t_node_js_promise(outer_promise));
        self.bind(if_not_promise);
        // A value without "then" counts as the value of a fulfilled promise, unless
        // it is a promise itself.
        self.goto_if_not(TNode::from_t_node(self.is_js_receiver_map(value_map)), resume_later, GotoHint::None);
        self.goto_if(TNode::from_t_node(self.is_js_promise_map(value_map)), slow_path, GotoHint::None);
        self.branch_if_may_have_interesting_properties(
            cast!(self, value_obj, HeapObject, JSReceiver),
            value_map,
            slow_path,
            resume_later,
        );
        self.bind(resume_later);
        self.enqueue_async_resume_task(
            self.load_native_context(context),
            TNode::from_t_node_js_async_function_object(async_function_object),
            var_sent_value.value(),
            AsyncResumeTaskKind::AsyncFunctionAwait as i32,
        );
        self.return_(TNode::from_t_node_js_promise(outer_promise));
        self.bind(slow_path);
        self.await_with_reusable_closures(context, async_function_object, value, outer_promise);
        // Return outer promise to avoid adding a load of the outer promise before
        // suspending in BytecodeGenerator.
        self.return_(TNode::from_t_node_js_promise(outer_promise));
    }
}

/// Called by the parser from the desugaring of 'await'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

rt::derives!(AsyncFunctionAwaitAssembler, base: AsyncFunctionBuiltinsAssembler);

impl AsyncFunctionAwaitAssembler {
    pub unsafe fn generate_async_function_await_impl(&self) { self.async_function_await(); }

    #[inline]
    pub unsafe fn destroy(&self) { AsyncFunctionBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwait(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Called by the parser from the desugaring of 'await'.
        rt::object!(assembler = AsyncFunctionAwaitAssembler::construct(state));
        state.set_initial_debug_information(
            c"AsyncFunctionAwait".p(),
            c"../../src/builtins/builtins-async-function-gen.cc".p(),
            345,
        );
        assembler.emit_builtin_prolog(builtin::AsyncFunctionAwait);
        assembler.generate_async_function_await_impl();
    }
}

impl AsyncFunctionAwaitAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        AsyncFunctionBuiltinsAssembler::construct(self, state);
        // Called by the parser from the desugaring of 'await'.
    }
}

impl rt::Destroy for AsyncFunctionAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitAssembler) { AsyncFunctionAwaitAssembler::destroy(&*this) }
}
