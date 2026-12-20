// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/js-trampoline-assembler.cc, src/builtins/js-trampoline-assembler.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_03e11, __Cr_source_location___impl_value_08e32,
    __Cr_source_location___impl_value_0af21, __Cr_source_location___impl_value_0d19a,
    __Cr_source_location___impl_value_17d07, __Cr_source_location___impl_value_26036,
    __Cr_source_location___impl_value_3b0d0, __Cr_source_location___impl_value_4cde2,
    __Cr_source_location___impl_value_4dc12, __Cr_source_location___impl_value_52cf2,
    __Cr_source_location___impl_value_5ab16, __Cr_source_location___impl_value_5e538,
    __Cr_source_location___impl_value_610d7, __Cr_source_location___impl_value_631d3,
    __Cr_source_location___impl_value_6a923, __Cr_source_location___impl_value_778a4,
    __Cr_source_location___impl_value_7a2f7, __Cr_source_location___impl_value_7afc9,
    __Cr_source_location___impl_value_80186, __Cr_source_location___impl_value_802ec,
    __Cr_source_location___impl_value_90646, __Cr_source_location___impl_value_93982,
    __Cr_source_location___impl_value_a182f, __Cr_source_location___impl_value_a2470,
    __Cr_source_location___impl_value_c1ab4, __Cr_source_location___impl_value_cffb6,
    __Cr_source_location___impl_value_d8831, __Cr_source_location___impl_value_da017,
    __Cr_source_location___impl_value_e42f6,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{JSTrampolineDescriptor, JSTrampolineDescriptor_ParameterIndices};
use crate::src::codegen::tnode::{BoolT, Int32T, IntegralT, JSDispatchHandleT, PhiMachineRepresentationOf, TNode, Uint16T};
use crate::src::common::globals::goto_hint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

impl JSTrampolineAssembler {
    pub unsafe fn TailCallJSFunction(
        this: *mut Self,
        function: TNode<JSFunction>,
        expected_parameter_count: TNode<Uint16T>,
    ) {
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_03e11.p() }),
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7a2f7.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // TailCallJSCode will load the code from the dispatch table.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn LoadIncomingParameterCount(this: *mut Self) -> TNode<Uint16T> {
        // TODO(crbug.com/465487205): Until incoming JSDispatchHandles are kept alive
        // via the stack, the parameter count must be loaded at the very start of the
        // builtin before any runtime call or stack check can trigger a GC and sweep
        // an unrooted dispatch table entry.
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        CodeStubAssembler::LoadParameterCountFromJSDispatchTable(this as *mut CodeStubAssembler, dispatch_handle)
    }
}

impl Generate {
    pub unsafe fn CompileLazy(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CompileLazyAssembler);
        CompileLazyAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CompileLazy".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            57,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CompileLazy);
        CompileLazyAssembler::GenerateCompileLazyImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileLazyAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for CompileLazyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompileLazyAssembler) { CompileLazyAssembler::dtor(this) }
}

