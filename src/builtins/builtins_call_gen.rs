// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-call-gen.cc, src/builtins/builtins-call-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{
    BitField_bool_3_1_u8, BitField_bool_6_1, BitField_u32_0_8, base_kMask_65ab0, base_kShift_185f4, base_kShift_20d63,
};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::{Builtin, Builtins, Generate, builtins_call_or_construct_mode};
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
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_FixedArrayBase, PhiMachineRepresentationOf_HeapObject,
    PhiMachineRepresentationOf_JSArray, PhiMachineRepresentationOf_JSReceiver, PhiMachineRepresentationOf_Smi,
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
    BoolT, Int32T, IntegralT, JSDispatchHandleT, PhiMachineRepresentationOf, RawPtrT, TNode,
    TNode_Union_FeedbackVector_Undefined, Uint16T, Uint32T, UintPtrT, Word32T,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{JSParameterCount, branch_hint, call_api_callback_mode, convert_receiver_mode, goto_hint};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    TypedCodeAssemblerVariable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::arguments::JSArgumentsObject;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::{
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
    LAST_FAST_ELEMENTS_KIND, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData};
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::runtime::runtime::Runtime;
use rt::offset_of;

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

    /// TODO(cbruni): Try reusing code between builtin versions to avoid binary
    /// overhead.
    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        // TODO(cbruni): Try reusing code between builtin versions to avoid binary
        // overhead.
        rt::local!(assembler, Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler);
        Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNullOrUndefined_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            101,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact,
        );
        Call_ReceiverIsNullOrUndefined_Baseline_CompactAssembler::GenerateCall_ReceiverIsNullOrUndefined_Baseline_CompactImpl(assembler);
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
        // TODO(cbruni): Try reusing code between builtin versions to avoid binary
        // overhead.
    }

    pub unsafe fn GenerateCall_ReceiverIsNullOrUndefined_Baseline_CompactImpl(this: *mut Self) {
        let receiver = CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base);
        CallOrConstructBuiltinsAssembler::CallReceiver_a848(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_224b1::<ReadOnly<Undefined>>(receiver),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsNullOrUndefined_BaselineAssembler);
        Call_ReceiverIsNullOrUndefined_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNullOrUndefined_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            107,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNullOrUndefined_Baseline,
        );
        Call_ReceiverIsNullOrUndefined_BaselineAssembler::GenerateCall_ReceiverIsNullOrUndefined_BaselineImpl(
            assembler,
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
        let argc = Self::UncheckedParameter::<Int32T>(this, CallTrampoline_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallTrampoline_BaselineDescriptor::kSlot);
        let receiver = CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base);
        CallOrConstructBuiltinsAssembler::CallReceiver_f687(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            argc,
            slot,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_T_389_224b1::<ReadOnly<Undefined>>(receiver),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler);
        Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            116,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact,
        );
        Call_ReceiverIsNotNullOrUndefined_Baseline_CompactAssembler::GenerateCall_ReceiverIsNotNullOrUndefined_Baseline_CompactImpl(assembler);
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsNotNullOrUndefined_BaselineAssembler);
        Call_ReceiverIsNotNullOrUndefined_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_Baseline,
        );
        Call_ReceiverIsNotNullOrUndefined_BaselineAssembler::GenerateCall_ReceiverIsNotNullOrUndefined_BaselineImpl(
            assembler,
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
        let argc = Self::UncheckedParameter::<Int32T>(this, CallTrampoline_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallTrampoline_BaselineDescriptor::kSlot);
        CallOrConstructBuiltinsAssembler::CallReceiver_f687(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            argc,
            slot,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline_Compact(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsAny_Baseline_CompactAssembler);
        Call_ReceiverIsAny_Baseline_CompactAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsAny_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsAny_Baseline_Compact,
        );
        Call_ReceiverIsAny_Baseline_CompactAssembler::GenerateCall_ReceiverIsAny_Baseline_CompactImpl(assembler);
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
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsAny_BaselineAssembler);
        Call_ReceiverIsAny_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsAny_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            133,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::Call_ReceiverIsAny_Baseline);
        Call_ReceiverIsAny_BaselineAssembler::GenerateCall_ReceiverIsAny_BaselineImpl(assembler);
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
        let argc = Self::UncheckedParameter::<Int32T>(this, CallTrampoline_BaselineDescriptor::kActualArgumentsCount);
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallTrampoline_BaselineDescriptor::kSlot);
        CallOrConstructBuiltinsAssembler::CallReceiver_f687(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsAny,
            argc,
            slot,
            __Cr_optional_15d95::<TNode<JSAny>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallTrampoline_BaselineDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler);
        Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNullOrUndefined_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            140,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNullOrUndefined_WithFeedback,
        );
        Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler::GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl(
            assembler,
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
        let argc =
            Self::UncheckedParameter::<Int32T>(this, CallTrampoline_WithFeedbackDescriptor::kActualArgumentsCount);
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
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallTrampoline_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ebf23.p() }),
        );
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSAny>>);
            __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_8a4ec(t_1.p(), Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda { receiver });
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
                slot,
            );
        }
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Int32T>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
    pub receiver: TNode<JSAny>,
}

impl
    Call_ReceiverIsNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNullOrUndefined_WithFeedbackImpl_Lambda
{
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> { (*this).receiver }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler);
        Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            154,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_WithFeedback,
        );
        Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler::GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl(assembler);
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
        let argc =
            Self::UncheckedParameter::<Int32T>(this, CallTrampoline_WithFeedbackDescriptor::kActualArgumentsCount);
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
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallTrampoline_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f4ec.p() }),
        );
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSAny>>);
            __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_7efee(t_1.p(), Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda { receiver });
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
                slot,
            );
        }
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Int32T>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
    pub receiver: TNode<JSAny>,
}

impl Call_ReceiverIsNotNullOrUndefined_WithFeedbackAssembler_GenerateCall_ReceiverIsNotNullOrUndefined_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> { (*this).receiver }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_WithFeedback(state: *mut CodeAssemblerState) {
        rt::local!(assembler, Call_ReceiverIsAny_WithFeedbackAssembler);
        Call_ReceiverIsAny_WithFeedbackAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"Call_ReceiverIsAny_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            167,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::Call_ReceiverIsAny_WithFeedback);
        Call_ReceiverIsAny_WithFeedbackAssembler::GenerateCall_ReceiverIsAny_WithFeedbackImpl(assembler);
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
        let argc =
            Self::UncheckedParameter::<Int32T>(this, CallTrampoline_WithFeedbackDescriptor::kActualArgumentsCount);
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
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallTrampoline_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallTrampoline_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5223a.p() }),
        );
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSAny>>);
            __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_27cb6(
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
                TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
                slot,
            );
        }
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Int32T>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::Call_ReceiverIsAny,
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallTrampoline_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda {
    pub receiver: TNode<JSAny>,
}

