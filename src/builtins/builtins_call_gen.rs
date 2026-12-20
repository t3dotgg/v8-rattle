// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-call-gen.cc, src/builtins/builtins-call-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins, Generate, builtins_call_or_construct_mode};
use crate::src::builtins::copies::lib::__functional::function::{__Cr_function_fn_a1118, __Cr_function_fn_f13ba};
use crate::src::builtins::copies::lib::__optional::optional::{optional_TNode_JSAny, optional_TNode_Map};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_0685e, __Cr_source_location___impl_value_0722f,
    __Cr_source_location___impl_value_0971b, __Cr_source_location___impl_value_151b9,
    __Cr_source_location___impl_value_1b2a4, __Cr_source_location___impl_value_1b949,
    __Cr_source_location___impl_value_1e0ec, __Cr_source_location___impl_value_27275,
    __Cr_source_location___impl_value_285fb, __Cr_source_location___impl_value_2d9af,
    __Cr_source_location___impl_value_33017, __Cr_source_location___impl_value_41472,
    __Cr_source_location___impl_value_44015, __Cr_source_location___impl_value_4d1d4,
    __Cr_source_location___impl_value_5223a, __Cr_source_location___impl_value_57139,
    __Cr_source_location___impl_value_57244, __Cr_source_location___impl_value_5c10a,
    __Cr_source_location___impl_value_60cfb, __Cr_source_location___impl_value_6ad92,
    __Cr_source_location___impl_value_6b82f, __Cr_source_location___impl_value_713de,
    __Cr_source_location___impl_value_7194a, __Cr_source_location___impl_value_733cf,
    __Cr_source_location___impl_value_739e3, __Cr_source_location___impl_value_76c74,
    __Cr_source_location___impl_value_7ebce, __Cr_source_location___impl_value_8f4ec,
    __Cr_source_location___impl_value_94108, __Cr_source_location___impl_value_96aed,
    __Cr_source_location___impl_value_97840, __Cr_source_location___impl_value_9f16a,
    __Cr_source_location___impl_value_a20b9, __Cr_source_location___impl_value_a22f3,
    __Cr_source_location___impl_value_aa38c, __Cr_source_location___impl_value_b0f01,
    __Cr_source_location___impl_value_c2f8c, __Cr_source_location___impl_value_c2fb7,
    __Cr_source_location___impl_value_cbc5d, __Cr_source_location___impl_value_cdf50,
    __Cr_source_location___impl_value_d1b91, __Cr_source_location___impl_value_de6a0,
    __Cr_source_location___impl_value_decd4, __Cr_source_location___impl_value_e8a91,
    __Cr_source_location___impl_value_ebf23, __Cr_source_location___impl_value_f1e50,
    __Cr_source_location___impl_value_f50ea, __Cr_source_location___impl_value_f68b2,
    __Cr_source_location___impl_value_fd3fd, __Cr_source_location___impl_value_ff726,
};
use crate::src::builtins::copies::src::base::flags::Flags_AllocationFlag_u8;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_FeedbackVector, TNode_FixedDoubleArray, TNode_FunctionTemplateInfo, TNode_JSReceiver,
    TNode_Union_FeedbackVector_Undefined,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_FixedArrayBase_1, CodeAssembler_CheckedNode_HeapObject_1,
    CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_JSAny_1, CodeAssembler_CheckedNode_Object_1,
    TypedCodeAssemblerVariable_FixedArrayBase, TypedCodeAssemblerVariable_HeapObject,
    TypedCodeAssemblerVariable_Int32T, TypedCodeAssemblerVariable_JSArray, TypedCodeAssemblerVariable_Smi,
    TypedCodeAssemblerVariable_Uint32T,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler, code_stub_assembler_allocation_flag};
use crate::src::codegen::interface_descriptors::{
    CallFunctionTemplateDescriptor, CallFunctionTemplateDescriptor_ParameterIndices,
    CallFunctionTemplateGenericDescriptor, CallFunctionTemplateGenericDescriptor_ParameterIndices,
    CallTrampoline_BaselineDescriptor, CallTrampoline_BaselineDescriptor_ParameterIndices,
    CallTrampoline_Baseline_CompactDescriptor, CallTrampoline_WithFeedbackDescriptor,
    CallTrampoline_WithFeedbackDescriptor_ParameterIndices, CallWithArrayLikeDescriptor,
    CallWithArrayLikeDescriptor_ParameterIndices, CallWithArrayLike_WithFeedbackDescriptor,
    CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices, CallWithSpreadDescriptor,
    CallWithSpreadDescriptor_ParameterIndices, CallWithSpread_BaselineDescriptor,
    CallWithSpread_BaselineDescriptor_ParameterIndices, CallWithSpread_WithFeedbackDescriptor,
    CallWithSpread_WithFeedbackDescriptor_ParameterIndices, JSTrampolineDescriptor,
    JSTrampolineDescriptor_ParameterIndices,
};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_Context, TNode_FixedArrayBase, TNode_HeapObject, TNode_Int32T, TNode_IntegralT, TNode_JSAny,
    TNode_JSDispatchHandleT, TNode_JSObject, TNode_MaybeObject, TNode_Object, TNode_Uint32T, TNode_UintPtrT,
    TNode_Word32T,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{JSParameterCount, branch_hint, call_api_callback_mode, convert_receiver_mode, goto_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable};
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    ElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND, LAST_FAST_ELEMENTS_KIND,
    PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData};
use crate::src::runtime::runtime::Runtime;
use std::mem::offset_of;

impl Generate {
    pub unsafe fn CallFunction_ReceiverIsNullOrUndefined(masm: *mut MacroAssembler) {
        Self::CallFunction(masm, convert_receiver_mode::kNullOrUndefined);
    }

    pub unsafe fn CallFunction_ReceiverIsNotNullOrUndefined(masm: *mut MacroAssembler) {
        Self::CallFunction(masm, convert_receiver_mode::kNotNullOrUndefined);
    }

    pub unsafe fn CallFunction_ReceiverIsAny(masm: *mut MacroAssembler) {
        Self::CallFunction(masm, convert_receiver_mode::kAny);
    }

    pub unsafe fn CallBoundFunction(masm: *mut MacroAssembler) { Self::CallBoundFunctionImpl(masm); }

    pub unsafe fn Call_ReceiverIsNullOrUndefined(masm: *mut MacroAssembler) {
        Self::Call(masm, convert_receiver_mode::kNullOrUndefined);
    }

    pub unsafe fn Call_ReceiverIsNotNullOrUndefined(masm: *mut MacroAssembler) {
        Self::Call(masm, convert_receiver_mode::kNotNullOrUndefined);
    }

    pub unsafe fn Call_ReceiverIsAny(masm: *mut MacroAssembler) { Self::Call(masm, convert_receiver_mode::kAny); }

    pub unsafe fn CallVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructVarargs(masm, Builtins::Call(convert_receiver_mode::kAny));
    }

    pub unsafe fn CallForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(
            masm,
            builtins_call_or_construct_mode::kCall,
            Builtins::Call(convert_receiver_mode::kAny),
        );
    }

    pub unsafe fn CallFunctionForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(
            masm,
            builtins_call_or_construct_mode::kCall,
            Builtins::CallFunction(convert_receiver_mode::kAny),
        );
    }

    pub unsafe fn CallApiCallbackGeneric(masm: *mut MacroAssembler) {
        Self::CallApiCallbackImpl(masm, call_api_callback_mode::kGeneric);
    }

    pub unsafe fn CallApiCallbackOptimizedNoProfiling(masm: *mut MacroAssembler) {
        Self::CallApiCallbackImpl(masm, call_api_callback_mode::kOptimizedNoProfiling);
    }

    pub unsafe fn CallApiCallbackOptimized(masm: *mut MacroAssembler) {
        Self::CallApiCallbackImpl(masm, call_api_callback_mode::kOptimized);
    }

    pub unsafe fn CallApiGetter(masm: *mut MacroAssembler) { Self::CallApiAccessorImpl(masm, false, false); }

    pub unsafe fn CallNamedInterceptorGetter(masm: *mut MacroAssembler) {
        Self::CallApiAccessorImpl(masm, true, false);
    }

    pub unsafe fn CallNamedInterceptorSetter(masm: *mut MacroAssembler) { Self::CallApiAccessorImpl(masm, true, true); }

    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler);
        Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNullOrUndefined_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            101,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact,
        );
        Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler::GenerateCall_ReceiverIsNullOrUndefined_Baseline_CompactImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler) {
        Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler::dtor(this)
    }
}