impl CompileLazyAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    pub unsafe fn GenerateCompileLazyImpl(this: *mut Self) {
        let expected_parameter_count =
            JSTrampolineAssembler::LoadIncomingParameterCount(this as *mut JSTrampolineAssembler);
        let function = Self::Parameter_JSFunction(
            this,
            JSTrampolineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ab16.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            JSTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2470.p() }),
        );
        // First lookup code, maybe we don't need to compile!
        rt::local!(compile_function, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            compile_function,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _compile_function = rt::guard(compile_function);
        // Check the code object for the SFI. If SFI's code entry points to
        // CompileLazy, then we need to lazy compile regardless of the function or
        // tiering state.
        let shared = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_SharedFunctionInfo(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSFunction>(function),
                    offset_of!(JSFunction, shared_function_info_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::local!(sfi_data_type, TypedCodeAssemblerVariable<Uint16T>);
        TypedCodeAssemblerVariable::<Uint16T>::ctor::<{ PhiMachineRepresentationOf }>(
            sfi_data_type,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _sfi_data_type = rt::guard(sfi_data_type);
        CodeStubAssembler::GetSharedFunctionInfoCode(
            &raw mut (*this).base.base,
            shared,
            sfi_data_type,
            compile_function,
        );
        let feedback_cell_value = CodeStubAssembler::LoadFeedbackCellValue(&raw mut (*this).base.base, function);
        // If feedback cell isn't initialized, compile function
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<HeapObject>(feedback_cell_value),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_52cf2.p() }),
            )),
            compile_function,
            goto_hint::kNone,
        );
        rt::local!(maybe_use_sfi_code, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_use_sfi_code,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_use_sfi_code = rt::guard(maybe_use_sfi_code);
        // If there is no feedback, don't check for optimized code.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::HasInstanceType(
                &raw mut (*this).base.base,
                feedback_cell_value,
                instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE,
            )),
            maybe_use_sfi_code,
            goto_hint::kNone,
        );
        // If it isn't undefined or fixed array it must be a feedback vector.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, maybe_use_sfi_code);
        // At this point we have a candidate InstructionStream object. It's *not* a
        // cached optimized InstructionStream object (we'd have tail-called it above).
        // A usual case would be the InterpreterEntryTrampoline to start executing
        // existing bytecode.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, maybe_use_sfi_code);
        // In the leaptiering case, we now simply install the code of the SFI on the
        // function's dispatch table entry and call it. Installing the code is
        // necessary as the dispatch table entry may still contain the CompileLazy
        // builtin at this point (we can only update dispatch table code from C++).
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kInstallSFICode,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
        JSTrampolineAssembler::TailCallJSFunction(
            this as *mut JSTrampolineAssembler,
            function,
            expected_parameter_count,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, compile_function);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kCompileLazy,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
        JSTrampolineAssembler::TailCallJSFunction(
            this as *mut JSTrampolineAssembler,
            function,
            expected_parameter_count,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSFunction> {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

impl JSTrampolineAssembler {
    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_254a5(
        this: *mut Self,
        Impl: *const FunctionLogNextExecutionAssembler_GenerateFunctionLogNextExecutionImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cffb6.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e42f6.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_da017.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        FunctionLogNextExecutionAssembler_GenerateFunctionLogNextExecutionImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_0384c(
        this: *mut Self,
        Impl: *const StartMaglevOptimizeJobAssembler_GenerateStartMaglevOptimizeJobImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c1ab4.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_08e32.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_90646.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        StartMaglevOptimizeJobAssembler_GenerateStartMaglevOptimizeJobImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_8dd9d(
        this: *mut Self,
        Impl: *const StartTurbofanOptimizeJobAssembler_GenerateStartTurbofanOptimizeJobImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_802ec.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4dc12.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_631d3.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        StartTurbofanOptimizeJobAssembler_GenerateStartTurbofanOptimizeJobImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_c37b6(
        this: *mut Self,
        Impl: *const OptimizeMaglevEagerAssembler_GenerateOptimizeMaglevEagerImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d19a.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e538.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0af21.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        OptimizeMaglevEagerAssembler_GenerateOptimizeMaglevEagerImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_1d3d3(
        this: *mut Self,
        Impl: *const OptimizeTurbofanEagerAssembler_GenerateOptimizeTurbofanEagerImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_778a4.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a182f.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_80186.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        OptimizeTurbofanEagerAssembler_GenerateOptimizeTurbofanEagerImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_47b24(
        this: *mut Self,
        Impl: *const MarkLazyDeoptimizedAssembler_GenerateMarkLazyDeoptimizedImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b0d0.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6a923.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_93982.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        MarkLazyDeoptimizedAssembler_GenerateMarkLazyDeoptimizedImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_208e3(
        this: *mut Self,
        Impl: *const MarkReoptimizeLazyDeoptimizedAssembler_GenerateMarkReoptimizeLazyDeoptimizedImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d8831.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17d07.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_610d7.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        MarkReoptimizeLazyDeoptimizedAssembler_GenerateMarkReoptimizeLazyDeoptimizedImpl_Lambda::call(
            Impl, context, function,
        );
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    pub unsafe fn internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_f664e(
        this: *mut Self,
        Impl: *const MarkFlushedAssembler_GenerateMarkFlushedImpl_Lambda,
    ) {
        let expected_parameter_count = Self::LoadIncomingParameterCount(this);
        let function = CodeAssembler::Parameter_JSFunction(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26036.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kContext as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4cde2.p() }),
        );
        let argc = CodeAssembler::UncheckedParameter::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kActualArgumentsCount as i32,
        );
        let new_target = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kNewTarget as i32,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7afc9.p() }),
        );
        let dispatch_handle = CodeAssembler::UncheckedParameter::<JSDispatchHandleT>(
            &raw mut (*this).base.base_CodeAssembler,
            JSTrampolineDescriptor::kDispatchHandle as i32,
        );
        // Apply the actual tiering. This function must uninstall the tiering builtin.
        MarkFlushedAssembler_GenerateMarkFlushedImpl_Lambda::call(Impl, context, function);
        // The dispatch handle of the function shouldn't change.
        // TailCallJSCode will load the code from the dispatch table to guarantee
        // that the signature of the code matches with the number of arguments
        // passed when calling into this trampoline.
        CodeStubAssembler::TailCallJSCode(
            this as *mut CodeStubAssembler,
            context,
            function,
            new_target,
            argc,
            dispatch_handle,
            expected_parameter_count,
        );
    }
}

impl Generate {
    pub unsafe fn FunctionLogNextExecution(state: *mut CodeAssemblerState) {
        rt::local!(assembler, FunctionLogNextExecutionAssembler);
        FunctionLogNextExecutionAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FunctionLogNextExecution".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            144,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::FunctionLogNextExecution);
        FunctionLogNextExecutionAssembler::GenerateFunctionLogNextExecutionImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLogNextExecutionAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for FunctionLogNextExecutionAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionLogNextExecutionAssembler) { FunctionLogNextExecutionAssembler::dtor(this) }
}

impl FunctionLogNextExecutionAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    pub unsafe fn GenerateFunctionLogNextExecutionImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_254a5(
            this as *mut JSTrampolineAssembler,
            &FunctionLogNextExecutionAssembler_GenerateFunctionLogNextExecutionImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionLogNextExecutionAssembler_GenerateFunctionLogNextExecutionImpl_Lambda {
    pub this_: *mut FunctionLogNextExecutionAssembler,
}

impl FunctionLogNextExecutionAssembler_GenerateFunctionLogNextExecutionImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kFunctionLogNextExecution,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
    }
}

impl Generate {
    pub unsafe fn StartMaglevOptimizeJob(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StartMaglevOptimizeJobAssembler);
        StartMaglevOptimizeJobAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StartMaglevOptimizeJob".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            150,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StartMaglevOptimizeJob);
        StartMaglevOptimizeJobAssembler::GenerateStartMaglevOptimizeJobImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartMaglevOptimizeJobAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for StartMaglevOptimizeJobAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartMaglevOptimizeJobAssembler) { StartMaglevOptimizeJobAssembler::dtor(this) }
}

impl StartMaglevOptimizeJobAssembler {
    pub unsafe fn GenerateStartMaglevOptimizeJobImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_0384c(
            this as *mut JSTrampolineAssembler,
            &StartMaglevOptimizeJobAssembler_GenerateStartMaglevOptimizeJobImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartMaglevOptimizeJobAssembler_GenerateStartMaglevOptimizeJobImpl_Lambda {
    pub this_: *mut StartMaglevOptimizeJobAssembler,
}

impl StartMaglevOptimizeJobAssembler_GenerateStartMaglevOptimizeJobImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kStartMaglevOptimizeJob,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
    }
}

impl Generate {
    pub unsafe fn StartTurbofanOptimizeJob(state: *mut CodeAssemblerState) {
        rt::local!(assembler, StartTurbofanOptimizeJobAssembler);
        StartTurbofanOptimizeJobAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"StartTurbofanOptimizeJob".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            156,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::StartTurbofanOptimizeJob);
        StartTurbofanOptimizeJobAssembler::GenerateStartTurbofanOptimizeJobImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTurbofanOptimizeJobAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for StartTurbofanOptimizeJobAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartTurbofanOptimizeJobAssembler) { StartTurbofanOptimizeJobAssembler::dtor(this) }
}