impl Call_ReceiverIsAny_WithFeedbackAssembler_GenerateCall_ReceiverIsAny_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> { (*this).receiver }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn CallOrConstructWithArrayLike(
        this: *mut Self,
        target: TNode<JSAny>,
        mut new_target: __Cr_optional_15d95<TNode<Object>>,
        arguments_list: TNode<Object>,
        context: TNode<Context>,
    ) {
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_done = rt::guard(if_done);
        rt::local!(if_arguments, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_arguments,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_arguments = rt::guard(if_arguments);
        rt::local!(if_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_array, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_array = rt::guard(if_array);
        rt::local!(if_holey_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_holey_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_holey_array = rt::guard(if_holey_array);
        rt::local!(if_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_runtime = rt::guard(if_runtime);
        // Perform appropriate checks on {target} (and {new_target} first).
        if !new_target.__Cr_to_bool_const_b2e93() {
            // Check that {target} is Callable.
            rt::local!(if_target_callable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_target_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_target_callable = rt::guard(if_target_callable);
            rt::local!(if_target_not_callable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_target_not_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_target_not_callable = rt::guard(if_target_not_callable);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<JSAny>(target),
                )),
                if_target_not_callable,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        target,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                if_target_callable,
                if_target_not_callable,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_target_not_callable);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSAny, InternalizedString, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowTargetNonFunction,
                TNode::<Object>::new_T::<Context>(context),
                target,
                CodeAssembler::HeapConstantNoHole::<InternalizedString>(
                    &raw mut (*this).base.base_CodeAssembler,
                    FactoryBase::<Factory>::internal_Function_prototype_apply_string_750fe(Isolate::factory(
                        CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler),
                    )
                        as *mut FactoryBase<Factory>),
                ),
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_target_callable);
        } else {
            // Check that {target} is a Constructor.
            rt::local!(if_target_constructor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_target_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_target_constructor = rt::guard(if_target_constructor);
            rt::local!(if_target_not_constructor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_target_not_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_target_not_constructor = rt::guard(if_target_not_constructor);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<JSAny>(target),
                )),
                if_target_not_constructor,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsConstructor(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        target,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                if_target_constructor,
                if_target_not_constructor,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_target_not_constructor);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowNotConstructor,
                TNode::<Object>::new_T::<Context>(context),
                target,
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_target_constructor);
            // Check that {new_target} is a Constructor.
            rt::local!(if_new_target_constructor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_new_target_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_new_target_constructor = rt::guard(if_new_target_constructor);
            rt::local!(if_new_target_not_constructor, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_new_target_not_constructor,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_new_target_not_constructor = rt::guard(if_new_target_not_constructor);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(*__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(
                        &raw mut new_target,
                    )),
                )),
                if_new_target_not_constructor,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsConstructor(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut new_target),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                if_new_target_constructor,
                if_new_target_not_constructor,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_new_target_not_constructor);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowNotConstructor,
                TNode::<Object>::new_T::<Context>(context),
                *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut new_target),
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_new_target_constructor);
        }
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(arguments_list),
            )),
            if_runtime,
            goto_hint::kNone,
        );
        let arguments_list_map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            )),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        // Check if {arguments_list} is an (unmodified) arguments object.
        let sloppy_arguments_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::SLOPPY_ARGUMENTS_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(arguments_list_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(sloppy_arguments_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ff726.p() }),
            )),
            if_arguments,
            goto_hint::kNone,
        );
        let strict_arguments_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::STRICT_ARGUMENTS_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(arguments_list_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(strict_arguments_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_76c74.p() }),
            )),
            if_arguments,
            goto_hint::kNone,
        );
        // Check if {arguments_list} is a fast JSArray.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSArrayMap(
                this as *mut CodeStubAssembler,
                arguments_list_map,
            )),
            if_array,
            if_runtime,
            branch_hint::kNone,
        );
        rt::local!(var_elements, TypedCodeAssemblerVariable<FixedArrayBase>);
        TypedCodeAssemblerVariable::<FixedArrayBase>::ctor::<{ PhiMachineRepresentationOf_FixedArrayBase }>(
            var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(var_elements);
        rt::local!(var_length, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_length,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_length = rt::guard(var_length);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_array);
        let kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, arguments_list_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsElementsKindGreaterThan(
                this as *mut CodeStubAssembler,
                kind,
                LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
            )),
            if_runtime,
            goto_hint::kNone,
        );
        let js_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            ));
        // Try to extract the elements from a JSArray object.
        TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(
            var_elements,
            CodeStubAssembler::LoadElements(this as *mut CodeStubAssembler, js_object),
        );
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            var_length,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSObject>(js_object),
                    offset_of!(JSArray, length_) as i32,
                )),
            ),
        );
        // Holey arrays and double backing stores need special treatment.
        const { assert!(PACKED_SMI_ELEMENTS as i32 == 0) };
        const { assert!(HOLEY_SMI_ELEMENTS as i32 == 1) };
        const { assert!(PACKED_ELEMENTS as i32 == 2) };
        const { assert!(HOLEY_ELEMENTS as i32 == 3) };
        const { assert!(PACKED_DOUBLE_ELEMENTS as i32 == 4) };
        const { assert!(HOLEY_DOUBLE_ELEMENTS as i32 == 5) };
        const { assert!(LAST_FAST_ELEMENTS_KIND as i32 == HOLEY_DOUBLE_ELEMENTS as i32) };
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                &raw mut (*this).base.base_CodeAssembler,
                kind,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
            )),
            if_holey_array,
            if_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_holey_array);
        // For holey JSArrays we need to check that the array prototype chain
        // protector is intact and our prototype is the Array.prototype actually.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPrototypeInitialArrayPrototype(
                this as *mut CodeStubAssembler,
                context,
                arguments_list_map,
            )),
            if_runtime,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                this as *mut CodeStubAssembler,
            )),
            if_runtime,
            if_done,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_arguments);
        let js_arguments = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArgumentsObject_JSArgumentsObject(
            &mut CodeAssembler::Cast_T::<Object>(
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
            TNode::<JSObject>::new_T::<JSArgumentsObject>(js_arguments),
        );
        let elements_length = CodeStubAssembler::LoadFixedArrayBaseLength(this as *mut CodeStubAssembler, elements);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(length),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    elements_length,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94108.p() }),
            )),
            if_runtime,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(var_elements, elements);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            var_length,
            CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        length,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_runtime);
        // Ask the runtime to create the list (actually a FixedArray).
        TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(
            var_elements,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArrayBase(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kCreateListFromArrayLike,
                    TNode::<Object>::new_T::<Context>(context),
                    arguments_list,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            var_length,
            CodeStubAssembler::LoadFixedArrayBaseLengthAsUint32(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_done);
        // Tail call to the appropriate builtin (depending on whether we have
        // a {new_target} passed).
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_done);
        {
            rt::local!(if_not_double, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_not_double,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_double = rt::guard(if_not_double);
            rt::local!(if_double, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_double,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_double = rt::guard(if_double);
            let args_count =
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, JSParameterCount(0)); // args already on the stack
            let length = TypedCodeAssemblerVariable::<Uint32T>::value(var_length);
            {
                rt::local!(normalize_done, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    normalize_done,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _normalize_done = rt::guard(normalize_done);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(length),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            0,
                        )),
                    )),
                    normalize_done,
                    goto_hint::kNone,
                );
                // Make sure we don't accidentally pass along the
                // empty_fixed_double_array since the tailed-called stubs cannot handle
                // the normalization yet.
                TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(
                    var_elements,
                    TNode::<FixedArrayBase>::new_T::<ReadOnly<FixedArray>>(CodeStubAssembler::EmptyFixedArrayConstant(
                        this as *mut CodeStubAssembler,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, normalize_done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, normalize_done);
            }
            let elements = TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsFixedDoubleArray(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<HeapObject>::new_T::<FixedArrayBase>(elements),
                )),
                if_double,
                if_not_double,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_double);
            if !new_target.__Cr_to_bool_const_b2e93() {
                CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<
                    JSAny,
                    Int32T,
                    Uint32T,
                    FixedArrayBase,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallVarargs,
                    TNode::<Object>::new_T::<Context>(context),
                    target,
                    args_count,
                    length,
                    elements,
                );
            } else {
                CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
                    JSAny,
                    Object,
                    Int32T,
                    Uint32T,
                    FixedArrayBase,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::ConstructVarargs,
                    TNode::<Object>::new_T::<Context>(context),
                    target,
                    *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut new_target),
                    args_count,
                    length,
                    elements,
                );
            }
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_double);
            // Kind is hardcoded here because CreateListFromArrayLike will only
            // produce holey double arrays.
            Self::CallOrConstructDoubleVarargs(
                this,
                target,
                new_target,
                <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedDoubleArray(
                    &mut CodeAssembler::Cast_T::<FixedArrayBase>(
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

    /// Takes a FixedArray of doubles and creates a new FixedArray with those doubles
    /// boxed as HeapNumbers, then tail calls CallVarargs/ConstructVarargs depending
    /// on whether {new_target} was passed.
    pub unsafe fn CallOrConstructDoubleVarargs(
        this: *mut Self,
        target: TNode<JSAny>,
        mut new_target: __Cr_optional_15d95<TNode<Object>>,
        elements: TNode<FixedDoubleArray>,
        length: TNode<Uint32T>,
        args_count: TNode<Int32T>,
        context: TNode<Context>,
        kind: TNode<Int32T>,
    ) {
        let new_kind = PACKED_ELEMENTS;
        let barrier_mode = UPDATE_WRITE_BARRIER;
        let intptr_length = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(length),
        );
        // Allocate a new FixedArray of Objects.
        let new_elements =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    this as *mut CodeStubAssembler,
                    new_kind,
                    intptr_length,
                    <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                    __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // CopyFixedArrayElements does not distinguish between holey and packed for
        // its first argument, so we don't need to dispatch on {kind} here.
        CodeStubAssembler::internal_CopyFixedArrayElements_IntPtrT_ElementsKind_TNode_FixedArrayBase_ElementsKind__66291(this as *mut CodeStubAssembler, PACKED_DOUBLE_ELEMENTS, TNode::<FixedArrayBase>::new_T::<FixedDoubleArray>(elements), new_kind, TNode::<FixedArrayBase>::new_T::<FixedArray>(new_elements), intptr_length, intptr_length, barrier_mode);
        if !new_target.__Cr_to_bool_const_b2e93() {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Int32T, Uint32T, FixedArray>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallVarargs,
                TNode::<Object>::new_T::<Context>(context),
                target,
                args_count,
                length,
                new_elements,
            );
        } else {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
                JSAny,
                Object,
                Int32T,
                Uint32T,
                FixedArray,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ConstructVarargs,
                TNode::<Object>::new_T::<Context>(context),
                target,
                *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut new_target),
                args_count,
                length,
                new_elements,
            );
        }
    }

    pub unsafe fn CallOrConstructWithSpread(
        this: *mut Self,
        target: TNode<JSAny>,
        mut new_target: __Cr_optional_15d95<TNode<Object>>,
        maybe_spread: TNode<JSAny>,
        args_count: TNode<Int32T>,
        context: TNode<Context>,
    ) {
        rt::local!(if_smiorobject, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_smiorobject,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smiorobject = rt::guard(if_smiorobject);
        rt::local!(if_double, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_double, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _if_double = rt::guard(if_double);
        rt::local!(if_generic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_generic, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_generic = rt::guard(if_generic);
        rt::local!(var_js_array, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            var_js_array,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_js_array = rt::guard(var_js_array);
        rt::local!(var_elements, TypedCodeAssemblerVariable<FixedArrayBase>);
        TypedCodeAssemblerVariable::<FixedArrayBase>::ctor::<{ PhiMachineRepresentationOf_FixedArrayBase }>(
            var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(var_elements);
        rt::local!(var_elements_kind, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_elements_kind,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements_kind = rt::guard(var_elements_kind);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<JSAny>(maybe_spread),
            )),
            if_generic,
            goto_hint::kNone,
        );
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next = rt::guard(check_next);
            let spread =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_spread,
                    rt::EMPTY.as_ptr(),
                ));
            // TODO(ishell): unify checking code with CastFastJSArray() or
            // Cast<FastJSArrayForReadWithNoCustomIteration>() Torque macros.
            let spread_map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSAnyNotSmi>(spread),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSArrayMap(
                    this as *mut CodeStubAssembler,
                    spread_map,
                )),
                check_next,
                goto_hint::kNone,
            );
            let spread_array =
                <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<
                    JSAnyNotSmi,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    spread,
                    rt::EMPTY.as_ptr(),
                ));
            // Check that we have the original Array.prototype.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPrototypeInitialArrayPrototype(
                    this as *mut CodeStubAssembler,
                    context,
                    spread_map,
                )),
                if_generic,
                goto_hint::kNone,
            );
            // Check that there are no elements on the Array.prototype chain.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNoElementsProtectorCellInvalid(
                    this as *mut CodeStubAssembler,
                )),
                if_generic,
                goto_hint::kNone,
            );
            // Check that the Array.prototype hasn't been modified in a way that would
            // affect iteration.
            let protector_cell = CodeStubAssembler::ArrayIteratorProtectorConstant(this as *mut CodeStubAssembler);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::new_T::<PropertyCell>(protector_cell),
                        offset_of!(PropertyCell, value_) as i32,
                    )),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        Protectors::kProtectorInvalid,
                    )),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0971b.p() }),
                )),
                if_generic,
                goto_hint::kNone,
            );
            // The fast-path accesses the {spread} elements directly.
            let spread_kind = CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, spread_map);
            TypedCodeAssemblerVariable::<JSArray>::op_assign(var_js_array, spread_array);
            TypedCodeAssemblerVariable::<Int32T>::op_assign(var_elements_kind, spread_kind);
            TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(
                var_elements,
                CodeStubAssembler::LoadElements(
                    this as *mut CodeStubAssembler,
                    TNode::<JSObject>::new_T::<JSArray>(spread_array),
                ),
            );
            // Check elements kind of {spread}.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    HOLEY_ELEMENTS,
                )),
                if_smiorobject,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    LAST_FAST_ELEMENTS_KIND,
                )),
                if_double,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsElementsKindLessThanOrEqual(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
                )),
                if_smiorobject,
                if_generic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            rt::local!(if_fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_fast,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_fast = rt::guard(if_fast);
            rt::local!(check_next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                check_next,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _check_next_2 = rt::guard(check_next);
            let spread =
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base_CodeAssembler,
                    maybe_spread,
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::BranchIfFastIterableToListInterceptor(
                this as *mut CodeStubAssembler,
                spread,
                if_fast,
                check_next,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_fast);
            let list =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAnyNotSmi, Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        Runtime::kIterableToListWithInterceptor,
                        TNode::<Object>::new_T::<Context>(context),
                        spread,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<JSArray>::op_assign(var_js_array, list);
            TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(
                var_elements,
                CodeStubAssembler::LoadElements(
                    this as *mut CodeStubAssembler,
                    TNode::<JSObject>::new_T::<JSArray>(list),
                ),
            );
            TypedCodeAssemblerVariable::<Int32T>::op_assign(
                var_elements_kind,
                CodeStubAssembler::LoadElementsKind(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSArray>(list),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDoubleElementsKind_TNode_Int32T(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_elements_kind),
                )),
                if_double,
                if_smiorobject,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, check_next);
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_generic);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_generic);
        {
            rt::local!(if_iterator_fn_not_callable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_iterator_fn_not_callable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_iterator_fn_not_callable = rt::guard(if_iterator_fn_not_callable);
            rt::local!(if_iterator_is_null_or_undefined, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_iterator_is_null_or_undefined,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_iterator_is_null_or_undefined = rt::guard(if_iterator_is_null_or_undefined);
            rt::local!(throw_spread_error, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                throw_spread_error,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _throw_spread_error = rt::guard(throw_spread_error);
            rt::local!(message_id, TypedCodeAssemblerVariable<Smi>);
            TypedCodeAssemblerVariable::<Smi>::ctor::<{ PhiMachineRepresentationOf_Smi }>(
                message_id,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _message_id = rt::guard(message_id);
            let spread = maybe_spread;
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNullOrUndefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<JSAny>(spread),
                )),
                if_iterator_is_null_or_undefined,
                goto_hint::kNone,
            );
            let iterator_fn = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty_TNode_Object(
                this as *mut CodeStubAssembler,
                context,
                spread,
                TNode::<Object>::new_T::<ReadOnly<Symbol>>(CodeStubAssembler::IteratorSymbolConstant(
                    this as *mut CodeStubAssembler,
                )),
            ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsCallable(
                    this as *mut CodeStubAssembler,
                    iterator_fn,
                )),
                if_iterator_fn_not_callable,
                goto_hint::kNone,
            );
            let list =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSAny, Object, Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::IterableToListMayPreserveHoles,
                        TNode::<Object>::new_T::<Context>(context),
                        spread,
                        iterator_fn,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<JSArray>::op_assign(var_js_array, list);
            TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(
                var_elements,
                CodeStubAssembler::LoadElements(
                    this as *mut CodeStubAssembler,
                    TNode::<JSObject>::new_T::<JSArray>(list),
                ),
            );
            TypedCodeAssemblerVariable::<Int32T>::op_assign(
                var_elements_kind,
                CodeStubAssembler::LoadElementsKind(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<JSArray>(list),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_elements_kind)),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        PACKED_DOUBLE_ELEMENTS as i32,
                    )),
                )),
                if_smiorobject,
                if_double,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_iterator_fn_not_callable);
            TypedCodeAssemblerVariable::<Smi>::op_assign(
                message_id,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    message_template::kSpreadIteratorSymbolNonCallable,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, throw_spread_error);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_iterator_is_null_or_undefined);
            TypedCodeAssemblerVariable::<Smi>::op_assign(
                message_id,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    message_template::kNotIterableNoSymbolLoad,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, throw_spread_error);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, throw_spread_error);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<Smi, JSAny, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kThrowSpreadArgError,
                TNode::<Object>::new_T::<Context>(context),
                TypedCodeAssemblerVariable::<Smi>::value(message_id),
                spread,
            );
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_smiorobject);
        let length = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSArray>(TypedCodeAssemblerVariable::<JSArray>::value(var_js_array)),
            offset_of!(JSArray, length_) as i32,
        );
        let elements = TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements);
        if !new_target.__Cr_to_bool_const_b2e93() {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_1481::<JSAny, Int32T, Int32T, FixedArrayBase>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::CallVarargs,
                TNode::<Object>::new_T::<Context>(context),
                target,
                args_count,
                length,
                elements,
            );
        } else {
            CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1481::<
                JSAny,
                Object,
                Int32T,
                Int32T,
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::ConstructVarargs,
                TNode::<Object>::new_T::<Context>(context),
                target,
                *__Cr_optional_15d95::<TNode<Object>>::__Cr_op_deref_67575(&raw mut new_target),
                args_count,
                length,
                elements,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_double);
        let length = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSArray>(TypedCodeAssemblerVariable::<JSArray>::value(var_js_array)),
                offset_of!(JSArray, length_) as i32,
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(length),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_smiorobject,
            goto_hint::kNone,
        );
        Self::CallOrConstructDoubleVarargs(
            this,
            target,
            new_target,
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedDoubleArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
                rt::EMPTY.as_ptr(),
            )),
            length,
            args_count,
            context,
            TypedCodeAssemblerVariable::<Int32T>::value(var_elements_kind),
        );
    }

    pub unsafe fn CallReceiver_a848(this: *mut Self, id: Builtin, receiver: __Cr_optional_15d95<TNode<JSAny>>) {
        let bitfield = CodeAssembler::UncheckedParameter::<Word32T>(
            &raw mut (*this).base.base_CodeAssembler,
            CallTrampoline_Baseline_CompactDescriptor::kBitField,
        );
        let argc = CodeAssembler::Signed_TNode_Word32T(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                { base_kShift_185f4 },
                { BitField_u32_0_8::base_kMask_d61aa },
            >(this as *mut CodeStubAssembler, bitfield)),
        );
        let slot = CodeAssembler::ChangeUint32ToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::DecodeWord32::<
                { base_kShift_20d63 },
                { base_kMask_65ab0 },
            >(this as *mut CodeStubAssembler, bitfield)),
        );
        Self::CallReceiver_2213(this, id, argc, slot, receiver);
    }

    pub unsafe fn CallReceiver_f687(
        this: *mut Self,
        id: Builtin,
        argc: TNode<Int32T>,
        slot: TNode<UintPtrT>,
        maybe_receiver: __Cr_optional_15d95<TNode<JSAny>>,
    ) {
        let target = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            CallTrampoline_BaselineDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fd3fd.p() }),
        );
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        rt::local!(receiver, __Cr_function_7c2b3<TNode<JSAny>>);
        __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_cafb0(
            receiver,
            CallOrConstructBuiltinsAssembler_CallReceiver_Lambda::<CallTrampoline_BaselineDescriptor> {
                this_: this,
                maybe_receiver,
                argc,
                _of: std::marker::PhantomData,
            },
        );
        let _receiver = rt::guard(receiver);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            target,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<JSAny>>::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
            slot,
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            id,
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
    }

    pub unsafe fn CallReceiver_2213(
        this: *mut Self,
        id: Builtin,
        argc: TNode<Int32T>,
        slot: TNode<UintPtrT>,
        maybe_receiver: __Cr_optional_15d95<TNode<JSAny>>,
    ) {
        let target = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base_CodeAssembler,
            CallTrampoline_Baseline_CompactDescriptor::kFunction,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0685e.p() }),
        );
        let context = CodeStubAssembler::LoadContextFromBaseline(this as *mut CodeStubAssembler);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(this as *mut CodeStubAssembler);
        rt::local!(receiver, __Cr_function_7c2b3<TNode<JSAny>>);
        __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_e242b(
            receiver,
            CallOrConstructBuiltinsAssembler_CallReceiver_Lambda::<CallTrampoline_Baseline_CompactDescriptor> {
                this_: this,
                maybe_receiver,
                argc,
                _of: std::marker::PhantomData,
            },
        );
        let _receiver = rt::guard(receiver);
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            target,
            &mut rt::scoped(__Cr_function_7c2b3::<TNode<JSAny>>::__Cr_new_function_fn_ref_28cb7(receiver)).0,
            context,
            TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
            slot,
        );
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSAny, Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            id,
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler_CallReceiver_Lambda<Descriptor> {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub maybe_receiver: __Cr_optional_15d95<TNode<JSAny>>,
    pub argc: TNode<Int32T>,
    pub _of: std::marker::PhantomData<Descriptor>,
}

