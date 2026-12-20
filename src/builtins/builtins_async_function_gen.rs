// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-function-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1037_VALUE, SOURCE_LOCATION_IMPL_1059_VALUE, SOURCE_LOCATION_IMPL_1275_VALUE,
    SOURCE_LOCATION_IMPL_1305_VALUE, SOURCE_LOCATION_IMPL_1348_VALUE, SOURCE_LOCATION_IMPL_1390_VALUE,
    SOURCE_LOCATION_IMPL_1748_VALUE, SOURCE_LOCATION_IMPL_1778_VALUE, SOURCE_LOCATION_IMPL_1908_VALUE,
    SOURCE_LOCATION_IMPL_1959_VALUE, SOURCE_LOCATION_IMPL_366_VALUE, SOURCE_LOCATION_IMPL_498_VALUE,
    SOURCE_LOCATION_IMPL_602_VALUE, SOURCE_LOCATION_IMPL_681_VALUE, SOURCE_LOCATION_IMPL_683_VALUE,
    SOURCE_LOCATION_IMPL_967_VALUE, SOURCE_LOCATION_IMPL_970_VALUE, SOURCE_LOCATION_IMPL_978_VALUE,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::bind_3;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_22, ArrayIncludesHoleyDoublesDescriptorParameterIndices_23,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_24, ArrayIncludesHoleyDoublesDescriptorParameterIndices_33,
    AsyncFunctionStackParameterDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Word32T, WordT,
};
use crate::src::common::globals::{GotoHint, TAGGED_SIZE_LOG2};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerCheckedNodeJSReceiver, CodeAssemblerLabel,
    CodeAssemblerLabelType, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{JSMessageObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::AsyncResumeTaskKind;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::False;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Union, Union4, UnionHeapObject};
use crate::src::roots::roots::RootIndex;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncFunctionBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AsyncBuiltinsAssembler::destroy(this as *mut AsyncBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::construct(this as *mut AsyncBuiltinsAssembler, state);
    }

    pub unsafe fn async_function_await_resume_closure(
        this: *mut Self,
        context: TNode<Context>,
        sent_value: TNode<Object>,
        resume_mode: ResumeMode,
    ) {
        let async_function_object = <CodeAssemblerCheckedNode<Object, true>>::to_js_async_function_object_t_node(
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
        // Inline version of GeneratorPrototypeNext / GeneratorPrototypeReturn with
        // unnecessary runtime checks removed.

        // Ensure that the {async_function_object} is neither closed nor running.
        // Remember the {resume_mode} for the {async_function_object}.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSGeneratorObject, resume_mode) as i32,
            CodeAssembler::smi_constant_resume_mode(&raw mut (*this).base.base.base.base_code_assembler, resume_mode),
        );
        // Resume the {receiver} using our trampoline.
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
            CodeAssembler::call_builtin::<Object, JSAsyncFunctionObject, Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::from_t_node_context(context),
                sent_value,
                async_function_object,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
        }
        bind_3!(this, if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        CodeStubAssembler::set_pending_message(
            &raw mut (*this).base.base.base,
            TNode::<Union<TheHole, JSMessageObject>>::from_t_node_the_hole_read_only(
                CodeStubAssembler::the_hole_constant(&raw mut (*this).base.base.base),
            ),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSGeneratorObject, continuation) as i32,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base_code_assembler,
                JSGeneratorObject::GENERATOR_CLOSED,
            ),
        );
        CodeAssembler::call_builtin::<JSAsyncFunctionObject, Object, Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::AsyncFunctionReject,
            TNode::<Object>::from_t_node_context(context),
            async_function_object,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, done);
        bind_3!(this, done);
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

