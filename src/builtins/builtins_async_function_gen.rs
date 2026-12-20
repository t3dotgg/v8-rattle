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
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField_bool_3_1;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_async_gen::AsyncBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor,
    Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
    Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor,
    Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__optional::optional::optional_TNode_Map;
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
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_JSAsyncFunctionObject, TNode_JSGeneratorObject, TNode_Union_TheHole_JSMessageObject,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_34a6, CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAny_1,
    CodeAssembler_CheckedNode_Object_1,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::interface_descriptors::{
    AsyncFunctionAwaitDescriptor, AsyncFunctionEnterDescriptor, AsyncFunctionEnterDescriptor_ParameterIndices,
    AsyncFunctionRejectDescriptor, AsyncFunctionRejectDescriptor_ParameterIndices, AsyncFunctionResolveDescriptor,
    AsyncFunctionResolveDescriptor_ParameterIndices, AsyncFunctionStackParameterDescriptor,
    AsyncFunctionStackParameterDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_HeapObject, TNode_IntegralT, TNode_JSFunction, TNode_JSPromise, TNode_MaybeObject,
    TNode_Object, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{goto_hint, kTaggedSizeLog2};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable_Object,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::HOLEY_ELEMENTS;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, JSGeneratorObject_ResumeMode};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::microtask::AsyncResumeTask;