impl StartTurbofanOptimizeJobAssembler {
    pub unsafe fn GenerateStartTurbofanOptimizeJobImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_8dd9d(
            this as *mut JSTrampolineAssembler,
            &StartTurbofanOptimizeJobAssembler_GenerateStartTurbofanOptimizeJobImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartTurbofanOptimizeJobAssembler_GenerateStartTurbofanOptimizeJobImpl_Lambda {
    pub this_: *mut StartTurbofanOptimizeJobAssembler,
}

impl StartTurbofanOptimizeJobAssembler_GenerateStartTurbofanOptimizeJobImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kStartTurbofanOptimizeJob,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
    }
}

impl Generate {
    pub unsafe fn OptimizeMaglevEager(state: *mut CodeAssemblerState) {
        rt::local!(assembler, OptimizeMaglevEagerAssembler);
        OptimizeMaglevEagerAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"OptimizeMaglevEager".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            162,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::OptimizeMaglevEager);
        OptimizeMaglevEagerAssembler::GenerateOptimizeMaglevEagerImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMaglevEagerAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for OptimizeMaglevEagerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizeMaglevEagerAssembler) { OptimizeMaglevEagerAssembler::dtor(this) }
}

impl OptimizeMaglevEagerAssembler {
    pub unsafe fn GenerateOptimizeMaglevEagerImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_c37b6(
            this as *mut JSTrampolineAssembler,
            &OptimizeMaglevEagerAssembler_GenerateOptimizeMaglevEagerImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeMaglevEagerAssembler_GenerateOptimizeMaglevEagerImpl_Lambda {
    pub this_: *mut OptimizeMaglevEagerAssembler,
}

impl OptimizeMaglevEagerAssembler_GenerateOptimizeMaglevEagerImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kOptimizeMaglevEager,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
    }
}