impl AsyncFunctionEnterAssembler {
    pub unsafe fn generate_async_function_enter_impl(this: *mut Self) {
        let closure = Self::parameter::<JSFunction>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::Closure,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1037_VALUE.p() }),
        );
        let receiver = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1748_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_22::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_683_VALUE.p() }),
        );
        // Compute the number of registers and parameters.
        let shared = CodeStubAssembler::load_object_field_as_shared_function_info(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_function(closure),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        let formal_parameter_count = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint16_t(
                TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoFormalParameterCountWithoutReceiver(
                    &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                    shared,
                ),
            ),
        );
        let bytecode_array =
            CodeStubAssembler::load_shared_function_info_bytecode_array(&raw mut (*this).base.base.base.base, shared);
        let frame_size = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_object_field_as_uint32_t(
                &raw mut (*this).base.base.base.base,
                TNode::<HeapObject>::from_t_node_bytecode_array(bytecode_array),
                offset_of!(BytecodeArray, frame_size) as i32,
            )),
        );
        let parameters_and_register_length = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                CodeAssembler::word_sar(
                    &raw mut (*this).base.base.base.base.base_code_assembler,
                    frame_size,
                    TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base.base.base.base_code_assembler,
                        TAGGED_SIZE_LOG2 as isize,
                    )),
                ),
                formal_parameter_count,
            )),
        );
        // Allocate and initialize the register file.
        let parameters_and_registers = CodeStubAssembler::allocate_fixed_array_int_ptr_t(
            &raw mut (*this).base.base.base.base,
            ElementsKind::HOLEY_ELEMENTS,
            parameters_and_register_length,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
        );
        CodeStubAssembler::fill_fixed_array_with_value_fixed_array_base::<IntPtrT>(
            &raw mut (*this).base.base.base.base,
            ElementsKind::HOLEY_ELEMENTS,
            parameters_and_registers,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base.base.base_code_assembler, 0),
            parameters_and_register_length,
            RootIndex::UndefinedValue,
        );
        // Allocate and initialize the promise.
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise_2(
            &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
            context,
        );
        // Allocate and initialize the async function object.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base.base.base, context);
        let async_function_object_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let async_function_object = CodeAssembler::unchecked_cast_t_node::<HeapObject, JSAsyncFunctionObject>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            CodeStubAssembler::allocate_in_new_space_i32(
                &raw mut (*this).base.base.base.base,
                size_of::<JSAsyncFunctionObject>() as i32,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            async_function_object_map,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSFunction,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.function) as i32,
            closure,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Context,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.context) as i32,
            context,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.receiver) as i32,
            receiver,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.input_or_debug_pos) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base.base.base_code_assembler, 0),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.resume_mode) as i32,
            CodeAssembler::smi_constant_resume_mode(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                ResumeMode::Next,
            ),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.continuation) as i32,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base.base.base.base_code_assembler,
                JSGeneratorObject::GENERATOR_EXECUTING,
            ),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            FixedArrayBase,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.parameters_and_registers) as i32,
            parameters_and_registers,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            JSPromise,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
            promise,
        );
        // Initialize closure fields to undefined. They will be lazily allocated
        // on first await. This saves memory for async functions that never suspend
        // (e.g., conditional awaits, early returns).
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure) as i32,
            RootIndex::UndefinedValue,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure) as i32,
            RootIndex::UndefinedValue,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_async_function_object(async_function_object),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionEnter(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncFunctionEnterAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionEnter".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            112,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionEnter);
        AsyncFunctionEnterAssembler::generate_async_function_enter_impl(assembler);
    }
}

impl AsyncFunctionEnterAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_22,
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

impl rt::Destroy for AsyncFunctionEnterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionEnterAssembler) { AsyncFunctionEnterAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionRejectAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl AsyncFunctionRejectAssembler {
    pub unsafe fn generate_async_function_reject_impl(this: *mut Self) {
        let async_function_object = Self::parameter::<JSAsyncFunctionObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::AsyncFunctionObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1275_VALUE.p() }),
        );
        let reason = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::Reason,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_23::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_602_VALUE.p() }),
        );
        let promise = CodeStubAssembler::load_object_field_as_js_promise(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
        );
        // Reject the {promise} for the given {reason}, disabling the
        // additional debug event for the rejection since a debug event
        // already happend for the exception that got us here.
        CodeAssembler::call_builtin_t_node_object::<JSPromise, Object, ReadOnly<False>, Object>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::RejectPromise,
            TNode::<Object>::from_t_node_context(context),
            promise,
            reason,
            CodeStubAssembler::false_constant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_promise(promise),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionReject(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncFunctionRejectAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionReject".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionReject);
        AsyncFunctionRejectAssembler::generate_async_function_reject_impl(assembler);
    }
}

impl AsyncFunctionRejectAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_23,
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

impl rt::Destroy for AsyncFunctionRejectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionRejectAssembler) { AsyncFunctionRejectAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionResolveAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl AsyncFunctionResolveAssembler {
    pub unsafe fn generate_async_function_resolve_impl(this: *mut Self) {
        let async_function_object = Self::parameter::<JSAsyncFunctionObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_24::AsyncFunctionObject,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_978_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_24::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1059_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_24::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1908_VALUE.p() }),
        );
        let promise = CodeStubAssembler::load_object_field_as_js_promise(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
        );
        CodeAssembler::call_builtin::<JSPromise, Object, Object>(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            builtin::ResolvePromise,
            TNode::<Object>::from_t_node_context(context),
            promise,
            value,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_promise(promise),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionResolve(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncFunctionResolveAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionResolve".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            210,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionResolve,
        );
        AsyncFunctionResolveAssembler::generate_async_function_resolve_impl(assembler);
    }
}