impl<Descriptor: Copy> CallOrConstructBuiltinsAssembler_CallReceiver_Lambda<Descriptor> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> {
        if (*this).maybe_receiver.__Cr_to_bool_const_b2e93() {
            *__Cr_optional_15d95::<TNode<JSAny>>::__Cr_op_deref_const_d5249(&raw const (*this).maybe_receiver)
        } else {
            rt::local!(args, CodeStubArguments);
            CodeStubArguments::ctor(args, (*this).this_ as *mut CodeStubAssembler, (*this).argc);
            CodeStubArguments::GetReceiver(args)
        }
    }
}

impl Generate {
    pub unsafe fn CallWithArrayLike(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallWithArrayLikeAssembler);
        CallWithArrayLikeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithArrayLike".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            565,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallWithArrayLike);
        CallWithArrayLikeAssembler::GenerateCallWithArrayLikeImpl(assembler);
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
        let new_target = __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt);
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CallWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithArrayLikeDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    /// TODO(ishell): not used, consider removing.
    pub unsafe fn CallWithArrayLike_WithFeedback(state: *mut CodeAssemblerState) {
        // TODO(ishell): not used, consider removing.
        rt::local!(assembler, CallWithArrayLike_WithFeedbackAssembler);
        CallWithArrayLike_WithFeedbackAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithArrayLike_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            574,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallWithArrayLike_WithFeedback);
        CallWithArrayLike_WithFeedbackAssembler::GenerateCallWithArrayLike_WithFeedbackImpl(assembler);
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
        // TODO(ishell): not used, consider removing.
    }

    pub unsafe fn GenerateCallWithArrayLike_WithFeedbackImpl(this: *mut Self) {
        let target = Self::Parameter_JSAny(
            this,
            CallWithArrayLike_WithFeedbackDescriptor::kTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0722f.p() }),
        );
        let new_target = __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt);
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
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSAny>>);
            __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_9bd9c(
                t_1.p(),
                CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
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
    ) -> TNode<Context> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_UintPtrT(
        this: *mut Self,
        index: CallWithArrayLike_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode<UintPtrT> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::UncheckedParameter::<UintPtrT>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda {
    pub receiver: TNode<JSAny>,
}

impl CallWithArrayLike_WithFeedbackAssembler_GenerateCallWithArrayLike_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> { (*this).receiver }
}