impl Generate {
    pub unsafe fn OptimizeTurbofanEager(state: *mut CodeAssemblerState) {
        rt::local!(assembler, OptimizeTurbofanEagerAssembler);
        OptimizeTurbofanEagerAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"OptimizeTurbofanEager".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            168,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::OptimizeTurbofanEager);
        OptimizeTurbofanEagerAssembler::GenerateOptimizeTurbofanEagerImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeTurbofanEagerAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for OptimizeTurbofanEagerAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptimizeTurbofanEagerAssembler) { OptimizeTurbofanEagerAssembler::dtor(this) }
}

impl OptimizeTurbofanEagerAssembler {
    pub unsafe fn GenerateOptimizeTurbofanEagerImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_1d3d3(
            this as *mut JSTrampolineAssembler,
            &OptimizeTurbofanEagerAssembler_GenerateOptimizeTurbofanEagerImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizeTurbofanEagerAssembler_GenerateOptimizeTurbofanEagerImpl_Lambda {
    pub this_: *mut OptimizeTurbofanEagerAssembler,
}

impl OptimizeTurbofanEagerAssembler_GenerateOptimizeTurbofanEagerImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSFunction, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kOptimizeTurbofanEager,
            TNode::<Object>::new_T::<Context>(context),
            function,
        );
    }
}

impl Generate {
    pub unsafe fn MarkLazyDeoptimized(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MarkLazyDeoptimizedAssembler);
        MarkLazyDeoptimizedAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MarkLazyDeoptimized".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            174,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::MarkLazyDeoptimized);
        MarkLazyDeoptimizedAssembler::GenerateMarkLazyDeoptimizedImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkLazyDeoptimizedAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for MarkLazyDeoptimizedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkLazyDeoptimizedAssembler) { MarkLazyDeoptimizedAssembler::dtor(this) }
}