impl AsyncFunctionResolveAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_24,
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

impl rt::Destroy for AsyncFunctionResolveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionResolveAssembler) { AsyncFunctionResolveAssembler::destroy(this) }
}

/// async_function_reject and async_function_resolve are both required to return
/// the promise instead of the result of reject_promise or resolve_promise
/// respectively from a lazy deoptimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionLazyDeoptContinuationAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl AsyncFunctionLazyDeoptContinuationAssembler {
    pub unsafe fn generate_async_function_lazy_deopt_continuation_impl(this: *mut Self) {
        let promise = Self::parameter(
            this,
            AsyncFunctionStackParameterDescriptorParameterIndices::Promise,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_970_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_promise(promise),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        // async_function_reject and async_function_resolve are both required to return
        // the promise instead of the result of reject_promise or resolve_promise
        // respectively from a lazy deoptimization.
        rt::object!(assembler = AsyncFunctionLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            226,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionLazyDeoptContinuation,
        );
        AsyncFunctionLazyDeoptContinuationAssembler::generate_async_function_lazy_deopt_continuation_impl(assembler);
    }
}

impl AsyncFunctionLazyDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
        // async_function_reject and async_function_resolve are both required to return
        // the promise instead of the result of reject_promise or resolve_promise
        // respectively from a lazy deoptimization.
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: AsyncFunctionStackParameterDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSPromise> {
        // async_function_reject and async_function_resolve are both required to return
        // the promise instead of the result of reject_promise or resolve_promise
        // respectively from a lazy deoptimization.
        CodeAssembler::parameter_js_promise(&raw mut (*this).base.base.base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AsyncFunctionLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionLazyDeoptContinuationAssembler) {
        AsyncFunctionLazyDeoptContinuationAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitRejectClosureAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl AsyncFunctionAwaitRejectClosureAssembler {
    pub unsafe fn generate_async_function_await_reject_closure_impl(this: *mut Self) {
        let sent_error = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42::SentError,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_498_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1305_VALUE.p() }),
        );
        AsyncFunctionBuiltinsAssembler::async_function_await_resume_closure(
            this as *mut AsyncFunctionBuiltinsAssembler,
            context,
            sent_error,
            ResumeMode::Throw,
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
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitRejectClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncFunctionAwaitRejectClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionAwaitRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            231,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionAwaitRejectClosure,
        );
        AsyncFunctionAwaitRejectClosureAssembler::generate_async_function_await_reject_closure_impl(assembler);
    }
}

impl AsyncFunctionAwaitRejectClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_42,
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

impl rt::Destroy for AsyncFunctionAwaitRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitRejectClosureAssembler) {
        AsyncFunctionAwaitRejectClosureAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitResolveClosureAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl AsyncFunctionAwaitResolveClosureAssembler {
    pub unsafe fn generate_async_function_await_resolve_closure_impl(this: *mut Self) {
        let sent_value = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43::SentValue,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1959_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1390_VALUE.p() }),
        );
        AsyncFunctionBuiltinsAssembler::async_function_await_resume_closure(
            this as *mut AsyncFunctionBuiltinsAssembler,
            context,
            sent_value,
            ResumeMode::Next,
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
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitResolveClosure(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AsyncFunctionAwaitResolveClosureAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            241,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionAwaitResolveClosure,
        );
        AsyncFunctionAwaitResolveClosureAssembler::generate_async_function_await_resolve_closure_impl(assembler);
    }
}

impl AsyncFunctionAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_43,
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