impl Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsNullOrUndefined_Baseline_CompactImpl(this: *mut Self) {
        let receiver = CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base);
        CallOrConstructBuiltinsAssembler::CallReceiver_a848(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            optional_TNode_JSAny::new_TNode_ReadOnly_Undefined_ref_0(receiver),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsNullOrUndefined_BaselineAssembler);
        Call_ReceiverIsNullOrUndefined_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNullOrUndefined_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            107,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsNullOrUndefined_Baseline,
        );
        Call_ReceiverIsNullOrUndefined_BaselineAssembler::GenerateCall_ReceiverIsNullOrUndefined_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNullOrUndefined_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsNullOrUndefined_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsNullOrUndefined_BaselineAssembler) {
        Call_ReceiverIsNullOrUndefined_BaselineAssembler::dtor(this)
    }
}

impl Call_ReceiverIsNullOrUndefined_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsNullOrUndefined_BaselineImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampoline_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter_UintPtrT(this, CallTrampoline_BaselineDescriptor::kSlot);
        let receiver = CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base);
        CallOrConstructBuiltinsAssembler::CallReceiver_f687(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            argc,
            slot,
            optional_TNode_JSAny::new_TNode_ReadOnly_Undefined_ref_0(receiver),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler);
        Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            116,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact,
        );
        Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler::GenerateCall_ReceiverIsNotNullOrUndefined_Baseline_CompactImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler) {
        Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler::dtor(this)
    }
}

impl Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsNotNullOrUndefined_Baseline_CompactImpl(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::CallReceiver_a848(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            optional_TNode_JSAny::new(nullopt),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsNotNullOrUndefined_BaselineAssembler);
        Call_ReceiverIsNotNullOrUndefined_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_Baseline,
        );
        Call_ReceiverIsNotNullOrUndefined_BaselineAssembler::GenerateCall_ReceiverIsNotNullOrUndefined_BaselineImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNotNullOrUndefined_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsNotNullOrUndefined_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsNotNullOrUndefined_BaselineAssembler) {
        Call_ReceiverIsNotNullOrUndefined_BaselineAssembler::dtor(this)
    }
}

impl Call_ReceiverIsNotNullOrUndefined_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsNotNullOrUndefined_BaselineImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampoline_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter_UintPtrT(this, CallTrampoline_BaselineDescriptor::kSlot);
        CallOrConstructBuiltinsAssembler::CallReceiver_f687(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            argc,
            slot,
            optional_TNode_JSAny::new(nullopt),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline_Compact(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsAny_Baseline_CompactAssembler);
        Call_ReceiverIsAny_Baseline_CompactAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsAny_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsAny_Baseline_Compact,
        );
        Call_ReceiverIsAny_Baseline_CompactAssembler::GenerateCall_ReceiverIsAny_Baseline_CompactImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsAny_Baseline_CompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsAny_Baseline_CompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsAny_Baseline_CompactAssembler) {
        Call_ReceiverIsAny_Baseline_CompactAssembler::dtor(this)
    }
}

impl Call_ReceiverIsAny_Baseline_CompactAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsAny_Baseline_CompactImpl(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::CallReceiver_a848(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsAny,
            optional_TNode_JSAny::new(nullopt),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsAny_BaselineAssembler);
        Call_ReceiverIsAny_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsAny_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            133,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::Call_ReceiverIsAny_Baseline);
        Call_ReceiverIsAny_BaselineAssembler::GenerateCall_ReceiverIsAny_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsAny_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsAny_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsAny_BaselineAssembler) {
        Call_ReceiverIsAny_BaselineAssembler::dtor(this)
    }
}

impl Call_ReceiverIsAny_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsAny_BaselineImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampoline_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter_UintPtrT(this, CallTrampoline_BaselineDescriptor::kSlot);
        CallOrConstructBuiltinsAssembler::CallReceiver_f687(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsAny,
            argc,
            slot,
            optional_TNode_JSAny::new(nullopt),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler);
        Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNullOrUndefined_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            140,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsNullOrUndefined_WithFeedback,
        );
        Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler::GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler) {
        Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler::dtor(this)
    }
}

impl Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_de6a0.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampoline_WithFeedbackDescriptor::kActualArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            CallTrampoline_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60cfb.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CallTrampoline_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_96aed.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, CallTrampoline_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ebf23.p() }),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_a1118);
            __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_8a4ec(t_1.p(), Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda { receiver });
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
                slot,
            );
        }
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            TNode_Object::new_Context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda
{
    pub receiver: TNode_JSAny,
}

impl
    Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny { (*this).receiver }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler);
        Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            154,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_WithFeedback,
        );
        Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler::GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler) {
        Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler::dtor(this)
    }
}

impl Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41472.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampoline_WithFeedbackDescriptor::kActualArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            CallTrampoline_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ad92.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CallTrampoline_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e0ec.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, CallTrampoline_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f4ec.p() }),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_a1118);
            __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_7efee(t_1.p(), Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda { receiver });
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
                slot,
            );
        }
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            TNode_Object::new_Context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda
{
    pub receiver: TNode_JSAny,
}

impl Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny { (*this).receiver }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(Call_ReceiverIsAny_WithFeedbackAssembler);
        Call_ReceiverIsAny_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsAny_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            167,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::Call_ReceiverIsAny_WithFeedback);
        Call_ReceiverIsAny_WithFeedbackAssembler::GenerateCall_ReceiverIsAny_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsAny_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for Call_ReceiverIsAny_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Call_ReceiverIsAny_WithFeedbackAssembler) {
        Call_ReceiverIsAny_WithFeedbackAssembler::dtor(this)
    }
}

impl Call_ReceiverIsAny_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCall_ReceiverIsAny_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27275.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, CallTrampoline_WithFeedbackDescriptor::kActualArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            CallTrampoline_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_739e3.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CallTrampoline_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b0f01.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, CallTrampoline_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5223a.p() }),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_a1118);
            __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_27cb6(
                t_1.p(),
                Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda {
                    receiver,
                },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
                slot,
            );
        }
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Call_ReceiverIsAny,
            TNode_Object::new_Context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda {
    pub receiver: TNode_JSAny,
}

