// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-async-function-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_promise::Promise;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField_bool_3_1;
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor,
    Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor,
    Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_07df3, __Cr_source_location___impl_value_16ff6,
    __Cr_source_location___impl_value_39135, __Cr_source_location___impl_value_3af85,
    __Cr_source_location___impl_value_47824, __Cr_source_location___impl_value_52996,
    __Cr_source_location___impl_value_742da, __Cr_source_location___impl_value_89990,
    __Cr_source_location___impl_value_8f9fc, __Cr_source_location___impl_value_930ff,
    __Cr_source_location___impl_value_96641, __Cr_source_location___impl_value_a873b,
    __Cr_source_location___impl_value_b3a76, __Cr_source_location___impl_value_b604d,
    __Cr_source_location___impl_value_b8054, __Cr_source_location___impl_value_b9e26,
    __Cr_source_location___impl_value_dd5b0, __Cr_source_location___impl_value_e44a0,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::interface_descriptors::{
    AsyncFunctionAwaitDescriptor, AsyncFunctionEnterDescriptor, AsyncFunctionEnterDescriptor_ParameterIndices,
    AsyncFunctionRejectDescriptor, AsyncFunctionRejectDescriptor_ParameterIndices, AsyncFunctionResolveDescriptor,
    AsyncFunctionResolveDescriptor_ParameterIndices, AsyncFunctionStackParameterDescriptor,
    AsyncFunctionStackParameterDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    BoolT, IntPtrT, IntegralT, PhiMachineRepresentationOf_Object, TNode, TNode_Union_TheHole_JSMessageObject, Uint16T,
    Uint32T, Word32T, WordT, internal_MachineRepresentationOf_01265, internal_value_39b55, internal_value_ba666,
};
use crate::src::common::globals::{goto_hint, kTaggedSizeLog2};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, ScopedExceptionHandler,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::HOLEY_ELEMENTS;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, JSGeneratorObject_ResumeMode};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::map::Map;
use crate::src::objects::microtask::AsyncResumeTask;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, Union_JSReceiver_Map_Tuple2_TheHole, Union_Smi_Object_aab6};
use crate::src::roots::roots::root_index;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionBuiltinsAssembler {
    pub base: AsyncBuiltinsAssembler,
}

impl AsyncFunctionBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AsyncBuiltinsAssembler::dtor(this as *mut AsyncBuiltinsAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncBuiltinsAssembler::ctor(this as *mut AsyncBuiltinsAssembler, state);
    }

    pub unsafe fn AsyncFunctionAwaitResumeClosure(
        this: *mut Self,
        context: TNode<Context>,
        sent_value: TNode<Object>,
        resume_mode: JSGeneratorObject_ResumeMode,
    ) {
        let async_function_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAsyncFunctionObject(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::EXTENSION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Inline version of GeneratorPrototypeNext / GeneratorPrototypeReturn with
        // unnecessary runtime checks removed.

        // Ensure that the {async_function_object} is neither closed nor running.
        // Remember the {resume_mode} for the {async_function_object}.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                resume_mode,
            ),
        );
        // Resume the {receiver} using our trampoline.
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_exception,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(if_exception);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, JSAsyncFunctionObject, Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode::<Object>::new_T::<Context>(context),
                sent_value,
                async_function_object,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        CodeStubAssembler::SetPendingMessage(
            &raw mut (*this).base.base.base,
            TNode_Union_TheHole_JSMessageObject::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorClosed,
            ),
        );
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAsyncFunctionObject, Object, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::AsyncFunctionReject,
            TNode::<Object>::new_T::<Context>(context),
            async_function_object,
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done);
        // The resulting Promise is a throwaway, so it doesn't matter what it
        // resolves to. What is important is that we don't end up keeping the
        // whole chain of intermediate Promises alive by returning the return value
        // of ResumeGenerator, as that would create a memory leak.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionEnterAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionEnterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionEnterAssembler) { AsyncFunctionEnterAssembler::dtor(this) }
}