use crate::src::roots::roots::root_index;
use std::mem::offset_of;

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
        context: TNode_Context,
        sent_value: TNode_Object,
        resume_mode: JSGeneratorObject_ResumeMode,
    ) {
        let async_function_object =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAsyncFunctionObject_JSAsyncFunctionObject(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        context,
                        Context::EXTENSION_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
        // Remember the {resume_mode} for the {async_function_object}.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSGeneratorObject, resume_mode_) as i32,
            CodeAssembler::SmiConstant_ResumeMode(&raw mut (*this).base.base.base.base_CodeAssembler, resume_mode),
        );
        let mut var_exception = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(
            &raw mut var_exception,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(&raw mut var_exception);
        let mut if_exception = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_exception,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_exception = rt::guard(&raw mut if_exception);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        {
            let mut handler = rt::room!(ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                &raw mut handler,
                &raw mut (*this).base.base.base.base_CodeAssembler,
                &raw mut if_exception,
                &raw mut var_exception,
            );
            let _handler = rt::guard(&raw mut handler);
            CodeAssembler::CallBuiltin_Object_2be2(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::ResumeGeneratorTrampoline,
                TNode_Object::new_Context(context),
                sent_value,
                async_function_object,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut if_exception);
        // Clear the pending message since the exception is converted into a
        // promise rejection rather than propagating as an uncaught exception.
        CodeStubAssembler::SetPendingMessage(
            &raw mut (*this).base.base.base,
            TNode_Union_TheHole_JSMessageObject::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSGeneratorObject, continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorClosed,
            ),
        );
        CodeAssembler::CallBuiltin_Object_e656(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::AsyncFunctionReject,
            TNode_Object::new_Context(context),
            async_function_object,
            TypedCodeAssemblerVariable_Object::value(&raw const var_exception),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut done);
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
            TNode_HeapObject::new_JSFunction(closure),
            offset_of!(JSFunction, shared_function_info_) as i32,
        );
        let formal_parameter_count = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Word32T::new_Uint16T(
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
            TNode_Word32T::new_Uint32T(CodeStubAssembler::LoadObjectField_Uint32T(
                &raw mut (*this).base.base.base.base,
                TNode_HeapObject::new_BytecodeArray(bytecode_array),
                offset_of!(BytecodeArray, frame_size_) as i32,
            )),
        );
        let parameters_and_register_length = CodeAssembler::Signed(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                CodeAssembler::WordSar_TNode_IntPtrT_TNode_IntegralT(
                    &raw mut (*this).base.base.base.base.base_CodeAssembler,
                    frame_size,
                    TNode_IntegralT::new_IntPtrT(CodeAssembler::IntPtrConstant(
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
            Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            optional_TNode_Map::new(nullopt),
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
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::ASYNC_FUNCTION_OBJECT_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let async_function_object = CodeAssembler::UncheckedCast_JSAsyncFunctionObject_HeapObject(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            CodeStubAssembler::AllocateInNewSpace(
                &raw mut (*this).base.base.base.base,
                size_of::<JSAsyncFunctionObject>() as i32,
                Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
            ),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            async_function_object_map,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.base.elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_JSFunction(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.function_) as i32,
            closure,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Context(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.context_) as i32,
            context,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Object(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.receiver_) as i32,
            receiver,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.input_or_debug_pos_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.resume_mode_) as i32,
            CodeAssembler::SmiConstant_ResumeMode(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                JSGeneratorObject::kNext,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.continuation_) as i32,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base.base_CodeAssembler,
                JSGeneratorObject::kGeneratorExecuting,
            ),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_FixedArrayBase(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, base.parameters_and_registers_) as i32,
            parameters_and_registers,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_JSPromise(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
            promise,
        );
        // Initialize closure fields to undefined. They will be lazily allocated
        // on first await. This saves memory for async functions that never suspend
        // (e.g., conditional awaits, early returns).
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_resolve_closure_) as i32,
            root_index::kUndefinedValue,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base.base,
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, await_reject_closure_) as i32,
            root_index::kUndefinedValue,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Object::new_JSAsyncFunctionObject(async_function_object),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncFunctionEnterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: AsyncFunctionEnterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: AsyncFunctionEnterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionEnter(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFunctionEnterAssembler);
        AsyncFunctionEnterAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionEnter".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            112,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base.base, builtin::AsyncFunctionEnter);
        AsyncFunctionEnterAssembler::GenerateAsyncFunctionEnterImpl(&raw mut assembler);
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
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
        );
        // Reject the {promise} for the given {reason}, disabling the
        // additional debug event for the rejection since a debug event
        // already happend for the exception that got us here.
        CodeAssembler::CallBuiltin_Object_4945(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::RejectPromise,
            TNode_Object::new_Context(context),
            promise,
            reason,
            CodeStubAssembler::FalseConstant(&raw mut (*this).base.base.base.base),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Object::new_JSPromise(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncFunctionRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncFunctionObject(
        this: *mut Self,
        index: AsyncFunctionRejectDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAsyncFunctionObject {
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
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionReject(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFunctionRejectAssembler);
        AsyncFunctionRejectAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionReject".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            193,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base.base, builtin::AsyncFunctionReject);
        AsyncFunctionRejectAssembler::GenerateAsyncFunctionRejectImpl(&raw mut assembler);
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
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
        );
        CodeAssembler::CallBuiltin_Object_866d(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            builtin::ResolvePromise,
            TNode_Object::new_Context(context),
            promise,
            value,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Object::new_JSPromise(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: AsyncFunctionResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAsyncFunctionObject(
        this: *mut Self,
        index: AsyncFunctionResolveDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAsyncFunctionObject {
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
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionResolve(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFunctionResolveAssembler);
        AsyncFunctionResolveAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionResolve".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            210,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base.base, builtin::AsyncFunctionResolve);
        AsyncFunctionResolveAssembler::GenerateAsyncFunctionResolveImpl(&raw mut assembler);
    }
}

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
    }

    pub unsafe fn GenerateAsyncFunctionLazyDeoptContinuationImpl(this: *mut Self) {
        let promise = Self::Parameter_JSPromise(
            this,
            AsyncFunctionStackParameterDescriptor::kPromise,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_39135.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base.base_CodeAssembler,
            TNode_Object::new_JSPromise(promise),
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSPromise(
        this: *mut Self,
        index: AsyncFunctionStackParameterDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSPromise {
        CodeAssembler::Parameter_JSPromise(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFunctionLazyDeoptContinuationAssembler);
        AsyncFunctionLazyDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            226,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFunctionLazyDeoptContinuation,
        );
        AsyncFunctionLazyDeoptContinuationAssembler::GenerateAsyncFunctionLazyDeoptContinuationImpl(&raw mut assembler);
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
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitRejectClosure(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFunctionAwaitRejectClosureAssembler);
        AsyncFunctionAwaitRejectClosureAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionAwaitRejectClosure".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            231,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFunctionAwaitRejectClosure,
        );
        AsyncFunctionAwaitRejectClosureAssembler::GenerateAsyncFunctionAwaitRejectClosureImpl(&raw mut assembler);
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
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AsyncFunctionBuiltinsAssembler::dtor(this as *mut AsyncFunctionBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AsyncFunctionAwaitResolveClosure(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AsyncFunctionAwaitResolveClosureAssembler);
        AsyncFunctionAwaitResolveClosureAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionAwaitResolveClosure".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            241,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base.base.base,
            builtin::AsyncFunctionAwaitResolveClosure,
        );
        AsyncFunctionAwaitResolveClosureAssembler::GenerateAsyncFunctionAwaitResolveClosureImpl(&raw mut assembler);
    }
}

impl AsyncFunctionBuiltinsAssembler {
    // ES#abstract-ops-async-function-await
    // AsyncFunctionAwait ( value )
    // Shared logic for the core of await. The parser desugars
    //   await value
    // into
    //   yield AsyncFunctionAwait{Caught,Uncaught}(.generator_object, value)
    // The 'value' parameter is the value; the .generator_object stands in
    // for the asyncContext.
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
            TNode_HeapObject::new_JSAsyncFunctionObject(async_function_object),
            offset_of!(JSAsyncFunctionObject, promise_) as i32,
        );
        // Fast path: if value is an already-fulfilled JSPromise with intact species
        // protector and no hooks/debug active, skip closures entirely and enqueue
        // an AsyncResumeTask directly.  This eliminates the AwaitContext, closure
        // allocation, PromiseFulfillReactionJobTask allocation, and the indirect
        // closure dispatch (AsyncFunctionAwaitResolveClosure).
        let mut slow_path = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow_path,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow_path = rt::guard(&raw mut slow_path);
        // Must be a heap object.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode_MaybeObject::new_JSAny(value),
            )),
            &raw mut slow_path,
            goto_hint::kNone,
        );
        let value_obj =
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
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
            TNode_IntegralT::new_BoolT(
                CodeStubAssembler::IsIsolatePromiseHookEnabledOrDebugIsActiveOrHasAsyncEventDelegate_TNode_Uint32T(
                    &raw mut (*this).base.base.base,
                    promiseHookFlags,
                ),
            ),
            &raw mut slow_path,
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
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::PROMISE_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_promise_map = CodeAssembler_CheckedNode_34a6::to_TNode_Map_Map(&mut CodeAssembler::Cast_a388(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base.base, promise_fun),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base.base,
                TNode_0ae0::new_Map(value_map),
                TNode_0ae0::new_Map(initial_promise_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52996.p() }),
            )),
            &raw mut slow_path,
            goto_hint::kNone,
        );
        let js_promise =
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSPromise_JSPromise(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                value_obj,
                rt::EMPTY.as_ptr(),
            ));
        // Promise must be fulfilled.
        let promise_flags = CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base.base,
            TNode_HeapObject::new_JSPromise(js_promise),
            offset_of!(JSPromise, flags_) as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetSmi(
                &raw mut (*this).base.base.base,
                promise_flags,
                Promise::kFulfilled as i32,
            )),
            &raw mut slow_path,
            goto_hint::kNone,
        );
        // Species protector must be intact.  Together with the initial map check
        // above this ensures the "constructor" lookup resolves to %Promise%, so
        // PromiseResolve(Promise, value) returns value unchanged.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPromiseSpeciesProtectorCellInvalid(
                &raw mut (*this).base.base.base,
            )),
            &raw mut slow_path,
            goto_hint::kNone,
        );
        // Mark the promise as handled.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
            &raw mut (*this).base.base.base,
            TNode_HeapObject::new_JSPromise(js_promise),
            offset_of!(JSPromise, flags_) as i32,
            CodeStubAssembler::SmiOr(
                &raw mut (*this).base.base.base,
                promise_flags,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    BitField_bool_3_1::kMask as i32,
                ),
            ),
        );
        // Extract the fulfilled value.
        let fulfilled_value = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base.base,
            TNode_HeapObject::new_JSPromise(js_promise),
            offset_of!(JSPromise, reactions_or_result_) as i32,
        );
        AsyncBuiltinsAssembler::EnqueueAsyncResumeTask(
            this as *mut AsyncBuiltinsAssembler,
            native_context,
            TNode_JSGeneratorObject::new_JSAsyncFunctionObject(async_function_object),
            fulfilled_value,
            AsyncResumeTask::kAsyncFunctionAwait as i32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode_Object::new_JSPromise(outer_promise),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, &raw mut slow_path);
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
            TNode_Object::new_JSPromise(outer_promise),
        );
    }
}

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
        let mut assembler = rt::room!(AsyncFunctionAwaitAssembler);
        AsyncFunctionAwaitAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AsyncFunctionAwait".as_ptr(),
            c"../../src/builtins/builtins-async-function-gen.cc".as_ptr(),
            341,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base.base.base, builtin::AsyncFunctionAwait);
        AsyncFunctionAwaitAssembler::GenerateAsyncFunctionAwaitImpl(&raw mut assembler);
    }
}