impl Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny { (*this).receiver }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn CallOrConstructWithArrayLike(
        this: *mut Self,
        target: TNode_JSAny,
        mut new_target: optional_TNode_Object,
        arguments_list: TNode_Object,
        context: TNode_Context,
    ) {
        let mut if_done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(&raw mut if_done);
        let mut if_arguments = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_arguments,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_arguments = rt::guard(&raw mut if_arguments);
        let mut if_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array = rt::guard(&raw mut if_array);
        let mut if_holey_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_holey_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_holey_array = rt::guard(&raw mut if_holey_array);
        let mut if_runtime = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_runtime,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_runtime = rt::guard(&raw mut if_runtime);
        // Perform appropriate checks on {target} (and {new_target} first).
        if !new_target.to_bool() {
            // Check that {target} is Callable.
            let mut if_target_callable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_target_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_target_callable = rt::guard(&raw mut if_target_callable);
            let mut if_target_not_callable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_target_not_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_target_not_callable = rt::guard(&raw mut if_target_not_callable);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_JSAny(target),
                )),
                &raw mut if_target_not_callable,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallable(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        target,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                &raw mut if_target_callable,
                &raw mut if_target_not_callable,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_target_not_callable);
            CodeAssembler::CallRuntime_Object_9fb2(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowTargetNonFunction,
                TNode_Object::new_Context(context),
                target,
                CodeAssembler::HeapConstantNoHole_InternalizedString(
                    &raw mut (*this).base.base_CodeAssembler,
                    FactoryBase_Factory::Function_prototype_apply_string(Isolate::factory(CodeAssembler::isolate(
                        &raw const (*this).base.base_CodeAssembler,
                    ))
                        as *mut FactoryBase_Factory),
                ),
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_target_callable);
        } else {
            // Check that {target} is a Constructor.
            let mut if_target_constructor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_target_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_target_constructor = rt::guard(&raw mut if_target_constructor);
            let mut if_target_not_constructor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_target_not_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_target_not_constructor = rt::guard(&raw mut if_target_not_constructor);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_JSAny(target),
                )),
                &raw mut if_target_not_constructor,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsConstructor(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_JSAny_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_JSAny(
                        &raw mut (*this).base.base_CodeAssembler,
                        target,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                &raw mut if_target_constructor,
                &raw mut if_target_not_constructor,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_target_not_constructor);
            CodeAssembler::CallRuntime_Object_TNode_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowNotConstructor,
                TNode_Object::new_Context(context),
                target,
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_target_constructor);
            // Check that {new_target} is a Constructor.
            let mut if_new_target_constructor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_new_target_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_new_target_constructor = rt::guard(&raw mut if_new_target_constructor);
            let mut if_new_target_not_constructor = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_new_target_not_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_new_target_not_constructor = rt::guard(&raw mut if_new_target_not_constructor);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(*optional_TNode_Object::op_deref(&raw mut new_target)),
                )),
                &raw mut if_new_target_not_constructor,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsConstructor(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base_CodeAssembler,
                            *optional_TNode_Object::op_deref(&raw mut new_target),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut if_new_target_constructor,
                &raw mut if_new_target_not_constructor,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_new_target_not_constructor);
            CodeAssembler::CallRuntime_Object_TNode_Object(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowNotConstructor,
                TNode_Object::new_Context(context),
                *optional_TNode_Object::op_deref(&raw mut new_target),
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_new_target_constructor);
        }
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(arguments_list),
            )),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        let arguments_list_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            )),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        // Check if {arguments_list} is an (unmodified) arguments object.
        let sloppy_arguments_map =
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::SLOPPY_ARGUMENTS_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(arguments_list_map),
                TNode_0ae0::new_Map(sloppy_arguments_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff726.p() }),
            )),
            &raw mut if_arguments,
            goto_hint::kNone,
        );
        let strict_arguments_map =
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::STRICT_ARGUMENTS_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Map(arguments_list_map),
                TNode_0ae0::new_Map(strict_arguments_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76c74.p() }),
            )),
            &raw mut if_arguments,
            goto_hint::kNone,
        );
        // Check if {arguments_list} is a fast JSArray.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSArrayMap(
                this as *mut CodeStubAssembler,
                arguments_list_map,
            )),
            &raw mut if_array,
            &raw mut if_runtime,
            branch_hint::kNone,
        );
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArrayBase);
        TypedCodeAssemblerVariable_FixedArrayBase::ctor(
            &raw mut var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(&raw mut var_elements);
        let mut var_length = rt::room!(TypedCodeAssemblerVariable_Uint32T);
        TypedCodeAssemblerVariable_Uint32T::ctor(&raw mut var_length, &raw mut (*this).base.base_CodeAssembler);
        let _var_length = rt::guard(&raw mut var_length);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_array);
        let kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, arguments_list_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindGreaterThan(
                this as *mut CodeStubAssembler,
                kind,
                LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
            )),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        let js_object =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            ));
        // Try to extract the elements from a JSArray object.
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, js_object),
        );
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut var_length,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSObject(js_object),
                    offset_of!(JSArray, length_) as i32,
                )),
            ),
        );
        // Holey arrays and double backing stores need special treatment.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_Int32T(CodeAssembler::Word32And_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                kind,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
            )),
            &raw mut if_holey_array,
            &raw mut if_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_holey_array);
        // For holey JSArrays we need to check that the array prototype chain
        // protector is intact and our prototype is the Array.prototype actually.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPrototypeInitialArrayPrototype(
                this as *mut CodeStubAssembler,
                context,
                arguments_list_map,
            )),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                this as *mut CodeStubAssembler,
            )),
            &raw mut if_runtime,
            &raw mut if_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_arguments);
        let js_arguments = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArgumentsObject_JSArgumentsObject(
            &mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Try to extract the elements from a JSArgumentsObject with standard map.
        let length =
            CodeStubAssembler::LoadJSArgumentsObjectLength(this as *mut CodeStubAssembler, context, js_arguments);
        let elements = CodeStubAssembler::LoadElements(
            this as *mut CodeStubAssembler,
            TNode_JSObject::new_JSArgumentsObject(js_arguments),
        );
        let elements_length = CodeStubAssembler::LoadFixedArrayBaseLength(this as *mut CodeStubAssembler, elements);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode_0ae0::new_Object(length),
                TNode_0ae0::new_Smi(CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, elements_length)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94108.p() }),
            )),
            &raw mut if_runtime,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(&raw mut var_elements, elements);
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut var_length,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(CodeStubAssembler::SmiToInt32(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_Smi_Smi(&mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        length,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_runtime);
        // Ask the runtime to create the list (actually a FixedArray).
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
            &raw mut var_elements,
            CodeAssembler_CheckedNode_Object_1::to_TNode_FixedArrayBase_FixedArrayBase(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_Object_TNode_Object(
                        &raw mut (*this).base.base_CodeAssembler,
                        Runtime::kCreateListFromArrayLike,
                        TNode_Object::new_Context(context),
                        arguments_list,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        TypedCodeAssemblerVariable_Uint32T::op_assign(
            &raw mut var_length,
            CodeStubAssembler::LoadFixedArrayBaseLengthAsUint32(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_done);
        {
            let mut if_not_double = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_not_double,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_double = rt::guard(&raw mut if_not_double);
            let mut if_double = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_double,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_double = rt::guard(&raw mut if_double);
            let args_count =
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, JSParameterCount(0));
            let length = TypedCodeAssemblerVariable_Uint32T::value(&raw const var_length);
            {
                let mut normalize_done = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut normalize_done,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _normalize_done = rt::guard(&raw mut normalize_done);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode_Word32T::new_Uint32T(length),
                        TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            0,
                        )),
                    )),
                    &raw mut normalize_done,
                    goto_hint::kNone,
                );
                // Make sure we don't accidentally pass along the
                // empty_fixed_double_array since the tailed-called stubs cannot handle
                // the normalization yet.
                TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
                    &raw mut var_elements,
                    TNode_FixedArrayBase::new_ReadOnly_FixedArray(CodeStubAssembler::EmptyFixedArrayConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut normalize_done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut normalize_done);
            }
            let elements = TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsFixedDoubleArray(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_HeapObject::new_FixedArrayBase(elements),
                )),
                &raw mut if_double,
                &raw mut if_not_double,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_not_double);
            if !new_target.to_bool() {
                CodeAssembler::TailCallBuiltin_TNode_JSAny_eacf(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallVarargs,
                    TNode_Object::new_Context(context),
                    target,
                    args_count,
                    length,
                    elements,
                );
            } else {
                CodeAssembler::TailCallBuiltin_TNode_JSAny_b998(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::ConstructVarargs,
                    TNode_Object::new_Context(context),
                    target,
                    *optional_TNode_Object::op_deref(&raw mut new_target),
                    args_count,
                    length,
                    elements,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_double);
            // Kind is hardcoded here because CreateListFromArrayLike will only
            // produce holey double arrays.
            Self::CallOrConstructDoubleVarargs(
                this,
                target,
                new_target,
                CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                    &mut CodeAssembler::Cast_FixedArrayBase(
                        &raw mut (*this).base.base_CodeAssembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                length,
                args_count,
                context,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, HOLEY_DOUBLE_ELEMENTS as i32),
            );
        }
    }

    // Takes a FixedArray of doubles and creates a new FixedArray with those doubles
    // boxed as HeapNumbers, then tail calls CallVarargs/ConstructVarargs depending
    // on whether {new_target} was passed.
    pub unsafe fn CallOrConstructDoubleVarargs(
        this: *mut Self,
        target: TNode_JSAny,
        mut new_target: optional_TNode_Object,
        elements: TNode_FixedDoubleArray,
        length: TNode_Uint32T,
        args_count: TNode_Int32T,
        context: TNode_Context,
        kind: TNode_Int32T,
    ) {
        let new_kind: ElementsKind = PACKED_ELEMENTS;
        let barrier_mode: WriteBarrierMode = UPDATE_WRITE_BARRIER;
        let intptr_length = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(length),
        );
        // Allocate a new FixedArray of Objects.
        let new_elements = CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedArray_FixedArray(
            &mut CodeAssembler::Cast_FixedArrayBase(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    this as *mut CodeStubAssembler,
                    new_kind,
                    intptr_length,
                    Flags_AllocationFlag_u8::new_AllocationFlag(code_stub_assembler_allocation_flag::kNone),
                    optional_TNode_Map::new(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // CopyFixedArrayElements does not distinguish between holey and packed for
        // its first argument, so we don't need to dispatch on {kind} here.
        CodeStubAssembler::internal_CopyFixedArrayElements_IntPtrT_ElementsKind_TNode_FixedArrayBase_ElementsKind__66291(this as *mut CodeStubAssembler, PACKED_DOUBLE_ELEMENTS, TNode_FixedArrayBase::new_FixedDoubleArray(elements), new_kind, TNode_FixedArrayBase::new_FixedArray(new_elements), intptr_length, intptr_length, barrier_mode);
        if !new_target.to_bool() {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_9466(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallVarargs,
                TNode_Object::new_Context(context),
                target,
                args_count,
                length,
                new_elements,
            );
        } else {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_2492(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ConstructVarargs,
                TNode_Object::new_Context(context),
                target,
                *optional_TNode_Object::op_deref(&raw mut new_target),
                args_count,
                length,
                new_elements,
            );
        }
    }

    pub unsafe fn CallOrConstructWithSpread(
        this: *mut Self,
        target: TNode_JSAny,
        mut new_target: optional_TNode_Object,
        maybe_spread: TNode_JSAny,
        args_count: TNode_Int32T,
        context: TNode_Context,
    ) {
        let mut if_smiorobject = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_smiorobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smiorobject = rt::guard(&raw mut if_smiorobject);
        let mut if_double = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_double,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_double = rt::guard(&raw mut if_double);
        let mut if_generic = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_generic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_generic = rt::guard(&raw mut if_generic);
        let mut var_js_array = rt::room!(TypedCodeAssemblerVariable_JSArray);
        TypedCodeAssemblerVariable_JSArray::ctor(&raw mut var_js_array, &raw mut (*this).base.base_CodeAssembler);
        let _var_js_array = rt::guard(&raw mut var_js_array);
        let mut var_elements = rt::room!(TypedCodeAssemblerVariable_FixedArrayBase);
        TypedCodeAssemblerVariable_FixedArrayBase::ctor(
            &raw mut var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(&raw mut var_elements);
        let mut var_elements_kind = rt::room!(TypedCodeAssemblerVariable_Int32T);
        TypedCodeAssemblerVariable_Int32T::ctor(&raw mut var_elements_kind, &raw mut (*this).base.base_CodeAssembler);
        let _var_elements_kind = rt::guard(&raw mut var_elements_kind);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_JSAny(maybe_spread),
            )),
            &raw mut if_generic,
            goto_hint::kNone,
        );
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next = rt::guard(&raw mut check_next);
            let spread =
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_spread,
                    rt::EMPTY.as_ptr(),
                ));
            // TODO(ishell): unify checking code with CastFastJSArray() or
            // Cast<FastJSArrayForReadWithNoCustomIteration>() Torque macros.
            let spread_map =
                CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSAnyNotSmi(spread));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSArrayMap(this as *mut CodeStubAssembler, spread_map)),
                &raw mut check_next,
                goto_hint::kNone,
            );
            let spread_array = CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSArray_JSArray(
                &mut CodeAssembler::Cast_JSAnyNotSmi(
                    &raw mut (*this).base.base_CodeAssembler,
                    spread,
                    rt::EMPTY.as_ptr(),
                ),
            );
            // Check that we have the original Array.prototype.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsPrototypeInitialArrayPrototype(
                    this as *mut CodeStubAssembler,
                    context,
                    spread_map,
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            // Check that there are no elements on the Array.prototype chain.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                    this as *mut CodeStubAssembler,
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            // Check that the Array.prototype hasn't been modified in a way that would
            // affect iteration.
            let protector_cell = CodeStubAssembler::ArrayIteratorProtectorConstant(this as *mut CodeStubAssembler);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_Object(CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode_HeapObject::new_PropertyCell(protector_cell),
                        offset_of!(PropertyCell, value_) as i32,
                    )),
                    TNode_0ae0::new_Smi(CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        Protectors::kProtectorInvalid,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0971b.p() }),
                )),
                &raw mut if_generic,
                goto_hint::kNone,
            );
            // The fast-path accesses the {spread} elements directly.
            let spread_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, spread_map);
            TypedCodeAssemblerVariable_JSArray::op_assign(&raw mut var_js_array, spread_array);
            TypedCodeAssemblerVariable_Int32T::op_assign(&raw mut var_elements_kind, spread_kind);
            TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
                &raw mut var_elements,
                CodeStubAssembler::LoadElements(
                    this as *mut CodeStubAssembler,
                    TNode_JSObject::new_JSArray(spread_array),
                ),
            );
            // Check elements kind of {spread}.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    HOLEY_ELEMENTS,
                )),
                &raw mut if_smiorobject,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    LAST_FAST_ELEMENTS_KIND,
                )),
                &raw mut if_double,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
                )),
                &raw mut if_smiorobject,
                &raw mut if_generic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            let mut if_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast = rt::guard(&raw mut if_fast);
            let mut check_next = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_2 = rt::guard(&raw mut check_next);
            let spread =
                CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_spread,
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::BranchIfFastIterableToListInterceptor(
                this as *mut CodeStubAssembler,
                spread,
                &raw mut if_fast,
                &raw mut check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_fast);
            let list = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_Object_TNode_JSAnyNotSmi(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kIterableToListWithInterceptor,
                    TNode_Object::new_Context(context),
                    spread,
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable_JSArray::op_assign(&raw mut var_js_array, list);
            TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
                &raw mut var_elements,
                CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, TNode_JSObject::new_JSArray(list)),
            );
            TypedCodeAssemblerVariable_Int32T::op_assign(
                &raw mut var_elements_kind,
                CodeStubAssembler::LoadElementsKind(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSArray(list),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDoubleElementsKind_TNode_Int32T(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable_Int32T::value(&raw const var_elements_kind),
                )),
                &raw mut if_double,
                &raw mut if_smiorobject,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut check_next);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut if_generic);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_generic);
        {
            let mut if_iterator_fn_not_callable = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_iterator_fn_not_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_iterator_fn_not_callable = rt::guard(&raw mut if_iterator_fn_not_callable);
            let mut if_iterator_is_null_or_undefined = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_iterator_is_null_or_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_iterator_is_null_or_undefined = rt::guard(&raw mut if_iterator_is_null_or_undefined);
            let mut throw_spread_error = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut throw_spread_error,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_spread_error = rt::guard(&raw mut throw_spread_error);
            let mut message_id = rt::room!(TypedCodeAssemblerVariable_Smi);
            TypedCodeAssemblerVariable_Smi::ctor(&raw mut message_id, &raw mut (*this).base.base_CodeAssembler);
            let _message_id = rt::guard(&raw mut message_id);
            let spread = maybe_spread;
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNullOrUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_JSAny(spread),
                )),
                &raw mut if_iterator_is_null_or_undefined,
                goto_hint::kNone,
            );
            let iterator_fn = TNode_Object::new_JSAny(CodeStubAssembler::GetProperty_TNode_Object(
                this as *mut CodeStubAssembler,
                context,
                spread,
                TNode_Object::new_ReadOnly_Symbol(CodeStubAssembler::IteratorSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
            ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsCallable(
                    this as *mut CodeStubAssembler,
                    iterator_fn,
                )),
                &raw mut if_iterator_fn_not_callable,
                goto_hint::kNone,
            );
            let list = CodeAssembler_CheckedNode_Object_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Object_TNode_JSAny_TNode_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::IterableToListMayPreserveHoles,
                    TNode_Object::new_Context(context),
                    spread,
                    iterator_fn,
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable_JSArray::op_assign(&raw mut var_js_array, list);
            TypedCodeAssemblerVariable_FixedArrayBase::op_assign(
                &raw mut var_elements,
                CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, TNode_JSObject::new_JSArray(list)),
            );
            TypedCodeAssemblerVariable_Int32T::op_assign(
                &raw mut var_elements_kind,
                CodeStubAssembler::LoadElementsKind(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_JSArray(list),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(TypedCodeAssemblerVariable_Int32T::value(&raw const var_elements_kind)),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        PACKED_DOUBLE_ELEMENTS as i32,
                    )),
                )),
                &raw mut if_smiorobject,
                &raw mut if_double,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_iterator_fn_not_callable);
            TypedCodeAssemblerVariable_Smi::op_assign(
                &raw mut message_id,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    message_template::kSpreadIteratorSymbolNonCallable,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut throw_spread_error);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_iterator_is_null_or_undefined);
            TypedCodeAssemblerVariable_Smi::op_assign(
                &raw mut message_id,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    message_template::kNotIterableNoSymbolLoad,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut throw_spread_error);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut throw_spread_error);
            CodeAssembler::CallRuntime_Object_TNode_Smi_TNode_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowSpreadArgError,
                TNode_Object::new_Context(context),
                TypedCodeAssemblerVariable_Smi::value(&raw const message_id),
                spread,
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_smiorobject);
        let length = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_JSArray(TypedCodeAssemblerVariable_JSArray::value(&raw const var_js_array)),
            offset_of!(JSArray, length_) as i32,
        );
        let elements = TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements);
        if !new_target.to_bool() {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_a4c0(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallVarargs,
                TNode_Object::new_Context(context),
                target,
                args_count,
                length,
                elements,
            );
        } else {
            CodeAssembler::TailCallBuiltin_TNode_JSAny_6192(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ConstructVarargs,
                TNode_Object::new_Context(context),
                target,
                *optional_TNode_Object::op_deref(&raw mut new_target),
                args_count,
                length,
                elements,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_double);
        let length = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_JSArray(TypedCodeAssemblerVariable_JSArray::value(&raw const var_js_array)),
                offset_of!(JSArray, length_) as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Uint32T(length),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0)),
            )),
            &raw mut if_smiorobject,
            goto_hint::kNone,
        );
        Self::CallOrConstructDoubleVarargs(
            this,
            target,
            new_target,
            CodeAssembler_CheckedNode_FixedArrayBase_1::to_TNode_FixedDoubleArray_FixedDoubleArray(
                &mut CodeAssembler::Cast_FixedArrayBase(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_FixedArrayBase::value(&raw const var_elements),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            length,
            args_count,
            context,
            TypedCodeAssemblerVariable_Int32T::value(&raw const var_elements_kind),
        );
    }

    pub unsafe fn CallReceiver_a848(this: *mut Self, id: Builtin, receiver: optional_TNode_JSAny) {
        let bitfield = CodeAssembler::UncheckedParameter_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            CallTrampoline_Baseline_CompactDescriptor::kBitField,
        );
        let argc = CodeAssembler::Signed_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32_BitField_u32_0_8(
                this as *mut CodeStubAssembler,
                bitfield,
            )),
        );
        let slot = CodeAssembler::ChangeUint32ToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Word32T::new_Uint32T(CodeStubAssembler::DecodeWord32_BitField_usize_8_24(
                this as *mut CodeStubAssembler,
                bitfield,
            )),
        );
        Self::CallReceiver_2213(this, id, argc, slot, receiver);
    }

    pub unsafe fn CallReceiver_f687(
        this: *mut Self,
        id: Builtin,
        argc: TNode_Int32T,
        slot: TNode_UintPtrT,
        maybe_receiver: optional_TNode_JSAny,
    ) {
        let target = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            CallTrampoline_BaselineDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd3fd.p() }),
        );
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        rt::large!(receiver, __Cr_function_fn_a1118);
        __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_cafb0(
            receiver,
            CallOrConstructBuiltinsAssembler_CallReceiver_f687_Lambda { this_: this, maybe_receiver, argc },
        );
        let _receiver = rt::guard(receiver);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            target,
            &mut rt::scoped(__Cr_function_fn_a1118::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
            slot,
        );
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            id,
            TNode_Object::new_Context(context),
            target,
            argc,
        );
    }

    pub unsafe fn CallReceiver_2213(
        this: *mut Self,
        id: Builtin,
        argc: TNode_Int32T,
        slot: TNode_UintPtrT,
        maybe_receiver: optional_TNode_JSAny,
    ) {
        let target = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            CallTrampoline_Baseline_CompactDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0685e.p() }),
        );
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        rt::large!(receiver, __Cr_function_fn_a1118);
        __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_e242b(
            receiver,
            CallOrConstructBuiltinsAssembler_CallReceiver_2213_Lambda { this_: this, maybe_receiver, argc },
        );
        let _receiver = rt::guard(receiver);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            target,
            &mut rt::scoped(__Cr_function_fn_a1118::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
            slot,
        );
        CodeAssembler::TailCallBuiltin_TNode_JSAny_TNode_Int32T(
            &raw mut (*this).base.base_CodeAssembler,
            id,
            TNode_Object::new_Context(context),
            target,
            argc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler_CallReceiver_2213_Lambda {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub maybe_receiver: optional_TNode_JSAny,
    pub argc: TNode_Int32T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler_CallReceiver_f687_Lambda {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub maybe_receiver: optional_TNode_JSAny,
    pub argc: TNode_Int32T,
}

impl CallOrConstructBuiltinsAssembler_CallReceiver_2213_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny {
        if (*this).maybe_receiver.to_bool() {
            *optional_TNode_JSAny::op_deref(&raw const (*this).maybe_receiver)
        } else {
            let mut args = rt::room!(CodeStubArguments);
            CodeStubArguments::ctor(&raw mut args, (*this).this_ as *mut CodeStubAssembler, (*this).argc);
            CodeStubArguments::GetReceiver(&raw const args)
        }
    }
}

impl CallOrConstructBuiltinsAssembler_CallReceiver_f687_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny {
        if (*this).maybe_receiver.to_bool() {
            *optional_TNode_JSAny::op_deref(&raw const (*this).maybe_receiver)
        } else {
            let mut args = rt::room!(CodeStubArguments);
            CodeStubArguments::ctor(&raw mut args, (*this).this_ as *mut CodeStubAssembler, (*this).argc);
            CodeStubArguments::GetReceiver(&raw const args)
        }
    }
}