impl MarkLazyDeoptimizedAssembler {
    pub unsafe fn GenerateMarkLazyDeoptimizedImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_47b24(
            this as *mut JSTrampolineAssembler,
            &MarkLazyDeoptimizedAssembler_GenerateMarkLazyDeoptimizedImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkLazyDeoptimizedAssembler_GenerateMarkLazyDeoptimizedImpl_Lambda {
    pub this_: *mut MarkLazyDeoptimizedAssembler,
}

impl MarkLazyDeoptimizedAssembler_GenerateMarkLazyDeoptimizedImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSFunction, Smi, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kMarkLazyDeoptimizedOrFlushed,
            TNode::<Object>::new_T::<Context>(context),
            function,
            /* reoptimize */
            CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, false as i32),
        );
    }
}

impl Generate {
    pub unsafe fn MarkReoptimizeLazyDeoptimized(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MarkReoptimizeLazyDeoptimizedAssembler);
        MarkReoptimizeLazyDeoptimizedAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MarkReoptimizeLazyDeoptimized".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            181,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::MarkReoptimizeLazyDeoptimized);
        MarkReoptimizeLazyDeoptimizedAssembler::GenerateMarkReoptimizeLazyDeoptimizedImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkReoptimizeLazyDeoptimizedAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for MarkReoptimizeLazyDeoptimizedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkReoptimizeLazyDeoptimizedAssembler) {
        MarkReoptimizeLazyDeoptimizedAssembler::dtor(this)
    }
}

impl MarkReoptimizeLazyDeoptimizedAssembler {
    pub unsafe fn GenerateMarkReoptimizeLazyDeoptimizedImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_208e3(
            this as *mut JSTrampolineAssembler,
            &MarkReoptimizeLazyDeoptimizedAssembler_GenerateMarkReoptimizeLazyDeoptimizedImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkReoptimizeLazyDeoptimizedAssembler_GenerateMarkReoptimizeLazyDeoptimizedImpl_Lambda {
    pub this_: *mut MarkReoptimizeLazyDeoptimizedAssembler,
}

impl MarkReoptimizeLazyDeoptimizedAssembler_GenerateMarkReoptimizeLazyDeoptimizedImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSFunction, Smi, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kMarkLazyDeoptimizedOrFlushed,
            TNode::<Object>::new_T::<Context>(context),
            function,
            /* reoptimize */
            CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, true as i32),
        );
    }
}

impl Generate {
    pub unsafe fn MarkFlushed(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MarkFlushedAssembler);
        MarkFlushedAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MarkFlushed".as_ptr(),
            c"../../src/builtins/js-trampoline-assembler.cc".as_ptr(),
            188,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::MarkFlushed);
        MarkFlushedAssembler::GenerateMarkFlushedImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkFlushedAssembler {
    pub base: JSTrampolineAssembler,
}

impl rt::Destroy for MarkFlushedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkFlushedAssembler) { MarkFlushedAssembler::dtor(this) }
}

impl MarkFlushedAssembler {
    pub unsafe fn GenerateMarkFlushedImpl(this: *mut Self) {
        JSTrampolineAssembler::internal_TieringBuiltinImpl_Lambda_Lambda_ref_112_f664e(
            this as *mut JSTrampolineAssembler,
            &MarkFlushedAssembler_GenerateMarkFlushedImpl_Lambda { this_: this },
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        JSTrampolineAssembler::ctor(this as *mut JSTrampolineAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSTrampolineAssembler::dtor(this as *mut JSTrampolineAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkFlushedAssembler_GenerateMarkFlushedImpl_Lambda {
    pub this_: *mut MarkFlushedAssembler,
}

impl MarkFlushedAssembler_GenerateMarkFlushedImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, context: TNode<Context>, function: TNode<JSFunction>) {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSFunction, Smi, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kMarkLazyDeoptimizedOrFlushed,
            TNode::<Object>::new_T::<Context>(context),
            function,
            /* reoptimize */
            CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, false as i32),
        );
    }
}

/// Provides helpers which assume parameters according to the JavaScript calling
/// conventions (`JSTrampolineDescriptor`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl JSTrampolineAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}