impl AsyncFunctionEnterAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFunctionEnterImpl(this: *mut Self) {
        let closure = Self::Parameter_JSFunction(
            this,
            AsyncFunctionEnterDescriptor::kClosure,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a873b.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            AsyncFunctionEnterDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b604d.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncFunctionEnterDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3af85.p() }),
        );
        // Compute the number of registers and parameters.
        let shared = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSFunction>(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        let formal_parameter_count = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint16T>(
                TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoFormalParameterCountWithoutReceiver(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    shared,
                ),
            ),
        );
        let bytecode_array =
            CodeStubAssembler::LoadSharedFunctionInfoBytecodeArray(&raw mut (*this).base.base.base.base, shared);
        let frame_size = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadObjectField_Uint32T(
                &raw mut (*this).base.base.base.base,
                TNode::<HeapObject>::new_T::<BytecodeArray>(bytecode_array),
                offset_of!(BytecodeArray, frame_size_) as i32,
            )),
        );
        let parameters_and_register_length = CodeAssembler::Signed(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                CodeAssembler::WordSar_TNode_IntPtrT_TNode_IntegralT(
                    &raw mut (*this).base.base.base.base.base_CodeAssembler,
                    frame_size,
                    TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base.base.base_CodeAssembler,
                        kTaggedSizeLog2 as isize,
                    )),
                ),
                formal_parameter_count,
            )),
        );
        // Allocate and initialize the register file.
        let parameters_and_registers = CodeStubAssembler::AllocateFixedArray_IntPtrT(
            &raw mut (*this).base.base.base.base,
            HOLEY_ELEMENTS,
            parameters_and_register_length,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::FillFixedArrayWithValue_IntPtrT_TNode_FixedArrayBase(
            &raw mut (*this).base.base.base.base,
            HOLEY_ELEMENTS,
            parameters_and_registers,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base.base.base_CodeAssembler, 0),
            parameters_and_register_length,
            root_index::kUndefinedValue,
        );
        // Allocate and initialize the promise.
        let promise = TorqueGeneratedExportedMacrosAssembler::NewJSPromise(
            &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
        );
        // Allocate and initialize the async function object.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base.base.base, context);
        let async_function_object_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let async_function_object = CodeAssembler::UncheckedCast::<HeapObject, JSAsyncFunctionObject>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeStubAssembler::AllocateInNewSpace(
                &raw mut (*this).base.base.base.base,
                size_of::<JSAsyncFunctionObject>() as i32,
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            async_function_object_map,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSFunction, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.function_) as i32,
            closure,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Context, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.context_) as i32,
            context,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.receiver_) as i32,
            receiver,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.input_or_debug_pos_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.resume_mode_) as i32,
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                JSGeneratorObject::kNext,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorExecuting,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<FixedArrayBase, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.parameters_and_registers_) as i32,
            parameters_and_registers,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSPromise, { internal_value_39b55 }>(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
            promise,
        );
        // Initialize closure fields to undefined. They will be lazily allocated
        // on first await. This saves memory for async functions that never suspend
        // (e.g., conditional awaits, early returns).
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
            root_index::kUndefinedValue,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            root_index::kUndefinedValue,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAsyncFunctionObject>(async_function_object),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncFunctionEnterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: AsyncFunctionEnterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSFunction> {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AsyncFunctionEnterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionEnter(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncFunctionEnterAssembler);
        AsyncFunctionEnterAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionEnter".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            112,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionEnter);
        AsyncFunctionEnterAssembler::GenerateAsyncFunctionEnterImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionRejectAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionRejectAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionRejectAssembler) { AsyncFunctionRejectAssembler::dtor(this) }
}