impl Generate {
    pub unsafe fn CallWithArrayLike(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallWithArrayLikeAssembler);
        CallWithArrayLikeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithArrayLike".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            565,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallWithArrayLike);
        CallWithArrayLikeAssembler::GenerateCallWithArrayLikeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLikeAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallWithArrayLikeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithArrayLikeAssembler) { CallWithArrayLikeAssembler::dtor(this) }
}

impl CallWithArrayLikeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallWithArrayLikeImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallWithArrayLikeDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2d9af.p() }),
        );
        let new_target = optional_TNode_Object::new_nullopt_t(nullopt);
        let arguments_list = Self::Parameter_Object(
            this,
            CallWithArrayLikeDescriptor::kArgumentsList,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6b82f.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CallWithArrayLikeDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_285fb.p() }),
        );
        CallOrConstructBuiltinsAssembler::CallOrConstructWithArrayLike(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CallWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallWithArrayLike_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallWithArrayLike_WithFeedbackAssembler);
        CallWithArrayLike_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithArrayLike_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            574,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallWithArrayLike_WithFeedback);
        CallWithArrayLike_WithFeedbackAssembler::GenerateCallWithArrayLike_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLike_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallWithArrayLike_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithArrayLike_WithFeedbackAssembler) {
        CallWithArrayLike_WithFeedbackAssembler::dtor(this)
    }
}