impl rt::Destroy for AsyncFunctionAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitResolveClosureAssembler) {
        AsyncFunctionAwaitResolveClosureAssembler::destroy(this)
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
    pub unsafe fn async_function_await(this: *mut Self) {
        let async_function_object = CodeAssembler::parameter_js_async_function_object(
            &raw mut (*this).base.base.base.base_code_assembler,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_33::AsyncFunctionObject as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1778_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base.base.base_code_assembler,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_33::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_681_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base.base.base_code_assembler,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_33::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_967_VALUE.p() }),
        );
        let outer_promise = CodeStubAssembler::load_object_field_as_js_promise(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_async_function_object(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise) as i32,
        );
        // Fast path: if value is an already-fulfilled JSPromise with intact species
        // protector and no hooks/debug active, skip closures entirely and enqueue
        // an AsyncResumeTask directly.  This eliminates the AwaitContext, closure
        // allocation, PromiseFulfillReactionJobTask allocation, and the indirect
        // closure dispatch (AsyncFunctionAwaitResolveClosure).
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Must be a heap object.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::from_t_node_js_any(value),
            )),
            slow_path,
            GotoHint::None,
        );
        let value_obj =
            <CodeAssemblerCheckedNode<JSAny, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<JSAny>(
                &raw mut (*this).base.base.base.base_code_assembler,
                value,
                rt::EMPTY.as_ptr(),
            ));
        // No hooks or debug support active.
        // TODO(jgruber): fold the species-protector bit into PromiseHookFlags()
        // so both checks can be combined into a single load.
        let promise_hook_flags = CodeStubAssembler::promise_hook_flags(&raw mut (*this).base.base.base);
        CodeAssembler::goto_if(&raw mut (*this).base.base.base.base_code_assembler, TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_isolate_promise_hook_enabled_or_debug_is_active_or_has_async_event_delegate_with_flags(&raw mut (*this).base.base.base, promise_hook_flags)), slow_path, GotoHint::None);
        // value must be a JSPromise on the canonical initial map for this
        // native context.  Checking the initial map (rather than just the
        // instance type) guarantees:
        //   - no custom "constructor" property on the instance, and
        //   - the promise was created in the current native context (initial
        //     maps are per-context), so microtasks enqueue on the right queue.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base.base, context);
        let value_map = CodeStubAssembler::load_map(&raw mut (*this).base.base.base, value_obj);
        let promise_fun =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::PROMISE_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_promise_map = CodeAssemblerCheckedNodeJSReceiver::to_map_t_node(&mut CodeAssembler::cast_t_node::<
            Union4<JSReceiver, Map, Tuple2, TheHole>,
        >(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(&raw mut (*this).base.base.base, promise_fun),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_map(value_map),
                TNode::<UnionHeapObject>::from_t_node_map(initial_promise_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1348_VALUE.p() }),
            )),
            slow_path,
            GotoHint::None,
        );
        let js_promise =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_promise_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base.base.base_code_assembler,
                value_obj,
                rt::EMPTY.as_ptr(),
            ));
        // Promise must be fulfilled.
        let promise_flags = CodeStubAssembler::load_object_field_as_smi(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_smi(
                &raw mut (*this).base.base.base,
                promise_flags,
                PromiseState::Fulfilled as i32,
            )),
            slow_path,
            GotoHint::None,
        );
        // Species protector must be intact.  Together with the initial map check
        // above this ensures the "constructor" lookup resolves to %Promise%, so
        // promise_resolve(Promise, value) returns value unchanged.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_promise_species_protector_cell_invalid(
                &raw mut (*this).base.base.base,
            )),
            slow_path,
            GotoHint::None,
        );
        // Mark the promise as handled.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, flags) as i32,
            CodeStubAssembler::smi_or(
                &raw mut (*this).base.base.base,
                promise_flags,
                CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    <BitField<bool, 3, 1>>::MASK_BOOL as i32,
                ),
            ),
        );
        // Extract the fulfilled value.
        let fulfilled_value = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::from_t_node_js_promise(js_promise),
            offset_of!(JSPromise, reactions_or_result) as i32,
        );
        AsyncBuiltinsAssembler::enqueue_async_resume_task(
            this as *mut AsyncBuiltinsAssembler,
            native_context,
            TNode::<JSGeneratorObject>::from_t_node_js_async_function_object(async_function_object),
            fulfilled_value,
            AsyncResumeTaskKind::AsyncFunctionAwait as i32,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_promise(outer_promise),
        );
        bind_3!(this, slow_path);
        AsyncBuiltinsAssembler::await_with_reusable_closures(
            this as *mut AsyncBuiltinsAssembler,
            context,
            async_function_object,
            value,
            outer_promise,
        );
        // Return outer promise to avoid adding a load of the outer promise before
        // suspending in BytecodeGenerator.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_js_promise(outer_promise),
        );
    }
}

/// Called by the parser from the desugaring of 'await'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl AsyncFunctionAwaitAssembler {
    pub unsafe fn generate_async_function_await_impl(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::async_function_await(this as *mut AsyncFunctionBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::destroy(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwait(state: *mut CodeAssemblerState) {
        // Called by the parser from the desugaring of 'await'.
        rt::object!(assembler = AsyncFunctionAwaitAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AsyncFunctionAwait".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            341,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionAwait);
        AsyncFunctionAwaitAssembler::generate_async_function_await_impl(assembler);
    }
}

impl AsyncFunctionAwaitAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::construct(this as *mut AsyncFunctionBuiltinsAssembler, state);
        // Called by the parser from the desugaring of 'await'.
    }
}

impl rt::Destroy for AsyncFunctionAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitAssembler) { AsyncFunctionAwaitAssembler::destroy(this) }
}