impl AsyncFunctionRejectAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFunctionRejectImpl(this: *mut Self) {
        let async_function_object = Self::Parameter_JSAsyncFunctionObject(
            this,
            AsyncFunctionRejectDescriptor::kAsyncFunctionObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_07df3.p() }),
        );
        let reason = Self::Parameter_Object(
            this,
            AsyncFunctionRejectDescriptor::kReason,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e44a0.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncFunctionRejectDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89990.p() }),
        );
        let promise = CodeStubAssembler::LoadObjectField_JSPromise(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
        );
        // Reject the {promise} for the given {reason}, disabling the
        // additional debug event for the rejection since a debug event
        // already happend for the exception that got us here.
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSPromise, Object, ReadOnly<False>, Object>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode::<Object>::new_T::<Context>(context),
            promise,
            reason,
            CodeStubAssembler::FalseConstant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSPromise>(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncFunctionRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncFunctionObject(
        this: *mut Self,
        index: AsyncFunctionRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAsyncFunctionObject> {
        CodeAssembler::Parameter_JSAsyncFunctionObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AsyncFunctionRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionReject(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncFunctionRejectAssembler);
        AsyncFunctionRejectAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionReject".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionReject);
        AsyncFunctionRejectAssembler::GenerateAsyncFunctionRejectImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionResolveAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionResolveAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionResolveAssembler) { AsyncFunctionResolveAssembler::dtor(this) }
}

impl AsyncFunctionResolveAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFunctionResolveImpl(this: *mut Self) {
        let async_function_object = Self::Parameter_JSAsyncFunctionObject(
            this,
            AsyncFunctionResolveDescriptor::kAsyncFunctionObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_96641.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            AsyncFunctionResolveDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3a76.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            AsyncFunctionResolveDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b9e26.p() }),
        );
        let promise = CodeStubAssembler::LoadObjectField_JSPromise(
            &raw mut (*this).base.base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
        );
        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSPromise, Object, Object>(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::ResolvePromise,
            TNode::<Object>::new_T::<Context>(context),
            promise,
            value,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSPromise>(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncFunctionResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncFunctionObject(
        this: *mut Self,
        index: AsyncFunctionResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAsyncFunctionObject> {
        CodeAssembler::Parameter_JSAsyncFunctionObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            index,
            loc,
        )
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AsyncFunctionResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionResolve(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncFunctionResolveAssembler);
        AsyncFunctionResolveAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionResolve".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            210,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionResolve);
        AsyncFunctionResolveAssembler::GenerateAsyncFunctionResolveImpl(assembler);
    }
}

/// AsyncFunctionReject and AsyncFunctionResolve are both required to return
/// the promise instead of the result of RejectPromise or ResolvePromise
/// respectively from a lazy deoptimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionLazyDeoptContinuationAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionLazyDeoptContinuationAssembler) {
        AsyncFunctionLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl AsyncFunctionLazyDeoptContinuationAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
        // AsyncFunctionReject and AsyncFunctionResolve are both required to return
        // the promise instead of the result of RejectPromise or ResolvePromise
        // respectively from a lazy deoptimization.
    }

    pub unsafe fn GenerateAsyncFunctionLazyDeoptContinuationImpl(this: *mut Self) {
        let promise = Self::Parameter_JSPromise(
            this,
            AsyncFunctionStackParameterDescriptor::kPromise,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39135.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSPromise>(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSPromise(
        this: *mut Self,
        index: AsyncFunctionStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSPromise> {
        // AsyncFunctionReject and AsyncFunctionResolve are both required to return
        // the promise instead of the result of RejectPromise or ResolvePromise
        // respectively from a lazy deoptimization.
        CodeAssembler::Parameter_JSPromise(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        // AsyncFunctionReject and AsyncFunctionResolve are both required to return
        // the promise instead of the result of RejectPromise or ResolvePromise
        // respectively from a lazy deoptimization.
        rt::local!(assembler, AsyncFunctionLazyDeoptContinuationAssembler);
        AsyncFunctionLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            226,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionLazyDeoptContinuation,
        );
        AsyncFunctionLazyDeoptContinuationAssembler::GenerateAsyncFunctionLazyDeoptContinuationImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitRejectClosureAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionAwaitRejectClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitRejectClosureAssembler) {
        AsyncFunctionAwaitRejectClosureAssembler::dtor(this)
    }
}

impl AsyncFunctionAwaitRejectClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFunctionAwaitRejectClosureImpl(this: *mut Self) {
        let sentError = Self::Parameter_Object(
            this,
            Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor::kSentError,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_930ff.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47824.p() }),
        );
        AsyncFunctionBuiltinsAssembler::AsyncFunctionAwaitResumeClosure(
            this as *mut AsyncFunctionBuiltinsAssembler,
            context,
            sentError,
            JSGeneratorObject::kThrow,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitRejectClosure(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncFunctionAwaitRejectClosureAssembler);
        AsyncFunctionAwaitRejectClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionAwaitRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            231,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionAwaitRejectClosure,
        );
        AsyncFunctionAwaitRejectClosureAssembler::GenerateAsyncFunctionAwaitRejectClosureImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitResolveClosureAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionAwaitResolveClosureAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitResolveClosureAssembler) {
        AsyncFunctionAwaitResolveClosureAssembler::dtor(this)
    }
}

impl AsyncFunctionAwaitResolveClosureAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAsyncFunctionAwaitResolveClosureImpl(this: *mut Self) {
        let sentValue = Self::Parameter_Object(
            this,
            Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor::kSentValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b8054.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dd5b0.p() }),
        );
        AsyncFunctionBuiltinsAssembler::AsyncFunctionAwaitResumeClosure(
            this as *mut AsyncFunctionBuiltinsAssembler,
            context,
            sentValue,
            JSGeneratorObject::kNext,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitResolveClosure(state: *mut CodeAssemblerState) {
        rt::local!(assembler, AsyncFunctionAwaitResolveClosureAssembler);
        AsyncFunctionAwaitResolveClosureAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            241,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base.base,
            builtin::AsyncFunctionAwaitResolveClosure,
        );
        AsyncFunctionAwaitResolveClosureAssembler::GenerateAsyncFunctionAwaitResolveClosureImpl(assembler);
    }
}

impl AsyncFunctionBuiltinsAssembler {
    /// ES#abstract-ops-async-function-await
    /// AsyncFunctionAwait ( value )
    /// Shared logic for the core of await. The parser desugars
    ///   await value
    /// into
    ///   yield AsyncFunctionAwait{Caught,Uncaught}(.generator_object, value)
    /// The 'value' parameter is the value; the .generator_object stands in
    /// for the asyncContext.
    pub unsafe fn AsyncFunctionAwait_AsyncFunctionAwaitDescriptor(this: *mut Self) {
        let async_function_object = CodeAssembler::Parameter_JSAsyncFunctionObject(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            AsyncFunctionAwaitDescriptor::kAsyncFunctionObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f9fc.p() }),
        );
        let value = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            AsyncFunctionAwaitDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_16ff6.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            AsyncFunctionAwaitDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_742da.p() }),
        );
        let outer_promise = CodeStubAssembler::LoadObjectField_JSPromise(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
        );
        // Fast path: if value is an already-fulfilled JSPromise with intact species
        // protector and no hooks/debug active, skip closures entirely and enqueue
        // an AsyncResumeTask directly.  This eliminates the AwaitContext, closure
        // allocation, PromiseFulfillReactionJobTask allocation, and the indirect
        // closure dispatch (AsyncFunctionAwaitResolveClosure).
        rt::local!(slow_path, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            slow_path,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(slow_path);
        // Must be a heap object.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(value),
            )),
            slow_path,
            goto_hint::kNone,
        );
        let value_obj =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                value,
                rt::EMPTY.as_ptr(),
            ));
        // No hooks or debug support active.
        // TODO(jgruber): fold the species-protector bit into PromiseHookFlags()
        // so both checks can be combined into a single load.
        let promiseHookFlags = CodeStubAssembler::PromiseHookFlags(&raw mut (*this).base.base.base);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(
                CodeStubAssembler::IsIsolatePromiseHookEnabledOrDebugIsActiveOrHasAsyncEventDelegate_TNode_Uint32T(
                    &raw mut (*this).base.base.base,
                    promiseHookFlags,
                ),
            ),
            slow_path,
            goto_hint::kNone,
        );
        // value must be a JSPromise on the canonical initial map for this
        // native context.  Checking the initial map (rather than just the
        // instance type) guarantees:
        //   - no custom "constructor" property on the instance, and
        //   - the promise was created in the current native context (initial
        //     maps are per-context), so microtasks enqueue on the right queue.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base.base, context);
        let value_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base.base, value_obj);
        let promise_fun =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::PROMISE_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_promise_map = <CodeAssembler_CheckedNode<Union_JSReceiver_Map_Tuple2_TheHole, true>>::to_TNode_Map(
            &mut CodeAssembler::Cast_T::<Union_JSReceiver_Map_Tuple2_TheHole>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base.base, promise_fun),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(value_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(initial_promise_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52996.p() }),
            )),
            slow_path,
            goto_hint::kNone,
        );
        let js_promise = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSPromise(
            &mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                value_obj,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Promise must be fulfilled.
        let promise_flags = CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSPromise>(js_promise),
            offset_of!(JSPromise, flags_) as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetSmi(
                &raw mut (*this).base.base.base,
                promise_flags,
                Promise::kFulfilled as i32,
            )),
            slow_path,
            goto_hint::kNone,
        );
        // Species protector must be intact.  Together with the initial map check
        // above this ensures the "constructor" lookup resolves to %Promise%, so
        // PromiseResolve(Promise, value) returns value unchanged.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPromiseSpeciesProtectorCellInvalid(
                &raw mut (*this).base.base.base,
            )),
            slow_path,
            goto_hint::kNone,
        );
        // Mark the promise as handled.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSPromise>(js_promise),
            offset_of!(JSPromise, flags_) as i32,
            CodeStubAssembler::SmiOr(
                &raw mut (*this).base.base.base,
                promise_flags,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    BitField_bool_3_1::base_kMask_5ca20 as i32,
                ),
            ),
        );
        // Extract the fulfilled value.
        let fulfilled_value = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSPromise>(js_promise),
            offset_of!(JSPromise, reactions_or_result_) as i32,
        );
        AsyncBuiltinsAssembler::EnqueueAsyncResumeTask(
            this as *mut AsyncBuiltinsAssembler,
            native_context,
            TNode::<JSGeneratorObject>::new_T::<JSAsyncFunctionObject>(async_function_object),
            fulfilled_value,
            AsyncResumeTask::kAsyncFunctionAwait as i32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSPromise>(outer_promise),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, slow_path);
        AsyncBuiltinsAssembler::AwaitWithReusableClosures(
            this as *mut AsyncBuiltinsAssembler,
            context,
            async_function_object,
            value,
            outer_promise,
        );
        // Return outer promise to avoid adding a load of the outer promise before
        // suspending in BytecodeGenerator.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSPromise>(outer_promise),
        );
    }
}

/// Called by the parser from the desugaring of 'await'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitAssembler {
    pub base: AsyncFunctionBuiltinsAssembler,
}

impl rt::Destroy for AsyncFunctionAwaitAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AsyncFunctionAwaitAssembler) { AsyncFunctionAwaitAssembler::dtor(this) }
}

impl AsyncFunctionAwaitAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        AsyncFunctionBuiltinsAssembler::ctor(this as *mut AsyncFunctionBuiltinsAssembler, state);
        // Called by the parser from the desugaring of 'await'.
    }

    pub unsafe fn GenerateAsyncFunctionAwaitImpl(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::AsyncFunctionAwait_AsyncFunctionAwaitDescriptor(
            this as *mut AsyncFunctionBuiltinsAssembler,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwait(state: *mut CodeAssemblerState) {
        // Called by the parser from the desugaring of 'await'.
        rt::local!(assembler, AsyncFunctionAwaitAssembler);
        AsyncFunctionAwaitAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionAwait".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            341,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base.base, builtin::AsyncFunctionAwait);
        AsyncFunctionAwaitAssembler::GenerateAsyncFunctionAwaitImpl(assembler);
    }
}