impl CallWithArrayLike_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallWithArrayLike_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallWithArrayLike_WithFeedbackDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0722f.p() }),
        );
        let new_target = optional_TNode_Object::new_nullopt_t(nullopt);
        let arguments_list = Self::Parameter_Object(
            this,
            CallWithArrayLike_WithFeedbackDescriptor::kArgumentsList,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57139.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            CallWithArrayLike_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a22f3.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CallWithArrayLike_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44015.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, CallWithArrayLike_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallWithArrayLike_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2fb7.p() }),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_a1118);
            __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_9bd9c(
                t_1.p(),
                CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
                slot,
            );
        }
        CallOrConstructBuiltinsAssembler::CallOrConstructWithArrayLike(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda {
    pub receiver: TNode_JSAny,
}

impl CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny { (*this).receiver }
}

impl Generate {
    pub unsafe fn CallWithSpread(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallWithSpreadAssembler);
        CallWithSpreadAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            587,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallWithSpread);
        CallWithSpreadAssembler::GenerateCallWithSpreadImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadAssembler) { CallWithSpreadAssembler::dtor(this) }
}

impl CallWithSpreadAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallWithSpreadImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallWithSpreadDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f1e50.p() }),
        );
        let new_target = optional_TNode_Object::new_nullopt_t(nullopt);
        let spread = Self::Parameter_JSAny(
            this,
            CallWithSpreadDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f50ea.p() }),
        );
        let args_count = Self::UncheckedParameter_Int32T(this, CallWithSpreadDescriptor::kArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            CallWithSpreadDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c10a.p() }),
        );
        CallOrConstructBuiltinsAssembler::CallOrConstructWithSpread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallWithSpreadDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithSpreadDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallWithSpreadDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallWithSpread_Baseline(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallWithSpread_BaselineAssembler);
        CallWithSpread_BaselineAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            596,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallWithSpread_Baseline);
        CallWithSpread_BaselineAssembler::GenerateCallWithSpread_BaselineImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpread_BaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallWithSpread_BaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpread_BaselineAssembler) { CallWithSpread_BaselineAssembler::dtor(this) }
}