impl Generate {
    pub unsafe fn CallWithSpread(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallWithSpreadAssembler);
        CallWithSpreadAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            587,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallWithSpread);
        CallWithSpreadAssembler::GenerateCallWithSpreadImpl(assembler);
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
        let new_target = __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt);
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithSpreadDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: CallWithSpreadDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallWithSpread_Baseline(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallWithSpread_BaselineAssembler);
        CallWithSpread_BaselineAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            596,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallWithSpread_Baseline);
        CallWithSpread_BaselineAssembler::GenerateCallWithSpread_BaselineImpl(assembler);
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
        let new_target = __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        let spread = Self::Parameter_JSAny(
            this,
            CallWithSpread_BaselineDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b2a4.p() }),
        );
        let args_count = Self::UncheckedParameter::<Int32T>(this, CallWithSpread_BaselineDescriptor::kArgumentsCount);
        let context = CodeStubAssembler::LoadContextFromBaseline(&raw mut (*this).base.base);
        let feedback_vector = CodeStubAssembler::LoadFeedbackVectorFromBaseline(&raw mut (*this).base.base);
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallWithSpread_BaselineDescriptor::kSlot);
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, args_count);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSAny>>);
            __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_6a24d(
                t_1.p(),
                CallWithSpread_BaselineAssembler_GenerateCallWithSpread_BaselineImpl_Lambda { args: *args },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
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
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallWithSpread_BaselineDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> { CodeStubArguments::GetReceiver(&raw const (*this).args) }
}