impl CallWithSpread_BaselineAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallWithSpread_BaselineImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallWithSpread_BaselineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a20b9.p() }),
        );
        let new_target = optional_TNode_Object::new_nullopt_t(nullopt);
        let spread = Self::Parameter_JSAny(
            this,
            CallWithSpread_BaselineDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b2a4.p() }),
        );
        let args_count = Self::UncheckedParameter_Int32T(this, CallWithSpread_BaselineDescriptor::kArgumentsCount);
        let context = CodeStubAssembler::LoadContextFromBaseline(&raw mut (*this).base.base);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(&raw mut (*this).base.base);
        let slot = Self::UncheckedParameter_UintPtrT(this, CallWithSpread_BaselineDescriptor::kSlot);
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, args_count);
        {
            rt::large_temp!(t_1, __Cr_function_fn_a1118);
            __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_6a24d(
                t_1.p(),
                CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda { args },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
                slot,
            );
        }
        CallOrConstructBuiltinsAssembler::CallOrConstructWithSpread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithSpread_BaselineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallWithSpread_BaselineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallWithSpread_BaselineDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda {
    pub args: CodeStubArguments,
}

impl CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny { CodeStubArguments::GetReceiver(&raw const (*this).args) }
}

impl Generate {
    pub unsafe fn CallWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallWithSpread_WithFeedbackAssembler);
        CallWithSpread_WithFeedbackAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            611,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallWithSpread_WithFeedback);
        CallWithSpread_WithFeedbackAssembler::GenerateCallWithSpread_WithFeedbackImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpread_WithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallWithSpread_WithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpread_WithFeedbackAssembler) {
        CallWithSpread_WithFeedbackAssembler::dtor(this)
    }
}

impl CallWithSpread_WithFeedbackAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallWithSpread_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallWithSpread_WithFeedbackDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_713de.p() }),
        );
        let new_target = optional_TNode_Object::new_nullopt_t(nullopt);
        let spread = Self::Parameter_JSAny(
            this,
            CallWithSpread_WithFeedbackDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aa38c.p() }),
        );
        let args_count = Self::UncheckedParameter_Int32T(this, CallWithSpread_WithFeedbackDescriptor::kArgumentsCount);
        let context = Self::Parameter_Context(
            this,
            CallWithSpread_WithFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cdf50.p() }),
        );
        let feedback_vector = Self::Parameter_FeedbackVector(
            this,
            CallWithSpread_WithFeedbackDescriptor::kFeedbackVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_733cf.p() }),
        );
        let slot = Self::UncheckedParameter_UintPtrT(this, CallWithSpread_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallWithSpread_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7194a.p() }),
        );
        {
            rt::large_temp!(t_1, __Cr_function_fn_a1118);
            __Cr_function_fn_a1118::__Cr_ctor_Lambda_void_Lambda_647_6dc5e(
                t_1.p(),
                CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_FeedbackVector(feedback_vector),
                slot,
            );
        }
        CallOrConstructBuiltinsAssembler::CallOrConstructWithSpread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_FeedbackVector {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode_UintPtrT {
        CodeAssembler::UncheckedParameter_UintPtrT(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda {
    pub receiver: TNode_JSAny,
}

impl CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSAny { (*this).receiver }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn GetCompatibleReceiver(
        this: *mut Self,
        receiver: TNode_JSReceiver,
        signature: TNode_HeapObject,
        context: TNode_Context,
    ) -> TNode_JSReceiver {
        let mut var_holder = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor_TNode_HeapObject(
            &raw mut var_holder,
            TNode_HeapObject::new_JSReceiver(receiver),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_holder = rt::guard(&raw mut var_holder);
        let mut holder_loop = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut holder_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_holder as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _holder_loop = rt::guard(&raw mut holder_loop);
        let mut holder_found = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut holder_found,
            &raw mut (*this).base.base_CodeAssembler,
            &raw mut var_holder as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _holder_found = rt::guard(&raw mut holder_found);
        let mut holder_next = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut holder_next,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _holder_next = rt::guard(&raw mut holder_next);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut holder_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut holder_loop);
        {
            // Find the template to compare against the {signature}. We don't
            // bother checking that the template is a FunctionTemplateInfo here,
            // but instead do that as part of the template loop below. The only
            // thing we care about is that the template is actually a HeapObject.
            let holder = TypedCodeAssemblerVariable_HeapObject::value(&raw const var_holder);
            let mut var_template = rt::room!(TypedCodeAssemblerVariable_HeapObject);
            TypedCodeAssemblerVariable_HeapObject::ctor_TNode_HeapObject(
                &raw mut var_template,
                TNode_HeapObject::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, holder)),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_template = rt::guard(&raw mut var_template);
            let mut template_map_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut template_map_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_template as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _template_map_loop = rt::guard(&raw mut template_map_loop);
            let mut template_loop = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut template_loop,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_template as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _template_loop = rt::guard(&raw mut template_loop);
            let mut template_from_closure = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut template_from_closure,
                &raw mut (*this).base.base_CodeAssembler,
                &raw mut var_template as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _template_from_closure = rt::guard(&raw mut template_from_closure);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut template_map_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut template_map_loop);
            // Load the constructor field from the current map (in the
            // {var_template} variable), and see if that is a HeapObject.
            // If it's a Smi then it is non-instance prototype on some
            // initial map, which cannot be the case for API instances.
            let constructor = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const var_template),
                offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(constructor),
                )),
                &raw mut holder_next,
                goto_hint::kNone,
            );
            // Now there are three cases for {constructor} that we care
            // about here:
            //
            //  1. {constructor} is a JSFunction, and we can load the template
            //     from its SharedFunctionInfo::function_data field (which
            //     may not actually be a FunctionTemplateInfo).
            //  2. {constructor} is a Map, in which case it's not a constructor
            //     but a back-pointer and we follow that.
            //  3. {constructor} is a FunctionTemplateInfo (or some other
            //     HeapObject), in which case we can directly use that for
            //     the template loop below (non-FunctionTemplateInfo objects
            //     will be ruled out there).
            //
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut var_template,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    constructor,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let template_type = CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const var_template),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSFunctionInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(template_type),
                )),
                &raw mut template_from_closure,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsMapInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode_Int32T::new_Uint16T(template_type),
                )),
                &raw mut template_map_loop,
                &raw mut template_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut template_from_closure);
            // The first case from above, where we load the template from the
            // SharedFunctionInfo of the closure. We only check that the
            // SharedFunctionInfo::function_data is a HeapObject and blindly
            // use that as a template, since a non-FunctionTemplateInfo objects
            // will be ruled out automatically by the template loop below.
            let template_shared = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const var_template),
                offset_of!(JSFunction, shared_function_info_) as i32,
            );
            let template_data = TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoUntrustedFunctionData(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                template_shared,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode_MaybeObject::new_Object(template_data),
                )),
                &raw mut holder_next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut var_template,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base_CodeAssembler,
                    template_data,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut template_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut template_loop);
            // This loop compares the template to the expected {signature},
            // following the chain of parent templates until it hits the
            // end, in which case we continue with the next holder (the
            // hidden prototype) if there's any.
            let current = TypedCodeAssemblerVariable_HeapObject::value(&raw const var_template);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode_0ae0::new_HeapObject(current),
                    TNode_0ae0::new_HeapObject(signature),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b949.p() }),
                )),
                &raw mut holder_found,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFunctionTemplateInfoMap(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_Map(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, current)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_151b9.p() }),
                )),
                &raw mut holder_next,
                goto_hint::kNone,
            );
            let current_rare = CodeStubAssembler::LoadObjectField_HeapObject(
                this as *mut CodeStubAssembler,
                current,
                offset_of!(FunctionTemplateInfo, rare_data_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode_Object::new_HeapObject(current_rare),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97840.p() }),
                )),
                &raw mut holder_next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut var_template,
                CodeStubAssembler::LoadObjectField_HeapObject(
                    this as *mut CodeStubAssembler,
                    current_rare,
                    offset_of!(FunctionTemplateRareData, parent_template_) as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut template_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut holder_next);
            // Continue with the hidden prototype of the {holder} if it is a
            // JSGlobalProxy (the hidden prototype can either be null or a
            // JSObject in that case), or throw an illegal invocation exception,
            // since the receiver did not pass the {signature} check.
            let holder_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, holder);
            TypedCodeAssemblerVariable_HeapObject::op_assign(
                &raw mut var_holder,
                TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                    this as *mut CodeStubAssembler,
                    holder_map,
                )),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSGlobalProxyMap(
                    this as *mut CodeStubAssembler,
                    holder_map,
                )),
                &raw mut holder_loop,
                goto_hint::kNone,
            );
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kIllegalInvocation,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut holder_found);
        CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_HeapObject(
            &raw mut (*this).base.base_CodeAssembler,
            TypedCodeAssemblerVariable_HeapObject::value(&raw const var_holder),
            rt::EMPTY.as_ptr(),
        ))
    }

    // static
    #[inline]
    pub unsafe fn IsAccessCheckRequired(mode: CallOrConstructBuiltinsAssembler_CallFunctionTemplateMode) -> bool {
        match mode {
            call_or_construct_builtins_assembler_call_function_template_mode::kGeneric
            | call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccess
            | call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccessAndCompatibleReceiver => {
                return true;
            }
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckCompatibleReceiver => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    // This calls an API callback by passing a {FunctionTemplateInfo},
    // does appropriate access and compatible receiver checks.
    pub unsafe fn CallFunctionTemplate(
        this: *mut Self,
        mode: CallOrConstructBuiltinsAssembler_CallFunctionTemplateMode,
        function_template_info: TNode_FunctionTemplateInfo,
        argc: TNode_Int32T,
        mut context: TNode_Context,
        topmost_script_having_context: TNode_Object,
    ) {
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, this as *mut CodeStubAssembler, argc);
        let mut throw_illegal_invocation = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut throw_illegal_invocation,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_illegal_invocation = rt::guard(&raw mut throw_illegal_invocation);
        // For API callbacks the receiver is always a JSReceiver (since
        // they are treated like sloppy mode functions). We might need
        // to perform access checks in the current {context}, depending
        // on whether the "needs access check" bit is set on the receiver
        // _and_ the {function_template_info} doesn't have the "accepts
        // any receiver" bit set.
        let mut receiver =
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSReceiver_JSReceiver(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubArguments::GetReceiver(&raw const args),
                rt::EMPTY.as_ptr(),
            ));
        if Self::IsAccessCheckRequired(mode) {
            let receiver_map =
                CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, TNode_HeapObject::new_JSReceiver(receiver));
            let mut receiver_needs_access_check = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut receiver_needs_access_check,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _receiver_needs_access_check = rt::guard(&raw mut receiver_needs_access_check);
            let mut receiver_done = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut receiver_done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _receiver_done = rt::guard(&raw mut receiver_done);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_3_1_u8(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Int32T(CodeStubAssembler::LoadMapBitField(
                        this as *mut CodeStubAssembler,
                        receiver_map,
                    )),
                )),
                &raw mut receiver_done,
                goto_hint::kNone,
            );
            let function_template_info_flags = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode_HeapObject::new_FunctionTemplateInfo(function_template_info),
                offset_of!(FunctionTemplateInfo, flag_) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_6_1(
                    this as *mut CodeStubAssembler,
                    TNode_Word32T::new_Uint32T(function_template_info_flags),
                )),
                &raw mut receiver_done,
                &raw mut receiver_needs_access_check,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut receiver_needs_access_check);
            CodeAssembler::CallRuntime_Object_TNode_JSReceiver(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kAccessCheck,
                TNode_Object::new_Context(context),
                receiver,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut receiver_done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut receiver_done);
        }
        // Figure out the API holder for the {receiver} depending on the
        // {mode} and the signature on the {function_template_info}.
        let mut holder = TNode_JSReceiver::new();
        match mode {
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccess => {
                // We did the access check (including the ToObject) above, so
                // {receiver} is a JSReceiver at this point, and we don't need
                // to perform any "compatible receiver check", so {holder} is
                // actually the {receiver}.
                holder = receiver;
            }
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccessAndCompatibleReceiver
            | call_or_construct_builtins_assembler_call_function_template_mode::kCheckCompatibleReceiver => {
                // The {function_template_info} has a signature, so look for a compatible
                // holder in the receiver's hidden prototype chain.
                let mut signature = CodeStubAssembler::LoadObjectField_HeapObject(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_FunctionTemplateInfo(function_template_info),
                    offset_of!(FunctionTemplateInfo, signature_) as i32,
                );
                // TODO(ishell, http://crbug.com/326505377): rename to
                // CheckCompatibleReceiverOrThrow().
                holder = Self::GetCompatibleReceiver(this, receiver, signature, context);
            }
            call_or_construct_builtins_assembler_call_function_template_mode::kGeneric => {
                // If the {function_template_info} doesn't specify any signature, we
                // just use the receiver as the holder for the API callback, otherwise
                // we need to look for a compatible holder in the receiver's hidden
                // prototype chain.
                let mut signature = CodeStubAssembler::LoadObjectField_HeapObject(
                    this as *mut CodeStubAssembler,
                    TNode_HeapObject::new_FunctionTemplateInfo(function_template_info),
                    offset_of!(FunctionTemplateInfo, signature_) as i32,
                );
                {
                    rt::large_temp!(t_1, __Cr_function_fn_f13ba);
                    rt::large_temp!(t_2, __Cr_function_fn_f13ba);
                    holder = CodeStubAssembler::Select_JSReceiver(
                        this as *mut CodeStubAssembler,
                        CodeStubAssembler::IsUndefined(
                            this as *mut CodeStubAssembler,
                            TNode_Object::new_HeapObject(signature),
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_cbc5d.p(),
                            }),
                        ),
                        {
                            __Cr_function_fn_f13ba::__Cr_ctor_Lambda_void_Lambda_647_69de4(
                                t_1.p(),
                                CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822 {
                                    receiver: &raw mut receiver,
                                },
                            );
                            t_1.live()
                        },
                        {
                            __Cr_function_fn_f13ba::__Cr_ctor_Lambda_void_Lambda_647_07eda(
                                t_2.p(),
                                CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823 {
                                    this_: this,
                                    receiver: &raw mut receiver,
                                    signature: &raw mut signature,
                                    context: &raw mut context,
                                },
                            );
                            t_2.live()
                        },
                        branch_hint::kNone,
                    );
                }
            }
            _ => {}
        }
        let callback_data = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_FunctionTemplateInfo(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data_) as i32,
        );
        // If the function doesn't have an associated C++ code to execute, just
        // return the receiver as would an empty function do (see
        // HandleApiCallHelper).
        {
            let mut if_continue = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_continue,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_continue = rt::guard(&raw mut if_continue);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTheHole(
                    this as *mut CodeStubAssembler,
                    callback_data,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8a91.p() }),
                )),
                &raw mut if_continue,
                goto_hint::kNone,
            );
            CodeStubArguments::PopAndReturn(&raw mut args, TNode_JSAny::new_JSReceiver(receiver));
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut if_continue);
        }
        // Perform the actual API callback invocation via CallApiCallback.
        match mode {
            call_or_construct_builtins_assembler_call_function_template_mode::kGeneric => {
                CodeAssembler::TailCallBuiltin_TNode_Int32T_1f64(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallApiCallbackGeneric,
                    TNode_Object::new_Context(context),
                    CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        CodeStubArguments::GetLengthWithoutReceiver(&raw const args),
                    ),
                    topmost_script_having_context,
                    function_template_info,
                );
            }
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccess
            | call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccessAndCompatibleReceiver
            | call_or_construct_builtins_assembler_call_function_template_mode::kCheckCompatibleReceiver => {
                let callback_address = CodeStubAssembler::LoadFunctionTemplateInfoJsCallbackPtr(
                    this as *mut CodeStubAssembler,
                    function_template_info,
                );
                CodeAssembler::TailCallBuiltin_TNode_RawPtrT_9796(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallApiCallbackOptimized,
                    TNode_Object::new_Context(context),
                    callback_address,
                    CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        CodeStubArguments::GetLengthWithoutReceiver(&raw const args),
                    ),
                    function_template_info,
                );
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822 {
    pub receiver: *mut TNode_JSReceiver,
}

impl CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSReceiver { *(*this).receiver }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823 {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub receiver: *mut TNode_JSReceiver,
    pub signature: *mut TNode_HeapObject,
    pub context: *mut TNode_Context,
}

impl CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode_JSReceiver {
        CallOrConstructBuiltinsAssembler::GetCompatibleReceiver(
            (*this).this_,
            *(*this).receiver,
            *(*this).signature,
            *(*this).context,
        )
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_Generic(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallFunctionTemplate_GenericAssembler);
        CallFunctionTemplate_GenericAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_Generic".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            865,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallFunctionTemplate_Generic);
        CallFunctionTemplate_GenericAssembler::GenerateCallFunctionTemplate_GenericImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplate_GenericAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallFunctionTemplate_GenericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplate_GenericAssembler) {
        CallFunctionTemplate_GenericAssembler::dtor(this)
    }
}