impl Generate {
    pub unsafe fn CallWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallWithSpread_WithFeedbackAssembler);
        CallWithSpread_WithFeedbackAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallWithSpread_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            611,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallWithSpread_WithFeedback);
        CallWithSpread_WithFeedbackAssembler::GenerateCallWithSpread_WithFeedbackImpl(assembler);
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
        let new_target = __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        let spread = Self::Parameter_JSAny(
            this,
            CallWithSpread_WithFeedbackDescriptor::kSpread,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aa38c.p() }),
        );
        let args_count =
            Self::UncheckedParameter::<Int32T>(this, CallWithSpread_WithFeedbackDescriptor::kArgumentsCount);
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
        let slot = Self::UncheckedParameter::<UintPtrT>(this, CallWithSpread_WithFeedbackDescriptor::kSlot);
        let receiver = Self::Parameter_JSAny(
            this,
            CallWithSpread_WithFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7194a.p() }),
        );
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSAny>>);
            __Cr_function_7c2b3::<TNode<JSAny>>::__Cr_ctor_Lambda_void_Lambda_647_6dc5e(
                t_1.p(),
                CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                target,
                t_1.live(),
                context,
                TNode_Union_FeedbackVector_Undefined::new_T::<FeedbackVector>(feedback_vector),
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_FeedbackVector(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<FeedbackVector> {
        CodeAssembler::Parameter_FeedbackVector(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallWithSpread_WithFeedbackDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda {
    pub receiver: TNode<JSAny>,
}

impl CallWithSpread_WithFeedbackAssembler_GenerateCallWithSpread_WithFeedbackImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSAny> { (*this).receiver }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn GetCompatibleReceiver(
        this: *mut Self,
        receiver: TNode<JSReceiver>,
        signature: TNode<HeapObject>,
        context: TNode<Context>,
    ) -> TNode<JSReceiver> {
        // Walk up the hidden prototype chain to find the compatible holder
        // for the {signature}, starting with the {receiver} itself.
        //
        // Be careful, these loops are hand-tuned for (close to) ideal CSA
        // code generation. Especially the sharing of the {var_template}
        // below is intentional (even though it reads a bit funny in the
        // first loop).
        rt::local!(var_holder, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_holder,
            TNode::<HeapObject>::new_T::<JSReceiver>(receiver),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_holder = rt::guard(var_holder);
        rt::local!(holder_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            holder_loop,
            &raw mut (*this).base.base_CodeAssembler,
            var_holder as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _holder_loop = rt::guard(holder_loop);
        rt::local!(holder_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            holder_found,
            &raw mut (*this).base.base_CodeAssembler,
            var_holder as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _holder_found = rt::guard(holder_found);
        rt::local!(holder_next, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(holder_next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _holder_next = rt::guard(holder_next);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, holder_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, holder_loop);
        {
            // Find the template to compare against the {signature}. We don't
            // bother checking that the template is a FunctionTemplateInfo here,
            // but instead do that as part of the template loop below. The only
            // thing we care about is that the template is actually a HeapObject.
            let holder = TypedCodeAssemblerVariable::<HeapObject>::value(var_holder);
            rt::local!(var_template, TypedCodeAssemblerVariable<HeapObject>);
            TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
                var_template,
                TNode::<HeapObject>::new_T::<Map>(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, holder)),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_template = rt::guard(var_template);
            rt::local!(template_map_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                template_map_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_template as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _template_map_loop = rt::guard(template_map_loop);
            rt::local!(template_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                template_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_template as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _template_loop = rt::guard(template_loop);
            rt::local!(template_from_closure, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                template_from_closure,
                &raw mut (*this).base.base_CodeAssembler,
                var_template as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _template_from_closure = rt::guard(template_from_closure);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, template_map_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, template_map_loop);
            // Load the constructor field from the current map (in the
            // {var_template} variable), and see if that is a HeapObject.
            // If it's a Smi then it is non-instance prototype on some
            // initial map, which cannot be the case for API instances.
            let constructor = CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_template),
                offset_of!(Map, constructor_or_back_pointer_or_native_context_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(constructor),
                )),
                holder_next,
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
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                var_template,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    constructor,
                    rt::EMPTY.as_ptr(),
                )),
            );
            let template_type = CodeStubAssembler::LoadInstanceType(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_template),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSFunctionInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(template_type),
                )),
                template_from_closure,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsMapInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::new_T::<Uint16T>(template_type),
                )),
                template_map_loop,
                template_loop,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, template_from_closure);
            // The first case from above, where we load the template from the
            // SharedFunctionInfo of the closure. We only check that the
            // SharedFunctionInfo::function_data is a HeapObject and blindly
            // use that as a template, since a non-FunctionTemplateInfo objects
            // will be ruled out automatically by the template loop below.
            let template_shared = CodeStubAssembler::LoadObjectField_SharedFunctionInfo(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_template),
                offset_of!(JSFunction, shared_function_info_) as i32,
            );
            let template_data = TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoUntrustedFunctionData(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                template_shared,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<Object>(template_data),
                )),
                holder_next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                var_template,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    template_data,
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, template_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, template_loop);
            // This loop compares the template to the expected {signature},
            // following the chain of parent templates until it hits the
            // end, in which case we continue with the next holder (the
            // hidden prototype) if there's any.
            let current = TypedCodeAssemblerVariable::<HeapObject>::value(var_template);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(current),
                    TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(signature),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b949.p() }),
                )),
                holder_found,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsFunctionTemplateInfoMap(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<Map>(CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, current)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_151b9.p() }),
                )),
                holder_next,
                goto_hint::kNone,
            );
            let current_rare = CodeStubAssembler::LoadObjectField_HeapObject(
                this as *mut CodeStubAssembler,
                current,
                offset_of!(FunctionTemplateInfo, rare_data_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<HeapObject>(current_rare),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_97840.p() }),
                )),
                holder_next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                var_template,
                CodeStubAssembler::LoadObjectField_HeapObject(
                    this as *mut CodeStubAssembler,
                    current_rare,
                    offset_of!(FunctionTemplateRareData, parent_template_) as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, template_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, holder_next);
            // Continue with the hidden prototype of the {holder} if it is a
            // JSGlobalProxy (the hidden prototype can either be null or a
            // JSObject in that case), or throw an illegal invocation exception,
            // since the receiver did not pass the {signature} check.
            let holder_map = CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, holder);
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                var_holder,
                TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
                    CodeStubAssembler::LoadMapPrototype(this as *mut CodeStubAssembler, holder_map),
                ),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSGlobalProxyMap(
                    this as *mut CodeStubAssembler,
                    holder_map,
                )),
                holder_loop,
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, holder_found);
        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            TypedCodeAssemblerVariable::<HeapObject>::value(var_holder),
            rt::EMPTY.as_ptr(),
        ))
    }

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

    /// This calls an API callback by passing a {FunctionTemplateInfo},
    /// does appropriate access and compatible receiver checks.
    pub unsafe fn CallFunctionTemplate(
        this: *mut Self,
        mode: CallOrConstructBuiltinsAssembler_CallFunctionTemplateMode,
        function_template_info: TNode<FunctionTemplateInfo>,
        argc: TNode<Int32T>,
        mut context: TNode<Context>,
        topmost_script_having_context: TNode<Object>,
    ) {
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, this as *mut CodeStubAssembler, argc);
        rt::local!(throw_illegal_invocation, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_illegal_invocation,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _throw_illegal_invocation = rt::guard(throw_illegal_invocation);
        // For API callbacks the receiver is always a JSReceiver (since
        // they are treated like sloppy mode functions). We might need
        // to perform access checks in the current {context}, depending
        // on whether the "needs access check" bit is set on the receiver
        // _and_ the {function_template_info} doesn't have the "accepts
        // any receiver" bit set.
        let mut receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubArguments::GetReceiver(args),
                rt::EMPTY.as_ptr(),
            ));
        if Self::IsAccessCheckRequired(mode) {
            let receiver_map = CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSReceiver>(receiver),
            );
            rt::local!(receiver_needs_access_check, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                receiver_needs_access_check,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _receiver_needs_access_check = rt::guard(receiver_needs_access_check);
            rt::local!(receiver_done, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                receiver_done,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _receiver_done = rt::guard(receiver_done);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_592cf::<
                    { BitField_bool_3_1_u8::base_kMask_3f4ff },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadMapBitField(
                        this as *mut CodeStubAssembler,
                        receiver_map,
                    )),
                )),
                receiver_done,
                goto_hint::kNone,
            );
            let function_template_info_flags = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<FunctionTemplateInfo>(function_template_info),
                offset_of!(FunctionTemplateInfo, flag_) as i32,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                    { BitField_bool_6_1::base_kMask_f0941 },
                >(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(function_template_info_flags),
                )),
                receiver_done,
                receiver_needs_access_check,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, receiver_needs_access_check);
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSReceiver, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kAccessCheck,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, receiver_done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, receiver_done);
        }
        // Figure out the API holder for the {receiver} depending on the
        // {mode} and the signature on the {function_template_info}.
        let mut holder = TNode::<JSReceiver>::new();
        {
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
                        TNode::<HeapObject>::new_T::<FunctionTemplateInfo>(function_template_info),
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
                        TNode::<HeapObject>::new_T::<FunctionTemplateInfo>(function_template_info),
                        offset_of!(FunctionTemplateInfo, signature_) as i32,
                    );
                    {
                        rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSReceiver>>);
                        rt::temp!(t_2, __Cr_function_7c2b3<TNode<JSReceiver>>);
                        holder = CodeStubAssembler::Select::<JSReceiver, { PhiMachineRepresentationOf_JSReceiver }>(
                            this as *mut CodeStubAssembler,
                            /* -- */
                            CodeStubAssembler::IsUndefined(
                                this as *mut CodeStubAssembler,
                                TNode::<Object>::new_T::<HeapObject>(signature),
                                SourceLocation::Current(source_location {
                                    __ptr_: __Cr_source_location___impl_value_cbc5d.p(),
                                }),
                            ),
                            {
                                __Cr_function_7c2b3::<TNode<JSReceiver>>::__Cr_ctor_Lambda_void_Lambda_647_69de4(
                                    t_1.p(),
                                    CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822 {
                                        receiver: &raw mut receiver,
                                    },
                                );
                                t_1.live()
                            },
                            {
                                __Cr_function_7c2b3::<TNode<JSReceiver>>::__Cr_ctor_Lambda_void_Lambda_647_07eda(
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
        }
        let callback_data = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<FunctionTemplateInfo>(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data_) as i32,
        );
        // If the function doesn't have an associated C++ code to execute, just
        // return the receiver as would an empty function do (see
        // HandleApiCallHelper).
        {
            rt::local!(if_continue, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_continue,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_continue = rt::guard(if_continue);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsTheHole(
                    this as *mut CodeStubAssembler,
                    callback_data,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8a91.p() }),
                )),
                if_continue,
                goto_hint::kNone,
            );
            CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSReceiver>(receiver));
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_continue);
        }
        // Perform the actual API callback invocation via CallApiCallback.
        match mode {
            call_or_construct_builtins_assembler_call_function_template_mode::kGeneric => {
                CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<Int32T, Object, FunctionTemplateInfo>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallApiCallbackGeneric,
                    TNode::<Object>::new_T::<Context>(context),
                    CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        CodeStubArguments::GetLengthWithoutReceiver(args),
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
                CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<RawPtrT, Int32T, FunctionTemplateInfo>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::CallApiCallbackOptimized,
                    TNode::<Object>::new_T::<Context>(context),
                    callback_address,
                    CodeStubAssembler::TruncateIntPtrToInt32(
                        this as *mut CodeStubAssembler,
                        CodeStubArguments::GetLengthWithoutReceiver(args),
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
    pub receiver: *mut TNode<JSReceiver>,
}

impl CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_822 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSReceiver> { *(*this).receiver }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823 {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub receiver: *mut TNode<JSReceiver>,
    pub signature: *mut TNode<HeapObject>,
    pub context: *mut TNode<Context>,
}

impl CallOrConstructBuiltinsAssembler_CallFunctionTemplate_Lambda_823 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSReceiver> {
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
        rt::local!(assembler, CallFunctionTemplate_GenericAssembler);
        CallFunctionTemplate_GenericAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_Generic".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            865,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::CallFunctionTemplate_Generic);
        CallFunctionTemplate_GenericAssembler::GenerateCallFunctionTemplate_GenericImpl(assembler);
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
        let function_template_info = Self::UncheckedParameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateGenericDescriptor::kFunctionTemplateInfo,
        );
        let argc = Self::UncheckedParameter::<Int32T>(this, CallFunctionTemplateGenericDescriptor::kArgumentsCount);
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccess(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallFunctionTemplate_CheckAccessAssembler);
        CallFunctionTemplate_CheckAccessAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_CheckAccess".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            880,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::CallFunctionTemplate_CheckAccess,
        );
        CallFunctionTemplate_CheckAccessAssembler::GenerateCallFunctionTemplate_CheckAccessImpl(assembler);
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
        let function_template_info = Self::UncheckedParameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateDescriptor::kFunctionTemplateInfo,
        );
        let argc = Self::UncheckedParameter::<Int32T>(this, CallFunctionTemplateDescriptor::kArgumentsCount);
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
            TNode::<Object>::new_T::<Context>(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckCompatibleReceiver(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallFunctionTemplate_CheckCompatibleReceiverAssembler);
        CallFunctionTemplate_CheckCompatibleReceiverAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_CheckCompatibleReceiver".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            895,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::CallFunctionTemplate_CheckCompatibleReceiver,
        );
        CallFunctionTemplate_CheckCompatibleReceiverAssembler::GenerateCallFunctionTemplate_CheckCompatibleReceiverImpl(
            assembler,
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
        let function_template_info = Self::UncheckedParameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateDescriptor::kFunctionTemplateInfo,
        );
        let argc = Self::UncheckedParameter::<Int32T>(this, CallFunctionTemplateDescriptor::kArgumentsCount);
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
            TNode::<Object>::new_T::<Context>(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccessAndCompatibleReceiver(state: *mut CodeAssemblerState) {
        rt::local!(assembler, CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler);
        CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"CallFunctionTemplate_CheckAccessAndCompatibleReceiver".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            910,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base,
            builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver,
        );
        CallFunctionTemplate_CheckAccessAndCompatibleReceiverAssembler::GenerateCallFunctionTemplate_CheckAccessAndCompatibleReceiverImpl(assembler);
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
        let function_template_info = Self::UncheckedParameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateDescriptor::kFunctionTemplateInfo,
        );
        let argc = Self::UncheckedParameter::<Int32T>(this, CallFunctionTemplateDescriptor::kArgumentsCount);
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
            TNode::<Object>::new_T::<Context>(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::dtor(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn HandleApiCallOrConstruct(state: *mut CodeAssemblerState) {
        rt::local!(assembler, HandleApiCallOrConstructAssembler);
        HandleApiCallOrConstructAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"HandleApiCallOrConstruct".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            924,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::HandleApiCallOrConstruct);
        HandleApiCallOrConstructAssembler::GenerateHandleApiCallOrConstructImpl(assembler);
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
        let argc = Self::UncheckedParameter::<Int32T>(this, JSTrampolineDescriptor::kActualArgumentsCount);
        let dispatch_handle =
            Self::UncheckedParameter::<JSDispatchHandleT>(this, JSTrampolineDescriptor::kDispatchHandle);
        rt::local!(if_call, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_call,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_call = rt::guard(if_call);
        rt::local!(if_construct, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_construct,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_construct = rt::guard(if_construct);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57244.p() }),
            )),
            if_call,
            if_construct,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_call);
        let shared = TorqueGeneratedExportedMacrosAssembler::LoadJSFunctionSharedFunctionInfo(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                target,
                rt::EMPTY.as_ptr(),
            )),
        );
        let function_template_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FunctionTemplateInfo(&mut CodeAssembler::Cast_T::<
                Object,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoUntrustedFunctionData(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    shared,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // The topmost script-having context is not guaranteed to be equal to
        // current context at this point. For example, if target function was
        // called via Function.prototype.call or other similar builtins, or if it
        // was called directly from C++ via Execution::Call*(). So we pass
        // kNoContext in order to ensure that Isolate::GetIncumbentContext()
        // does the right thing (by taking a slow path).
        let topmost_script_having_context =
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(&raw mut (*this).base.base));
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_T_1481::<FunctionTemplateInfo, Int32T, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunctionTemplate_Generic,
            TNode::<Object>::new_T::<Context>(context),
            function_template_info,
            argc,
            topmost_script_having_context,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_construct);
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        CodeAssembler::TailCallJSBuiltin(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::HandleApiConstruct,
            TNode::<Object>::new_T::<Context>(context),
            TNode::<Object>::new_T::<JSAny>(target),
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
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter<T: Copy>(
        this: *mut Self,
        index: JSTrampolineDescriptor_ParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::UncheckedParameter::<T>(&raw mut (*this).base.base.base_CodeAssembler, index as i32)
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
    /// This version is for using from IC system and generic builtins like
    /// HandleApiCallOrConstruct. It does both access and receiver compatibility
    /// checks if necessary and uses CallApiCallbackGeneric for calling Api
    /// function in order to support side-effects checking and make the Api
    /// function show up in the stack trace in case of exception.
    pub const kGeneric: u8 = 0;
    /// These versions are used for generating calls from optimized code with
    /// respective checks and use CallApiCallbackOptimized for calling Api
    /// function.
    pub const kCheckAccess: u8 = 1;
    pub const kCheckCompatibleReceiver: u8 = 2;
    pub const kCheckAccessAndCompatibleReceiver: u8 = 3;
}