impl CallFunctionTemplate_GenericAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallFunctionTemplate_GenericImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CallFunctionTemplateGenericDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f68b2.p() }),
        );
        let function_template_info = Self::UncheckedParameter_FunctionTemplateInfo(
            this,
            CallFunctionTemplateGenericDescriptor::kFunctionTemplateInfo,
        );
        let argc = Self::UncheckedParameter_Int32T(this, CallFunctionTemplateGenericDescriptor::kArgumentsCount);
        // This builtin is called from IC where the topmost script-having context is
        // known precisely and from Builtin::kHandleApiCallOrConstruct where the
        // caller context is not guranteed to be known.
        let topmost_script_having_context = Self::Parameter_Object(
            this,
            CallFunctionTemplateGenericDescriptor::kTopmostScriptHavingContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_decd4.p() }),
        );
        CallOrConstructBuiltinsAssembler::CallFunctionTemplate(
            this as *mut CallOrConstructBuiltinsAssembler,
            call_or_construct_builtins_assembler_call_function_template_mode::kGeneric,
            function_template_info,
            argc,
            context,
            topmost_script_having_context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_FunctionTemplateInfo(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptor_ParameterIndices,
    ) -> TNode_FunctionTemplateInfo {
        CodeAssembler::UncheckedParameter_FunctionTemplateInfo(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccess(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallFunctionTemplate_CheckAccessAssembler);
        CallFunctionTemplate_CheckAccessAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_CheckAccess".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            880,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::CallFunctionTemplate_CheckAccess);
        CallFunctionTemplate_CheckAccessAssembler::GenerateCallFunctionTemplate_CheckAccessImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplate_CheckAccessAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallFunctionTemplate_CheckAccessAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplate_CheckAccessAssembler) {
        CallFunctionTemplate_CheckAccessAssembler::dtor(this)
    }
}

impl CallFunctionTemplate_CheckAccessAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallFunctionTemplate_CheckAccessImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CallFunctionTemplateDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4d1d4.p() }),
        );
        let function_template_info =
            Self::UncheckedParameter_FunctionTemplateInfo(this, CallFunctionTemplateDescriptor::kFunctionTemplateInfo);
        let argc = Self::UncheckedParameter_Int32T(this, CallFunctionTemplateDescriptor::kArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        CallOrConstructBuiltinsAssembler::CallFunctionTemplate(
            this as *mut CallOrConstructBuiltinsAssembler,
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccess,
            function_template_info,
            argc,
            context,
            TNode_Object::new_Context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_FunctionTemplateInfo(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode_FunctionTemplateInfo {
        CodeAssembler::UncheckedParameter_FunctionTemplateInfo(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckCompatibleReceiver(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallFunctionTemplate_CheckCompatibleReceiverAssembler);
        CallFunctionTemplate_CheckCompatibleReceiverAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_CheckCompatibleReceiver".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            895,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CallFunctionTemplate_CheckCompatibleReceiver,
        );
        CallFunctionTemplate_CheckCompatibleReceiverAssembler::GenerateCallFunctionTemplate_CheckCompatibleReceiverImpl(
            &raw mut assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplate_CheckCompatibleReceiverAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallFunctionTemplate_CheckCompatibleReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplate_CheckCompatibleReceiverAssembler) {
        CallFunctionTemplate_CheckCompatibleReceiverAssembler::dtor(this)
    }
}

impl CallFunctionTemplate_CheckCompatibleReceiverAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallFunctionTemplate_CheckCompatibleReceiverImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CallFunctionTemplateDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_33017.p() }),
        );
        let function_template_info =
            Self::UncheckedParameter_FunctionTemplateInfo(this, CallFunctionTemplateDescriptor::kFunctionTemplateInfo);
        let argc = Self::UncheckedParameter_Int32T(this, CallFunctionTemplateDescriptor::kArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        CallOrConstructBuiltinsAssembler::CallFunctionTemplate(
            this as *mut CallOrConstructBuiltinsAssembler,
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckCompatibleReceiver,
            function_template_info,
            argc,
            context,
            TNode_Object::new_Context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_FunctionTemplateInfo(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode_FunctionTemplateInfo {
        CodeAssembler::UncheckedParameter_FunctionTemplateInfo(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccessAndCompatibleReceiver(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler);
        CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_CheckAccessAndCompatibleReceiver".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            910,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut assembler.base.base,
            builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver,
        );
        CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler::GenerateCallFunctionTemplate_CheckAccessAndCompatibleReceiverImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler) {
        CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler::dtor(this)
    }
}

impl CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateCallFunctionTemplate_CheckAccessAndCompatibleReceiverImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            CallFunctionTemplateDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1b91.p() }),
        );
        let function_template_info =
            Self::UncheckedParameter_FunctionTemplateInfo(this, CallFunctionTemplateDescriptor::kFunctionTemplateInfo);
        let argc = Self::UncheckedParameter_Int32T(this, CallFunctionTemplateDescriptor::kArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        CallOrConstructBuiltinsAssembler::CallFunctionTemplate(
            this as *mut CallOrConstructBuiltinsAssembler,
            call_or_construct_builtins_assembler_call_function_template_mode::kCheckAccessAndCompatibleReceiver,
            function_template_info,
            argc,
            context,
            TNode_Object::new_Context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_FunctionTemplateInfo(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode_FunctionTemplateInfo {
        CodeAssembler::UncheckedParameter_FunctionTemplateInfo(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn HandleApiCallOrConstruct(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(HandleApiCallOrConstructAssembler);
        HandleApiCallOrConstructAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"HandleApiCallOrConstruct".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            924,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::HandleApiCallOrConstruct);
        HandleApiCallOrConstructAssembler::GenerateHandleApiCallOrConstructImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleApiCallOrConstructAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl rt::Destroy for HandleApiCallOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleApiCallOrConstructAssembler) { HandleApiCallOrConstructAssembler::dtor(this) }
}

impl HandleApiCallOrConstructAssembler {
    pub unsafe fn GenerateHandleApiCallOrConstructImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            JSTrampolineDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2f8c.p() }),
        );
        let new_target = Self::Parameter_Object(
            this,
            JSTrampolineDescriptor::kNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7ebce.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            JSTrampolineDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f16a.p() }),
        );
        let argc = Self::UncheckedParameter_Int32T(this, JSTrampolineDescriptor::kActualArgumentsCount);
        let dispatch_handle = Self::UncheckedParameter_JSDispatchHandleT(this, JSTrampolineDescriptor::kDispatchHandle);
        let mut if_call = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_call,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_call = rt::guard(&raw mut if_call);
        let mut if_construct = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_construct,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_construct = rt::guard(&raw mut if_construct);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57244.p() }),
            )),
            &raw mut if_call,
            &raw mut if_construct,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_call);
        let shared = TorqueGeneratedExportedMacrosAssembler::LoadJSFunctionSharedFunctionInfo(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base.base_CodeAssembler,
                target,
                rt::EMPTY.as_ptr(),
            )),
        );
        let function_template_info =
            CodeAssembler_CheckedNode_Object_1::to_TNode_FunctionTemplateInfo_FunctionTemplateInfo(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoUntrustedFunctionData(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        shared,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
        // The topmost script-having context is not guaranteed to be equal to
        // current context at this point. For example, if target function was
        // called via Function.prototype.call or other similar builtins, or if it
        // was called directly from C++ via Execution::Call*(). So we pass
        // kNoContext in order to ensure that Isolate::GetIncumbentContext()
        // does the right thing (by taking a slow path).
        let topmost_script_having_context =
            TNode_Object::new_Smi(CodeStubAssembler::NoContextConstant(&raw mut (*this).base.base));
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        CodeAssembler::TailCallBuiltin_aba5(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunctionTemplate_Generic,
            TNode_Object::new_Context(context),
            function_template_info,
            argc,
            topmost_script_having_context,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_construct);
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        CodeAssembler::TailCallJSBuiltin(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::HandleApiConstruct,
            TNode_Object::new_Context(context),
            TNode_Object::new_JSAny(target),
            new_target,
            argc,
            dispatch_handle,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::ctor(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_JSDispatchHandleT(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
    ) -> TNode_JSDispatchHandleT {
        CodeAssembler::UncheckedParameter_JSDispatchHandleT(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for CallOrConstructBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallOrConstructBuiltinsAssembler) { CallOrConstructBuiltinsAssembler::dtor(this) }
}

impl CallOrConstructBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}

pub type CallOrConstructBuiltinsAssembler_CallFunctionTemplateMode = u8;
pub mod call_or_construct_builtins_assembler_call_function_template_mode {
    pub const kGeneric: u8 = 0;
    pub const kCheckAccess: u8 = 1;
    pub const kCheckCompatibleReceiver: u8 = 2;
    pub const kCheckAccessAndCompatibleReceiver: u8 = 3;
}
