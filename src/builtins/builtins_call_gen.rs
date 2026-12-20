// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-call-gen.cc, src/builtins/builtins-call-gen.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_2;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitFieldBool3U8, BitFieldBool6U32, BitFieldU32_0_8,
};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::{Builtin, Builtins, CallOrConstructMode, Generate};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1004_VALUE, SOURCE_LOCATION_IMPL_1020_VALUE, SOURCE_LOCATION_IMPL_1037_VALUE,
    SOURCE_LOCATION_IMPL_1077_VALUE, SOURCE_LOCATION_IMPL_10_VALUE, SOURCE_LOCATION_IMPL_110_VALUE,
    SOURCE_LOCATION_IMPL_1163_VALUE, SOURCE_LOCATION_IMPL_1194_VALUE, SOURCE_LOCATION_IMPL_1220_VALUE,
    SOURCE_LOCATION_IMPL_1222_VALUE, SOURCE_LOCATION_IMPL_1231_VALUE, SOURCE_LOCATION_IMPL_1238_VALUE,
    SOURCE_LOCATION_IMPL_1261_VALUE, SOURCE_LOCATION_IMPL_1283_VALUE, SOURCE_LOCATION_IMPL_1293_VALUE,
    SOURCE_LOCATION_IMPL_1354_VALUE, SOURCE_LOCATION_IMPL_1384_VALUE, SOURCE_LOCATION_IMPL_141_VALUE,
    SOURCE_LOCATION_IMPL_1466_VALUE, SOURCE_LOCATION_IMPL_1481_VALUE, SOURCE_LOCATION_IMPL_1486_VALUE,
    SOURCE_LOCATION_IMPL_1512_VALUE, SOURCE_LOCATION_IMPL_1556_VALUE, SOURCE_LOCATION_IMPL_1607_VALUE,
    SOURCE_LOCATION_IMPL_1656_VALUE, SOURCE_LOCATION_IMPL_1734_VALUE, SOURCE_LOCATION_IMPL_1846_VALUE,
    SOURCE_LOCATION_IMPL_194_VALUE, SOURCE_LOCATION_IMPL_1983_VALUE, SOURCE_LOCATION_IMPL_2019_VALUE,
    SOURCE_LOCATION_IMPL_2021_VALUE, SOURCE_LOCATION_IMPL_206_VALUE, SOURCE_LOCATION_IMPL_210_VALUE,
    SOURCE_LOCATION_IMPL_235_VALUE, SOURCE_LOCATION_IMPL_244_VALUE, SOURCE_LOCATION_IMPL_295_VALUE,
    SOURCE_LOCATION_IMPL_307_VALUE, SOURCE_LOCATION_IMPL_352_VALUE, SOURCE_LOCATION_IMPL_35_VALUE,
    SOURCE_LOCATION_IMPL_397_VALUE, SOURCE_LOCATION_IMPL_45_VALUE, SOURCE_LOCATION_IMPL_559_VALUE,
    SOURCE_LOCATION_IMPL_768_VALUE, SOURCE_LOCATION_IMPL_773_VALUE, SOURCE_LOCATION_IMPL_81_VALUE,
    SOURCE_LOCATION_IMPL_820_VALUE, SOURCE_LOCATION_IMPL_881_VALUE, SOURCE_LOCATION_IMPL_904_VALUE,
    SOURCE_LOCATION_IMPL_912_VALUE, SOURCE_LOCATION_IMPL_932_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY, PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::interface_descriptors::{
    CallFunctionTemplateDescriptorParameterIndices, CallFunctionTemplateGenericDescriptorParameterIndices,
    CallTrampolineBaselineCompactDescriptor, CallTrampolineBaselineCompactDescriptorParameterIndices,
    CallTrampolineBaselineDescriptor, CallTrampolineBaselineDescriptorParameterIndices,
    CallTrampolineWithFeedbackDescriptorParameterIndices, CallWithArrayLikeDescriptorParameterIndices,
    CallWithArrayLikeWithFeedbackDescriptorParameterIndices, CallWithSpreadBaselineDescriptorParameterIndices,
    CallWithSpreadDescriptorParameterIndices, CallWithSpreadWithFeedbackDescriptorParameterIndices,
    JSTrampolineDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{
    Int32T, IntegralT, JSDispatchHandleT, PHI_MACHINE_REPRESENTATION_OF, RawPtrT, TNode, TNodeFeedbackVector, Uint32T,
    UintPtrT, Word32T,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{BranchHint, CallApiCallbackMode, ConvertReceiverMode, GotoHint, js_parameter_count};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, Parameter, TypedCodeAssemblerVariable, cast_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData};
use crate::src::objects::union::{UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl CallOrConstructBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallFunctionTemplateMode {
    /// This version is for using from IC system and generic builtins like
    /// HandleApiCallOrConstruct. It does both access and receiver compatibility
    /// checks if necessary and uses CallApiCallbackGeneric for calling Api
    /// function in order to support side-effects checking and make the Api
    /// function show up in the stack trace in case of exception.
    Generic,
    /// These versions are used for generating calls from optimized code with
    /// respective checks and use CallApiCallbackOptimized for calling Api
    /// function.
    CheckAccess,
    CheckCompatibleReceiver,
    CheckAccessAndCompatibleReceiver,
}

impl CallOrConstructBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for CallOrConstructBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallOrConstructBuiltinsAssembler) { CallOrConstructBuiltinsAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn CallFunction_ReceiverIsNullOrUndefined(masm: *mut MacroAssembler) {
        Self::CallFunction(masm, ConvertReceiverMode::NullOrUndefined);
    }

    pub unsafe fn CallFunction_ReceiverIsNotNullOrUndefined(masm: *mut MacroAssembler) {
        Self::CallFunction(masm, ConvertReceiverMode::NotNullOrUndefined);
    }

    pub unsafe fn CallFunction_ReceiverIsAny(masm: *mut MacroAssembler) {
        Self::CallFunction(masm, ConvertReceiverMode::Any);
    }

    pub unsafe fn CallBoundFunction(masm: *mut MacroAssembler) { Self::CallBoundFunctionImpl(masm); }

    pub unsafe fn Call_ReceiverIsNullOrUndefined(masm: *mut MacroAssembler) {
        Self::Call(masm, ConvertReceiverMode::NullOrUndefined);
    }

    pub unsafe fn Call_ReceiverIsNotNullOrUndefined(masm: *mut MacroAssembler) {
        Self::Call(masm, ConvertReceiverMode::NotNullOrUndefined);
    }

    pub unsafe fn Call_ReceiverIsAny(masm: *mut MacroAssembler) { Self::Call(masm, ConvertReceiverMode::Any); }

    pub unsafe fn CallVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructVarargs(masm, Builtins::Call(ConvertReceiverMode::Any));
    }

    pub unsafe fn CallForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(masm, CallOrConstructMode::Call, Builtins::Call(ConvertReceiverMode::Any));
    }

    pub unsafe fn CallFunctionForwardVarargs(masm: *mut MacroAssembler) {
        Self::CallOrConstructForwardVarargs(
            masm,
            CallOrConstructMode::Call,
            Builtins::CallFunction(ConvertReceiverMode::Any),
        );
    }

    pub unsafe fn CallApiCallbackGeneric(masm: *mut MacroAssembler) {
        Self::CallApiCallbackImpl(masm, CallApiCallbackMode::Generic);
    }

    pub unsafe fn CallApiCallbackOptimizedNoProfiling(masm: *mut MacroAssembler) {
        Self::CallApiCallbackImpl(masm, CallApiCallbackMode::OptimizedNoProfiling);
    }

    pub unsafe fn CallApiCallbackOptimized(masm: *mut MacroAssembler) {
        Self::CallApiCallbackImpl(masm, CallApiCallbackMode::Optimized);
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
        rt::object!(assembler = CallReceiverIsNullOrUndefinedBaselineCompactAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsNullOrUndefined_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            101,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact,
        );
        CallReceiverIsNullOrUndefinedBaselineCompactAssembler::generate_call_receiver_is_null_or_undefined_baseline_compact_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNullOrUndefinedBaselineCompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsNullOrUndefinedBaselineCompactAssembler {
    pub unsafe fn generate_call_receiver_is_null_or_undefined_baseline_compact_impl(this: *mut Self) {
        let receiver = CodeStubAssembler::undefined_constant(&raw mut (*this).base.base);
        CallOrConstructBuiltinsAssembler::call_receiver(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_6::<TNode<ReadOnly<Undefined>>, ReadOnly<Undefined>>(
                receiver,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
        // TODO(cbruni): Try reusing code between builtin versions to avoid binary
        // overhead.
    }
}

impl rt::Destroy for CallReceiverIsNullOrUndefinedBaselineCompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNullOrUndefinedBaselineCompactAssembler) {
        CallReceiverIsNullOrUndefinedBaselineCompactAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsNullOrUndefinedBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsNullOrUndefined_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            107,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNullOrUndefined_Baseline,
        );
        CallReceiverIsNullOrUndefinedBaselineAssembler::generate_call_receiver_is_null_or_undefined_baseline_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNullOrUndefinedBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsNullOrUndefinedBaselineAssembler {
    pub unsafe fn generate_call_receiver_is_null_or_undefined_baseline_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallTrampolineBaselineDescriptorParameterIndices::ActualArgumentsCount,
        );
        let slot = Self::unchecked_parameter::<UintPtrT>(this, CallTrampolineBaselineDescriptorParameterIndices::Slot);
        let receiver = CodeStubAssembler::undefined_constant(&raw mut (*this).base.base);
        CallOrConstructBuiltinsAssembler::call_receiver_int32_t_call_trampoline_baseline_descriptor(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            argc,
            slot,
            optional::<TNode<UnionHeapNumberBigInt>>::from_v_6::<TNode<ReadOnly<Undefined>>, ReadOnly<Undefined>>(
                receiver,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNullOrUndefinedBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNullOrUndefinedBaselineAssembler) {
        CallReceiverIsNullOrUndefinedBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            116,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact,
        );
        CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler::generate_call_receiver_is_not_null_or_undefined_baseline_compact_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler {
    pub unsafe fn generate_call_receiver_is_not_null_or_undefined_baseline_compact_impl(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::call_receiver(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }
}

impl rt::Destroy for CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler) {
        CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsNotNullOrUndefinedBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_Baseline,
        );
        CallReceiverIsNotNullOrUndefinedBaselineAssembler::generate_call_receiver_is_not_null_or_undefined_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNotNullOrUndefinedBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsNotNullOrUndefinedBaselineAssembler {
    pub unsafe fn generate_call_receiver_is_not_null_or_undefined_baseline_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallTrampolineBaselineDescriptorParameterIndices::ActualArgumentsCount,
        );
        let slot = Self::unchecked_parameter::<UintPtrT>(this, CallTrampolineBaselineDescriptorParameterIndices::Slot);
        CallOrConstructBuiltinsAssembler::call_receiver_int32_t_call_trampoline_baseline_descriptor(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            argc,
            slot,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNotNullOrUndefinedBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNotNullOrUndefinedBaselineAssembler) {
        CallReceiverIsNotNullOrUndefinedBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline_Compact(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsAnyBaselineCompactAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsAny_Baseline_Compact".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            129,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsAny_Baseline_Compact,
        );
        CallReceiverIsAnyBaselineCompactAssembler::generate_call_receiver_is_any_baseline_compact_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsAnyBaselineCompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsAnyBaselineCompactAssembler {
    pub unsafe fn generate_call_receiver_is_any_baseline_compact_impl(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::call_receiver(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsAny,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }
}

impl rt::Destroy for CallReceiverIsAnyBaselineCompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsAnyBaselineCompactAssembler) {
        CallReceiverIsAnyBaselineCompactAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsAnyBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsAny_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            133,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::Call_ReceiverIsAny_Baseline);
        CallReceiverIsAnyBaselineAssembler::generate_call_receiver_is_any_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsAnyBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsAnyBaselineAssembler {
    pub unsafe fn generate_call_receiver_is_any_baseline_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallTrampolineBaselineDescriptorParameterIndices::ActualArgumentsCount,
        );
        let slot = Self::unchecked_parameter::<UintPtrT>(this, CallTrampolineBaselineDescriptorParameterIndices::Slot);
        CallOrConstructBuiltinsAssembler::call_receiver_int32_t_call_trampoline_baseline_descriptor(
            this as *mut CallOrConstructBuiltinsAssembler,
            builtin::Call_ReceiverIsAny,
            argc,
            slot,
            optional::<TNode<UnionHeapNumberBigInt>>::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsAnyBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsAnyBaselineAssembler) {
        CallReceiverIsAnyBaselineAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsNullOrUndefinedWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsNullOrUndefined_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            140,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNullOrUndefined_WithFeedback,
        );
        CallReceiverIsNullOrUndefinedWithFeedbackAssembler::generate_call_receiver_is_null_or_undefined_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    pub unsafe fn generate_call_receiver_is_null_or_undefined_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1607_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::ActualArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1486_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_932_VALUE.p() }),
        );
        let slot =
            Self::unchecked_parameter::<UintPtrT>(this, CallTrampolineWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_45_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<UnionHeapNumberBigInt>>);
            function_2::<TNode<UnionHeapNumberBigInt>>::construct::<
                GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure,
            >(t.p(), GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure { receiver });
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                target,
                t.live(),
                context,
                TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
                slot,
            );
        }
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Int32T>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::Call_ReceiverIsNullOrUndefined,
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure {
    pub receiver: TNode<UnionHeapNumberBigInt>,
}

impl GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }
}

impl CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNullOrUndefinedWithFeedbackAssembler) {
        CallReceiverIsNullOrUndefinedWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<UnionHeapNumberBigInt>, 0> for GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        GenerateCallReceiverIsNullOrUndefinedWithFeedbackImplClosure::call(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsNotNullOrUndefined_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            154,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsNotNullOrUndefined_WithFeedback,
        );
        CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler::generate_call_receiver_is_not_null_or_undefined_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    pub unsafe fn generate_call_receiver_is_not_null_or_undefined_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_295_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::ActualArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1261_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1466_VALUE.p() }),
        );
        let slot =
            Self::unchecked_parameter::<UintPtrT>(this, CallTrampolineWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_244_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<UnionHeapNumberBigInt>>);
            function_2::<TNode<UnionHeapNumberBigInt>>::construct::<
                GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure,
            >(t.p(), GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure { receiver });
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                target,
                t.live(),
                context,
                TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
                slot,
            );
        }
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Int32T>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::Call_ReceiverIsNotNullOrUndefined,
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure {
    pub receiver: TNode<UnionHeapNumberBigInt>,
}

impl GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }
}

impl CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler) {
        CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<UnionHeapNumberBigInt>, 0> for GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        GenerateCallReceiverIsNotNullOrUndefinedWithFeedbackImplClosure::call(this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallReceiverIsAnyWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Call_ReceiverIsAny_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            167,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::Call_ReceiverIsAny_WithFeedback,
        );
        CallReceiverIsAnyWithFeedbackAssembler::generate_call_receiver_is_any_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsAnyWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallReceiverIsAnyWithFeedbackAssembler {
    pub unsafe fn generate_call_receiver_is_any_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_141_VALUE.p() }),
        );
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::ActualArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_81_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_397_VALUE.p() }),
        );
        let slot =
            Self::unchecked_parameter::<UintPtrT>(this, CallTrampolineWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallTrampolineWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1734_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<UnionHeapNumberBigInt>>);
            function_2::<TNode<UnionHeapNumberBigInt>>::construct::<GenerateCallReceiverIsAnyWithFeedbackImplClosure>(
                t.p(),
                GenerateCallReceiverIsAnyWithFeedbackImplClosure { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                target,
                t.live(),
                context,
                TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
                slot,
            );
        }
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Int32T>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::Call_ReceiverIsAny,
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallReceiverIsAnyWithFeedbackImplClosure {
    pub receiver: TNode<UnionHeapNumberBigInt>,
}

impl GenerateCallReceiverIsAnyWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }
}

impl CallReceiverIsAnyWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsAnyWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsAnyWithFeedbackAssembler) {
        CallReceiverIsAnyWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<UnionHeapNumberBigInt>, 0> for GenerateCallReceiverIsAnyWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        GenerateCallReceiverIsAnyWithFeedbackImplClosure::call(this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn call_or_construct_with_array_like(
        this: *mut Self,
        target: TNode<UnionHeapNumberBigInt>,
        mut new_target: optional<TNode<Object>>,
        arguments_list: TNode<Object>,
        context: TNode<Context>,
    ) {
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_arguments = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Perform appropriate checks on {target} (and {new_target} first).
        if !new_target.to_bool() {
            // Check that {target} is Callable.
            rt::object!(
                if_target_callable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_target_not_callable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_js_any(target),
                )),
                if_target_not_callable,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            target,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                if_target_callable,
                if_target_not_callable,
                BranchHint::None,
            );
            bind!(this, if_target_not_callable);
            CodeAssembler::call_runtime_function_id::<UnionHeapNumberBigInt, InternalizedString, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowTargetNonFunction,
                TNode::<Object>::from_t_node_context(context),
                target,
                CodeAssembler::heap_constant_no_hole::<InternalizedString>(
                    &raw mut (*this).base.base_code_assembler,
                    FactoryBase::<Factory>::function_prototype_apply_string::<Isolate>(Isolate::factory(
                        CodeAssembler::isolate(&raw const (*this).base.base_code_assembler),
                    )
                        as *mut FactoryBase<Factory>),
                ),
            );
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            bind!(this, if_target_callable);
        } else {
            // Check that {target} is a Constructor.
            rt::object!(
                if_target_constructor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_target_not_constructor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_js_any(target),
                )),
                if_target_not_constructor,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_constructor(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base_code_assembler,
                            target,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                if_target_constructor,
                if_target_not_constructor,
                BranchHint::None,
            );
            bind!(this, if_target_not_constructor);
            CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowNotConstructor,
                TNode::<Object>::from_t_node_context(context),
                target,
            );
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            bind!(this, if_target_constructor);
            // Check that {new_target} is a Constructor.
            rt::object!(
                if_new_target_constructor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_new_target_not_constructor = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(*optional::<TNode<Object>>::deref_mut(
                        &raw mut new_target,
                    )),
                )),
                if_new_target_not_constructor,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_constructor(
                    this as *mut CodeStubAssembler,
                    cast_2!(this, *optional::<TNode<Object>>::deref_mut(&raw mut new_target)),
                )),
                if_new_target_constructor,
                if_new_target_not_constructor,
                BranchHint::None,
            );
            bind!(this, if_new_target_not_constructor);
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowNotConstructor,
                TNode::<Object>::from_t_node_context(context),
                *optional::<TNode<Object>>::deref_mut(&raw mut new_target),
            );
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            bind!(this, if_new_target_constructor);
        }
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(arguments_list),
            )),
            if_runtime,
            GotoHint::None,
        );
        let arguments_list_map =
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, arguments_list));
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        // Check if {arguments_list} is an (unmodified) arguments object.
        let sloppy_arguments_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(arguments_list_map),
                TNode::<UnionObject>::from_t_node_map(sloppy_arguments_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_912_VALUE.p() }),
            )),
            if_arguments,
            GotoHint::None,
        );
        let strict_arguments_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(arguments_list_map),
                TNode::<UnionObject>::from_t_node_map(strict_arguments_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_352_VALUE.p() }),
            )),
            if_arguments,
            GotoHint::None,
        );
        // Check if {arguments_list} is a fast JSArray.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_array_map(
                this as *mut CodeStubAssembler,
                arguments_list_map,
            )),
            if_array,
            if_runtime,
            BranchHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_length = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        bind!(this, if_array);
        let kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, arguments_list_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_greater_than(
                this as *mut CodeStubAssembler,
                kind,
                ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
            )),
            if_runtime,
            GotoHint::None,
        );
        let js_object =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            ));
        // Try to extract the elements from a JSArray object.
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            CodeStubAssembler::load_elements(this as *mut CodeStubAssembler, js_object),
        );
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            var_length,
            CodeAssembler::unsigned(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_object(js_object),
                    offset_of!(JSArray, length) as i32,
                )),
            ),
        );
        // Holey arrays and double backing stores need special treatment.
        const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
        const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
        const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2) };
        const { assert!(ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
        const { assert!(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32 == 4) };
        const { assert!(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 == 5) };
        const { assert!(ElementsKind::LAST_FAST_ELEMENTS_KIND as i32 == ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32) };
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::word32_and(
                &raw mut (*this).base.base_code_assembler,
                kind,
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 1),
            )),
            if_holey_array,
            if_done,
            BranchHint::None,
        );
        bind!(this, if_holey_array);
        // For holey JSArrays we need to check that the array prototype chain
        // protector is intact and our prototype is the Array.prototype actually.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_prototype_initial_array_prototype(
                this as *mut CodeStubAssembler,
                context,
                arguments_list_map,
            )),
            if_runtime,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_no_elements_protector_cell_invalid(
                this as *mut CodeStubAssembler,
            )),
            if_runtime,
            if_done,
            BranchHint::None,
        );
        bind!(this, if_arguments);
        let js_arguments =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_arguments_object_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                arguments_list,
                rt::EMPTY.as_ptr(),
            ));
        // Try to extract the elements from a JSArgumentsObject with standard map.
        let length =
            CodeStubAssembler::load_js_arguments_object_length(this as *mut CodeStubAssembler, context, js_arguments);
        let elements = CodeStubAssembler::load_elements(
            this as *mut CodeStubAssembler,
            TNode::<JSObject>::from_t_node_js_arguments_object(js_arguments),
        );
        let elements_length = CodeStubAssembler::load_fixed_array_base_length(this as *mut CodeStubAssembler, elements);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(length),
                TNode::<UnionObject>::from_t_node_smi(CodeStubAssembler::smi_tag(
                    this as *mut CodeStubAssembler,
                    elements_length,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1656_VALUE.p() }),
            )),
            if_runtime,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(var_elements, elements);
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            var_length,
            CodeAssembler::unsigned(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        length,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_done);
        bind!(this, if_runtime);
        // Ask the runtime to create the list (actually a FixedArray).
        TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
            var_elements,
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_base_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id_2::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::CreateListFromArrayLike,
                    TNode::<Object>::from_t_node_context(context),
                    arguments_list,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<Uint32T>::assign(
            var_length,
            CodeStubAssembler::load_fixed_array_base_length_as_uint32(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_done);
        // Tail call to the appropriate builtin (depending on whether we have
        // a {new_target} passed).
        bind!(this, if_done);
        {
            rt::object!(
                if_not_double = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_double = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let args_count =
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, js_parameter_count(0)); // args already on the stack
            let length = TypedCodeAssemblerVariable::<Uint32T>::value(var_length);
            {
                rt::object!(
                    normalize_done = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(length),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            0,
                        )),
                    )),
                    normalize_done,
                    GotoHint::None,
                );
                // Make sure we don't accidentally pass along the
                // empty_fixed_double_array since the tailed-called stubs cannot handle
                // the normalization yet.
                TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
                    var_elements,
                    TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(
                        CodeStubAssembler::empty_fixed_array_constant(this as *mut CodeStubAssembler),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, normalize_done);
                bind!(this, normalize_done);
            }
            let elements = TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements);
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsFixedDoubleArray(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<HeapObject>::from_t_node_fixed_array_base(elements),
                )),
                if_double,
                if_not_double,
                BranchHint::None,
            );
            bind!(this, if_not_double);
            if !new_target.to_bool() {
                CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Int32T, Uint32T, FixedArrayBase>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::CallVarargs,
                    TNode::<Object>::from_t_node_context(context),
                    target,
                    args_count,
                    length,
                    elements,
                );
            } else {
                CodeAssembler::tail_call_builtin_t_node_object::<
                    UnionHeapNumberBigInt,
                    Object,
                    Int32T,
                    Uint32T,
                    FixedArrayBase,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::ConstructVarargs,
                    TNode::<Object>::from_t_node_context(context),
                    target,
                    *optional::<TNode<Object>>::deref_mut(&raw mut new_target),
                    args_count,
                    length,
                    elements,
                );
            }
            bind!(this, if_double);
            // Kind is hardcoded here because create_list_from_array_like will only
            // produce holey double arrays.
            Self::call_or_construct_double_varargs(
                this,
                target,
                new_target,
                <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                    &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                        &raw mut (*this).base.base_code_assembler,
                        elements,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                length,
                args_count,
                context,
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
                ),
            );
        }
    }

    /// Takes a FixedArray of doubles and creates a new FixedArray with those doubles
    /// boxed as HeapNumbers, then tail calls CallVarargs/ConstructVarargs depending
    /// on whether {new_target} was passed.
    pub unsafe fn call_or_construct_double_varargs(
        this: *mut Self,
        target: TNode<UnionHeapNumberBigInt>,
        mut new_target: optional<TNode<Object>>,
        elements: TNode<FixedDoubleArray>,
        length: TNode<Uint32T>,
        args_count: TNode<Int32T>,
        context: TNode<Context>,
        kind: TNode<Int32T>,
    ) {
        let new_kind = ElementsKind::PACKED_ELEMENTS;
        let barrier_mode = WriteBarrierMode::UPDATE_WRITE_BARRIER;
        let intptr_length = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(length),
        );
        // Allocate a new FixedArray of Objects.
        let new_elements =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    new_kind,
                    intptr_length,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // copy_fixed_array_elements does not distinguish between holey and packed for
        // its first argument, so we don't need to dispatch on {kind} here.
        CodeStubAssembler::copy_fixed_array_elements_elements_kind(
            this as *mut CodeStubAssembler,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            TNode::<FixedArrayBase>::from_t_node_fixed_double_array(elements),
            new_kind,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(new_elements),
            intptr_length,
            intptr_length,
            barrier_mode,
        );
        if !new_target.to_bool() {
            CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Int32T, Uint32T, FixedArray>(
                &raw mut (*this).base.base_code_assembler,
                builtin::CallVarargs,
                TNode::<Object>::from_t_node_context(context),
                target,
                args_count,
                length,
                new_elements,
            );
        } else {
            CodeAssembler::tail_call_builtin_t_node_object::<UnionHeapNumberBigInt, Object, Int32T, Uint32T, FixedArray>(
                &raw mut (*this).base.base_code_assembler,
                builtin::ConstructVarargs,
                TNode::<Object>::from_t_node_context(context),
                target,
                *optional::<TNode<Object>>::deref_mut(&raw mut new_target),
                args_count,
                length,
                new_elements,
            );
        }
    }

    pub unsafe fn call_or_construct_with_spread(
        this: *mut Self,
        target: TNode<UnionHeapNumberBigInt>,
        mut new_target: optional<TNode<Object>>,
        maybe_spread: TNode<UnionHeapNumberBigInt>,
        args_count: TNode<Int32T>,
        context: TNode<Context>,
    ) {
        rt::object!(
            if_smiorobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_double = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_generic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_js_array = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_elements_kind = TypedCodeAssemblerVariable::<Int32T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_js_any(maybe_spread),
            )),
            if_generic,
            GotoHint::None,
        );
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let spread = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    maybe_spread,
                    rt::EMPTY.as_ptr(),
                ),
            );
            // TODO(ishell): unify checking code with CastFastJSArray() or
            // Cast<FastJSArrayForReadWithNoCustomIteration>() Torque macros.
            let spread_map = CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_any_not_smi(spread),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_array_map(
                    this as *mut CodeStubAssembler,
                    spread_map,
                )),
                check_next,
                GotoHint::None,
            );
            let spread_array =
                <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionBigInt_2,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    spread,
                    rt::EMPTY.as_ptr(),
                ));
            // Check that we have the original Array.prototype.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_prototype_initial_array_prototype(
                    this as *mut CodeStubAssembler,
                    context,
                    spread_map,
                )),
                if_generic,
                GotoHint::None,
            );
            // Check that there are no elements on the Array.prototype chain.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_no_elements_protector_cell_invalid(
                    this as *mut CodeStubAssembler,
                )),
                if_generic,
                GotoHint::None,
            );
            // Check that the Array.prototype hasn't been modified in a way that would
            // affect iteration.
            let protector_cell = CodeStubAssembler::array_iterator_protector_constant(this as *mut CodeStubAssembler);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_property_cell(protector_cell),
                        offset_of!(PropertyCell, value) as i32,
                    )),
                    TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_i32(
                        &raw mut (*this).base.base_code_assembler,
                        Protectors::PROTECTOR_INVALID,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1354_VALUE.p() }),
                )),
                if_generic,
                GotoHint::None,
            );
            // The fast-path accesses the {spread} elements directly.
            let spread_kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, spread_map);
            TypedCodeAssemblerVariable::<JSArray>::assign(var_js_array, spread_array);
            TypedCodeAssemblerVariable::<Int32T>::assign(var_elements_kind, spread_kind);
            TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
                var_elements,
                CodeStubAssembler::load_elements(
                    this as *mut CodeStubAssembler,
                    TNode::<JSObject>::from_t_node_js_array(spread_array),
                ),
            );
            // Check elements kind of {spread}.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_less_than_or_equal(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    ElementsKind::HOLEY_ELEMENTS,
                )),
                if_smiorobject,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_less_than_or_equal(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    ElementsKind::LAST_FAST_ELEMENTS_KIND,
                )),
                if_double,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_elements_kind_less_than_or_equal(
                    this as *mut CodeStubAssembler,
                    spread_kind,
                    ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
                )),
                if_smiorobject,
                if_generic,
                BranchHint::None,
            );
            bind!(this, check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            rt::object!(
                if_fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                check_next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let spread = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base_code_assembler,
                    maybe_spread,
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::branch_if_fast_iterable_to_list_interceptor(
                this as *mut CodeStubAssembler,
                spread,
                if_fast,
                check_next,
            );
            bind!(this, if_fast);
            let list = <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<UnionBigInt_2, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::IterableToListWithInterceptor,
                    TNode::<Object>::from_t_node_context(context),
                    spread,
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable::<JSArray>::assign(var_js_array, list);
            TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
                var_elements,
                CodeStubAssembler::load_elements(
                    this as *mut CodeStubAssembler,
                    TNode::<JSObject>::from_t_node_js_array(list),
                ),
            );
            TypedCodeAssemblerVariable::<Int32T>::assign(
                var_elements_kind,
                CodeStubAssembler::load_elements_kind(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_array(list),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_double_elements_kind_int32_t(
                    this as *mut CodeStubAssembler,
                    TypedCodeAssemblerVariable::<Int32T>::value(var_elements_kind),
                )),
                if_double,
                if_smiorobject,
                BranchHint::None,
            );
            bind!(this, check_next);
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_generic);
        bind!(this, if_generic);
        {
            rt::object!(
                if_iterator_fn_not_callable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                if_iterator_is_null_or_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                throw_spread_error = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                message_id = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                    &raw mut (*this).base.base_code_assembler
                )
            );
            let spread = maybe_spread;
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_js_any(spread),
                )),
                if_iterator_is_null_or_undefined,
                GotoHint::None,
            );
            let iterator_fn = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property_object(
                this as *mut CodeStubAssembler,
                context,
                spread,
                TNode::<Object>::from_t_node_symbol_read_only(CodeStubAssembler::iterator_symbol_constant(
                    this as *mut CodeStubAssembler,
                )),
            ));
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_callable(
                    this as *mut CodeStubAssembler,
                    iterator_fn,
                )),
                if_iterator_fn_not_callable,
                GotoHint::None,
            );
            let list = <CodeAssemblerCheckedNode<Object, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_builtin::<UnionHeapNumberBigInt, Object, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::IterableToListMayPreserveHoles,
                    TNode::<Object>::from_t_node_context(context),
                    spread,
                    iterator_fn,
                ),
                rt::EMPTY.as_ptr(),
            ));
            TypedCodeAssemblerVariable::<JSArray>::assign(var_js_array, list);
            TypedCodeAssemblerVariable::<FixedArrayBase>::assign(
                var_elements,
                CodeStubAssembler::load_elements(
                    this as *mut CodeStubAssembler,
                    TNode::<JSObject>::from_t_node_js_array(list),
                ),
            );
            TypedCodeAssemblerVariable::<Int32T>::assign(
                var_elements_kind,
                CodeStubAssembler::load_elements_kind(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_array(list),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(
                        var_elements_kind,
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ElementsKind::PACKED_DOUBLE_ELEMENTS as i32,
                    )),
                )),
                if_smiorobject,
                if_double,
                BranchHint::None,
            );
            bind!(this, if_iterator_fn_not_callable);
            TypedCodeAssemblerVariable::<Smi>::assign(
                message_id,
                CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base_code_assembler,
                    MessageTemplate::SpreadIteratorSymbolNonCallable as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, throw_spread_error);
            bind!(this, if_iterator_is_null_or_undefined);
            TypedCodeAssemblerVariable::<Smi>::assign(
                message_id,
                CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base_code_assembler,
                    MessageTemplate::NotIterableNoSymbolLoad as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, throw_spread_error);
            bind!(this, throw_spread_error);
            CodeAssembler::call_runtime_function_id::<Smi, UnionHeapNumberBigInt, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowSpreadArgError,
                TNode::<Object>::from_t_node_context(context),
                TypedCodeAssemblerVariable::<Smi>::value(message_id),
                spread,
            );
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        }
        bind!(this, if_smiorobject);
        let length = CodeStubAssembler::load_and_untag_to_word32_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_array(TypedCodeAssemblerVariable::<JSArray>::value(var_js_array)),
            offset_of!(JSArray, length) as i32,
        );
        let elements = TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements);
        if !new_target.to_bool() {
            CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Int32T, Int32T, FixedArrayBase>(
                &raw mut (*this).base.base_code_assembler,
                builtin::CallVarargs,
                TNode::<Object>::from_t_node_context(context),
                target,
                args_count,
                length,
                elements,
            );
        } else {
            CodeAssembler::tail_call_builtin_t_node_object::<
                UnionHeapNumberBigInt,
                Object,
                Int32T,
                Int32T,
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_code_assembler,
                builtin::ConstructVarargs,
                TNode::<Object>::from_t_node_context(context),
                target,
                *optional::<TNode<Object>>::deref_mut(&raw mut new_target),
                args_count,
                length,
                elements,
            );
        }
        bind!(this, if_double);
        let length = CodeAssembler::unsigned(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_array(TypedCodeAssemblerVariable::<JSArray>::value(var_js_array)),
                offset_of!(JSArray, length) as i32,
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(length),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_smiorobject,
            GotoHint::None,
        );
        Self::call_or_construct_double_varargs(
            this,
            target,
            new_target,
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_double_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
                    rt::EMPTY.as_ptr(),
                ),
            ),
            length,
            args_count,
            context,
            TypedCodeAssemblerVariable::<Int32T>::value(var_elements_kind),
        );
    }

    pub unsafe fn call_receiver(this: *mut Self, id: Builtin, receiver: optional<TNode<UnionHeapNumberBigInt>>) {
        let bitfield = CodeAssembler::unchecked_parameter::<Word32T>(
            &raw mut (*this).base.base_code_assembler,
            CallTrampolineBaselineCompactDescriptorParameterIndices::BitField as i32,
        );
        let argc = CodeAssembler::signed(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                { BIT_FIELD_SHIFT_0 },
                { BitFieldU32_0_8::MASK_U32 },
            >(this as *mut CodeStubAssembler, bitfield)),
        );
        let slot = CodeAssembler::change_uint32_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::decode_word32::<
                { BIT_FIELD_SHIFT_8 },
                { BIT_FIELD_MASK_8 },
            >(this as *mut CodeStubAssembler, bitfield)),
        );
        Self::call_receiver_int32_t_call_trampoline_baseline_compact_descriptor(this, id, argc, slot, receiver);
    }

    pub unsafe fn call_receiver_int32_t_call_trampoline_baseline_descriptor(
        this: *mut Self,
        id: Builtin,
        argc: TNode<Int32T>,
        slot: TNode<UintPtrT>,
        maybe_receiver: optional<TNode<UnionHeapNumberBigInt>>,
    ) {
        let target = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            CallTrampolineBaselineDescriptorParameterIndices::Function as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1194_VALUE.p() }),
        );
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        rt::object!(
            function_2<TNode<UnionHeapNumberBigInt>>,
            receiver = function_2::<TNode<UnionHeapNumberBigInt>>::construct::<
                CallReceiverClosure<CallTrampolineBaselineDescriptor>,
            >(CallReceiverClosure::<CallTrampolineBaselineDescriptor> {
                this_: this,
                maybe_receiver,
                argc,
                _of: std::marker::PhantomData
            })
        );
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            target,
            &mut rt::scoped(function_2::<TNode<UnionHeapNumberBigInt>>::new_copy(receiver)).0,
            context,
            TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Int32T>(
            &raw mut (*this).base.base_code_assembler,
            id,
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
    }

    pub unsafe fn call_receiver_int32_t_call_trampoline_baseline_compact_descriptor(
        this: *mut Self,
        id: Builtin,
        argc: TNode<Int32T>,
        slot: TNode<UintPtrT>,
        maybe_receiver: optional<TNode<UnionHeapNumberBigInt>>,
    ) {
        let target = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            CallTrampolineBaselineCompactDescriptorParameterIndices::Function as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1004_VALUE.p() }),
        );
        let context = CodeStubAssembler::load_context_from_baseline(this as *mut CodeStubAssembler);
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(this as *mut CodeStubAssembler);
        rt::object!(
            function_2<TNode<UnionHeapNumberBigInt>>,
            receiver = function_2::<TNode<UnionHeapNumberBigInt>>::construct::<
                CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
            >(CallReceiverClosure::<CallTrampolineBaselineCompactDescriptor> {
                this_: this,
                maybe_receiver,
                argc,
                _of: std::marker::PhantomData
            })
        );
        TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            target,
            &mut rt::scoped(function_2::<TNode<UnionHeapNumberBigInt>>::new_copy(receiver)).0,
            context,
            TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        CodeAssembler::tail_call_builtin_builtin::<UnionHeapNumberBigInt, Int32T>(
            &raw mut (*this).base.base_code_assembler,
            id,
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverClosure<Descriptor> {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub maybe_receiver: optional<TNode<UnionHeapNumberBigInt>>,
    pub argc: TNode<Int32T>,
    pub _of: std::marker::PhantomData<Descriptor>,
}

impl<Descriptor: Copy> CallReceiverClosure<Descriptor> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        if (*this).maybe_receiver.to_bool() {
            *optional::<TNode<UnionHeapNumberBigInt>>::deref(&raw const (*this).maybe_receiver)
        } else {
            rt::local!(
                args = CodeStubArguments::construct_int32_t((*this).this_ as *mut CodeStubAssembler, (*this).argc)
            );
            CodeStubArguments::get_receiver(args)
        }
    }
}

impl<Descriptor: Copy> Call<TNode<UnionHeapNumberBigInt>, 0> for CallReceiverClosure<Descriptor> {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { CallReceiverClosure::<Descriptor>::call(this) }
}

impl Generate {
    pub unsafe fn CallWithArrayLike(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallWithArrayLikeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWithArrayLike".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            565,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallWithArrayLike);
        CallWithArrayLikeAssembler::generate_call_with_array_like_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLikeAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallWithArrayLikeAssembler {
    pub unsafe fn generate_call_with_array_like_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithArrayLikeDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_881_VALUE.p() }),
        );
        let new_target = optional::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let arguments_list = Self::parameter::<Object>(
            this,
            CallWithArrayLikeDescriptorParameterIndices::ArgumentsList,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_904_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CallWithArrayLikeDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1020_VALUE.p() }),
        );
        CallOrConstructBuiltinsAssembler::call_or_construct_with_array_like(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallWithArrayLikeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CallWithArrayLikeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithArrayLikeAssembler) { CallWithArrayLikeAssembler::destroy(this) }
}

impl Generate {
    /// TODO(ishell): not used, consider removing.
    pub unsafe fn CallWithArrayLike_WithFeedback(state: *mut CodeAssemblerState) {
        // TODO(ishell): not used, consider removing.
        rt::object!(assembler = CallWithArrayLikeWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWithArrayLike_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            574,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CallWithArrayLike_WithFeedback,
        );
        CallWithArrayLikeWithFeedbackAssembler::generate_call_with_array_like_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLikeWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallWithArrayLikeWithFeedbackAssembler {
    pub unsafe fn generate_call_with_array_like_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_206_VALUE.p() }),
        );
        let new_target = optional::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let arguments_list = Self::parameter::<Object>(
            this,
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::ArgumentsList,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_10_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_820_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1163_VALUE.p() }),
        );
        let slot = Self::unchecked_parameter(this, CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_110_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<UnionHeapNumberBigInt>>);
            function_2::<TNode<UnionHeapNumberBigInt>>::construct::<GenerateCallWithArrayLikeWithFeedbackImplClosure>(
                t.p(),
                GenerateCallWithArrayLikeWithFeedbackImplClosure { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                target,
                t.live(),
                context,
                TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
                slot,
            );
        }
        CallOrConstructBuiltinsAssembler::call_or_construct_with_array_like(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            arguments_list,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallWithArrayLikeWithFeedbackImplClosure {
    pub receiver: TNode<UnionHeapNumberBigInt>,
}

impl GenerateCallWithArrayLikeWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }
}

impl CallWithArrayLikeWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
        // TODO(ishell): not used, consider removing.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallWithArrayLikeWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // TODO(ishell): not used, consider removing.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CallWithArrayLikeWithFeedbackDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::unchecked_parameter::<UintPtrT>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallWithArrayLikeWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithArrayLikeWithFeedbackAssembler) {
        CallWithArrayLikeWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<UnionHeapNumberBigInt>, 0> for GenerateCallWithArrayLikeWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        GenerateCallWithArrayLikeWithFeedbackImplClosure::call(this)
    }
}

impl Generate {
    pub unsafe fn CallWithSpread(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallWithSpreadAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWithSpread".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            587,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallWithSpread);
        CallWithSpreadAssembler::generate_call_with_spread_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallWithSpreadAssembler {
    pub unsafe fn generate_call_with_spread_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithSpreadDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_768_VALUE.p() }),
        );
        let new_target = optional::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let spread = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithSpreadDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1983_VALUE.p() }),
        );
        let args_count = Self::unchecked_parameter(this, CallWithSpreadDescriptorParameterIndices::ArgumentsCount);
        let context = Self::parameter::<Context>(
            this,
            CallWithSpreadDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1037_VALUE.p() }),
        );
        CallOrConstructBuiltinsAssembler::call_or_construct_with_spread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallWithSpreadDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: CallWithSpreadDescriptorParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadAssembler) { CallWithSpreadAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn CallWithSpread_Baseline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallWithSpreadBaselineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWithSpread_Baseline".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            596,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallWithSpread_Baseline);
        CallWithSpreadBaselineAssembler::generate_call_with_spread_baseline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallWithSpreadBaselineAssembler {
    pub unsafe fn generate_call_with_spread_baseline_impl(this: *mut Self) {
        let target = Self::parameter(
            this,
            CallWithSpreadBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1238_VALUE.p() }),
        );
        let new_target = optional::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let spread = Self::parameter(
            this,
            CallWithSpreadBaselineDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_35_VALUE.p() }),
        );
        let args_count =
            Self::unchecked_parameter::<Int32T>(this, CallWithSpreadBaselineDescriptorParameterIndices::ArgumentsCount);
        let context = CodeStubAssembler::load_context_from_baseline(&raw mut (*this).base.base);
        let feedback_vector = CodeStubAssembler::load_feedback_vector_from_baseline(&raw mut (*this).base.base);
        let slot = Self::unchecked_parameter::<UintPtrT>(this, CallWithSpreadBaselineDescriptorParameterIndices::Slot);
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, args_count));
        {
            rt::temp!(t, function_2<TNode<UnionHeapNumberBigInt>>);
            function_2::<TNode<UnionHeapNumberBigInt>>::construct::<GenerateCallWithSpreadBaselineImplClosure>(
                t.p(),
                GenerateCallWithSpreadBaselineImplClosure { args: *args },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                target,
                t.live(),
                context,
                TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
                slot,
            );
        }
        CallOrConstructBuiltinsAssembler::call_or_construct_with_spread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallWithSpreadBaselineImplClosure {
    pub args: CodeStubArguments,
}

impl GenerateCallWithSpreadBaselineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        CodeStubArguments::get_receiver(&raw const (*this).args)
    }
}

impl CallWithSpreadBaselineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CallWithSpreadBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeAssembler::parameter_js_any(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallWithSpreadBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallWithSpreadBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadBaselineAssembler) { CallWithSpreadBaselineAssembler::destroy(this) }
}

impl Call<TNode<UnionHeapNumberBigInt>, 0> for GenerateCallWithSpreadBaselineImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        GenerateCallWithSpreadBaselineImplClosure::call(this)
    }
}

impl Generate {
    pub unsafe fn CallWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallWithSpreadWithFeedbackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallWithSpread_WithFeedback".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            611,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallWithSpread_WithFeedback);
        CallWithSpreadWithFeedbackAssembler::generate_call_with_spread_with_feedback_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallWithSpreadWithFeedbackAssembler {
    pub unsafe fn generate_call_with_spread_with_feedback_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1283_VALUE.p() }),
        );
        let new_target = optional::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let spread = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1556_VALUE.p() }),
        );
        let args_count = Self::unchecked_parameter::<Int32T>(
            this,
            CallWithSpreadWithFeedbackDescriptorParameterIndices::ArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1481_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            CallWithSpreadWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1293_VALUE.p() }),
        );
        let slot =
            Self::unchecked_parameter::<UintPtrT>(this, CallWithSpreadWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_559_VALUE.p() }),
        );
        {
            rt::temp!(t, function_2<TNode<UnionHeapNumberBigInt>>);
            function_2::<TNode<UnionHeapNumberBigInt>>::construct::<GenerateCallWithSpreadWithFeedbackImplClosure>(
                t.p(),
                GenerateCallWithSpreadWithFeedbackImplClosure { receiver },
            );
            TorqueGeneratedExportedMacrosAssembler::CollectCallFeedback(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                target,
                t.live(),
                context,
                TNodeFeedbackVector::from_t_node_feedback_vector(feedback_vector),
                slot,
            );
        }
        CallOrConstructBuiltinsAssembler::call_or_construct_with_spread(
            this as *mut CallOrConstructBuiltinsAssembler,
            target,
            new_target,
            spread,
            args_count,
            context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCallWithSpreadWithFeedbackImplClosure {
    pub receiver: TNode<UnionHeapNumberBigInt>,
}

impl GenerateCallWithSpreadWithFeedbackImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> { (*this).receiver }
}

impl CallWithSpreadWithFeedbackAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallWithSpreadWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallWithSpreadWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallWithSpreadWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadWithFeedbackAssembler) {
        CallWithSpreadWithFeedbackAssembler::destroy(this)
    }
}

impl Call<TNode<UnionHeapNumberBigInt>, 0> for GenerateCallWithSpreadWithFeedbackImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<UnionHeapNumberBigInt> {
        GenerateCallWithSpreadWithFeedbackImplClosure::call(this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn get_compatible_receiver(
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
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_holder = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(
                TNode::<HeapObject>::from_t_node_js_receiver(receiver),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            holder_loop = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_holder as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holder_found = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_holder as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holder_next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, holder_loop);
        bind!(this, holder_loop);
        {
            // Find the template to compare against the {signature}. We don't
            // bother checking that the template is a FunctionTemplateInfo here,
            // but instead do that as part of the template loop below. The only
            // thing we care about is that the template is actually a HeapObject.
            let holder = TypedCodeAssemblerVariable::<HeapObject>::value(var_holder);
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                var_template = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(
                    TNode::<HeapObject>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        holder
                    )),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            rt::object!(
                template_map_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_template as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                template_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_template as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                template_from_closure = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_template as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, template_map_loop);
            bind!(this, template_map_loop);
            // Load the constructor field from the current map (in the
            // {var_template} variable), and see if that is a HeapObject.
            // If it's a Smi then it is non-instance prototype on some
            // initial map, which cannot be the case for API instances.
            let constructor = CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_template),
                offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(constructor),
                )),
                holder_next,
                GotoHint::None,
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
            TypedCodeAssemblerVariable::<HeapObject>::assign(var_template, cast_2!(this, constructor));
            let template_type = CodeStubAssembler::load_instance_type(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_template),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_function_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(template_type),
                )),
                template_from_closure,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_map_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Int32T>::from_t_node_uint16_t(template_type),
                )),
                template_map_loop,
                template_loop,
                BranchHint::None,
            );
            bind!(this, template_from_closure);
            // The first case from above, where we load the template from the
            // SharedFunctionInfo of the closure. We only check that the
            // SharedFunctionInfo::function_data is a HeapObject and blindly
            // use that as a template, since a non-FunctionTemplateInfo objects
            // will be ruled out automatically by the template loop below.
            let template_shared = CodeStubAssembler::load_object_field_shared_function_info(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_template),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            let template_data = TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoUntrustedFunctionData(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                template_shared,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(template_data),
                )),
                holder_next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(var_template, cast_2!(this, template_data));
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, template_loop);
            bind!(this, template_loop);
            // This loop compares the template to the expected {signature},
            // following the chain of parent templates until it hits the
            // end, in which case we continue with the next holder (the
            // hidden prototype) if there's any.
            let current = TypedCodeAssemblerVariable::<HeapObject>::value(var_template);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_heap_object(current),
                    TNode::<UnionObject>::from_t_node_heap_object(signature),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1220_VALUE.p() }),
                )),
                holder_found,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_function_template_info_map(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_map(CodeStubAssembler::load_map(
                        this as *mut CodeStubAssembler,
                        current,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_307_VALUE.p() }),
                )),
                holder_next,
                GotoHint::None,
            );
            let current_rare = CodeStubAssembler::load_object_field_heap_object(
                this as *mut CodeStubAssembler,
                current,
                offset_of!(FunctionTemplateInfo, rare_data) as i32,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_heap_object(current_rare),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_210_VALUE.p() }),
                )),
                holder_next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                var_template,
                CodeStubAssembler::load_object_field_heap_object(
                    this as *mut CodeStubAssembler,
                    current_rare,
                    offset_of!(FunctionTemplateRareData, parent_template) as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, template_loop);
            bind!(this, holder_next);
            // Continue with the hidden prototype of the {holder} if it is a
            // JSGlobalProxy (the hidden prototype can either be null or a
            // JSObject in that case), or throw an illegal invocation exception,
            // since the receiver did not pass the {signature} check.
            let holder_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, holder);
            TypedCodeAssemblerVariable::<HeapObject>::assign(
                var_holder,
                TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                    this as *mut CodeStubAssembler,
                    holder_map,
                )),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_global_proxy_map(
                    this as *mut CodeStubAssembler,
                    holder_map,
                )),
                holder_loop,
                GotoHint::None,
            );
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::IllegalInvocation,
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
            );
        }
        bind!(this, holder_found);
        <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_receiver_t_node(
            &mut CodeAssembler::cast_t_node::<HeapObject>(
                &raw mut (*this).base.base_code_assembler,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_holder),
                rt::EMPTY.as_ptr(),
            ),
        )
    }

    #[inline]
    pub unsafe fn is_access_check_required(mode: CallFunctionTemplateMode) -> bool {
        match mode {
            CallFunctionTemplateMode::Generic
            | CallFunctionTemplateMode::CheckAccess
            | CallFunctionTemplateMode::CheckAccessAndCompatibleReceiver => true,
            CallFunctionTemplateMode::CheckCompatibleReceiver => false,
        }
    }

    /// This calls an API callback by passing a {FunctionTemplateInfo},
    /// does appropriate access and compatible receiver checks.
    pub unsafe fn call_function_template(
        this: *mut Self,
        mode: CallFunctionTemplateMode,
        function_template_info: TNode<FunctionTemplateInfo>,
        argc: TNode<Int32T>,
        mut context: TNode<Context>,
        topmost_script_having_context: TNode<Object>,
    ) {
        rt::local!(args = CodeStubArguments::construct_int32_t(this as *mut CodeStubAssembler, argc));
        rt::object!(
            throw_illegal_invocation = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // For API callbacks the receiver is always a JSReceiver (since
        // they are treated like sloppy mode functions). We might need
        // to perform access checks in the current {context}, depending
        // on whether the "needs access check" bit is set on the receiver
        // _and_ the {function_template_info} doesn't have the "accepts
        // any receiver" bit set.
        let mut receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_receiver_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubArguments::get_receiver(args),
                rt::EMPTY.as_ptr(),
            ),
        );
        if Self::is_access_check_required(mode) {
            let receiver_map = CodeStubAssembler::load_map(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_receiver(receiver),
            );
            rt::object!(
                receiver_needs_access_check = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                receiver_done = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_2::<{ BitFieldBool3U8::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_map_bit_field(
                        this as *mut CodeStubAssembler,
                        receiver_map,
                    )),
                )),
                receiver_done,
                GotoHint::None,
            );
            let function_template_info_flags = CodeStubAssembler::load_object_field_uint32_t(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
                offset_of!(FunctionTemplateInfo, flag) as i32,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool6U32::MASK_BOOL }>(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint32_t(function_template_info_flags),
                )),
                receiver_done,
                receiver_needs_access_check,
                BranchHint::None,
            );
            bind!(this, receiver_needs_access_check);
            CodeAssembler::call_runtime_object_function_id::<JSReceiver, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::AccessCheck,
                TNode::<Object>::from_t_node_context(context),
                receiver,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, receiver_done);
            bind!(this, receiver_done);
        }
        // Figure out the API holder for the {receiver} depending on the
        // {mode} and the signature on the {function_template_info}.
        let holder: TNode<JSReceiver> = match mode {
            CallFunctionTemplateMode::CheckAccess => {
                // We did the access check (including the ToObject) above, so
                // {receiver} is a JSReceiver at this point, and we don't need
                // to perform any "compatible receiver check", so {holder} is
                // actually the {receiver}.
                receiver
            }
            CallFunctionTemplateMode::CheckAccessAndCompatibleReceiver
            | CallFunctionTemplateMode::CheckCompatibleReceiver => {
                // The {function_template_info} has a signature, so look for a compatible
                // holder in the receiver's hidden prototype chain.
                let mut signature = CodeStubAssembler::load_object_field_heap_object(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
                    offset_of!(FunctionTemplateInfo, signature) as i32,
                );
                // TODO(ishell, http://crbug.com/326505377): rename to
                // CheckCompatibleReceiverOrThrow().
                Self::get_compatible_receiver(this, receiver, signature, context)
            }
            CallFunctionTemplateMode::Generic => {
                // If the {function_template_info} doesn't specify any signature, we
                // just use the receiver as the holder for the API callback, otherwise
                // we need to look for a compatible holder in the receiver's hidden
                // prototype chain.
                let mut signature = CodeStubAssembler::load_object_field_heap_object(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
                    offset_of!(FunctionTemplateInfo, signature) as i32,
                );
                {
                    rt::temp!(t, function_2<TNode<JSReceiver>>);
                    rt::temp!(t_2, function_2<TNode<JSReceiver>>);
                    CodeStubAssembler::select::<JSReceiver, { PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER as u8 }>(
                        this as *mut CodeStubAssembler,
                        /* -- */
                        CodeStubAssembler::is_undefined(
                            this as *mut CodeStubAssembler,
                            TNode::<Object>::from_t_node_heap_object(signature),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1846_VALUE.p() }),
                        ),
                        {
                            function_2::<TNode<JSReceiver>>::construct::<
                                CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2,
                            >(
                                t.p(),
                                CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2 {
                                    receiver: &raw mut receiver,
                                },
                            );
                            t.live()
                        },
                        {
                            function_2::<TNode<JSReceiver>>::construct::<
                                CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure,
                            >(
                                t_2.p(),
                                CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure {
                                    this_: this,
                                    receiver: &raw mut receiver,
                                    signature: &raw mut signature,
                                    context: &raw mut context,
                                },
                            );
                            t_2.live()
                        },
                        BranchHint::None,
                    )
                }
            }
        };
        let callback_data = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data) as i32,
        );
        // If the function doesn't have an associated C++ code to execute, just
        // return the receiver as would an empty function do (see
        // handle_api_call_helper).
        {
            rt::object!(
                if_continue = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_the_hole(
                    this as *mut CodeStubAssembler,
                    callback_data,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_235_VALUE.p() }),
                )),
                if_continue,
                GotoHint::None,
            );
            CodeStubArguments::pop_and_return(args, TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(receiver));
            CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_continue);
        }
        // Perform the actual API callback invocation via CallApiCallback.
        match mode {
            CallFunctionTemplateMode::Generic => {
                CodeAssembler::tail_call_builtin_t_node_t_node::<Int32T, Object, FunctionTemplateInfo>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::CallApiCallbackGeneric,
                    TNode::<Object>::from_t_node_context(context),
                    CodeStubAssembler::truncate_int_ptr_to_int32(
                        this as *mut CodeStubAssembler,
                        CodeStubArguments::get_length_without_receiver(args),
                    ),
                    topmost_script_having_context,
                    function_template_info,
                );
            }
            CallFunctionTemplateMode::CheckAccess
            | CallFunctionTemplateMode::CheckAccessAndCompatibleReceiver
            | CallFunctionTemplateMode::CheckCompatibleReceiver => {
                let callback_address = CodeStubAssembler::load_function_template_info_js_callback_ptr(
                    this as *mut CodeStubAssembler,
                    function_template_info,
                );
                CodeAssembler::tail_call_builtin_t_node_t_node::<RawPtrT, Int32T, FunctionTemplateInfo>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::CallApiCallbackOptimized,
                    TNode::<Object>::from_t_node_context(context),
                    callback_address,
                    CodeStubAssembler::truncate_int_ptr_to_int32(
                        this as *mut CodeStubAssembler,
                        CodeStubArguments::get_length_without_receiver(args),
                    ),
                    function_template_info,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2 {
    pub receiver: *mut TNode<JSReceiver>,
}

impl CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSReceiver> { *(*this).receiver }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure {
    pub this_: *mut CallOrConstructBuiltinsAssembler,
    pub receiver: *mut TNode<JSReceiver>,
    pub signature: *mut TNode<HeapObject>,
    pub context: *mut TNode<Context>,
}

impl CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSReceiver> {
        CallOrConstructBuiltinsAssembler::get_compatible_receiver(
            (*this).this_,
            *(*this).receiver,
            *(*this).signature,
            *(*this).context,
        )
    }
}

impl Call<TNode<JSReceiver>, 0> for CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSReceiver> {
        CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure_2::call(this)
    }
}

impl Call<TNode<JSReceiver>, 0> for CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<JSReceiver> {
        CallOrConstructBuiltinsAssemblerCallFunctionTemplateClosure::call(this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_Generic(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallFunctionTemplateGenericAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallFunctionTemplate_Generic".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            865,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CallFunctionTemplate_Generic);
        CallFunctionTemplateGenericAssembler::generate_call_function_template_generic_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateGenericAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallFunctionTemplateGenericAssembler {
    pub unsafe fn generate_call_function_template_generic_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            CallFunctionTemplateGenericDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1384_VALUE.p() }),
        );
        let function_template_info = Self::unchecked_parameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateGenericDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc = Self::unchecked_parameter::<Int32T>(
            this,
            CallFunctionTemplateGenericDescriptorParameterIndices::ArgumentsCount,
        );
        // This builtin is called from IC where the topmost script-having context is
        // known precisely and from Builtin::kHandleApiCallOrConstruct where the
        // caller context is not guranteed to be known.
        let topmost_script_having_context = Self::parameter::<Object>(
            this,
            CallFunctionTemplateGenericDescriptorParameterIndices::TopmostScriptHavingContext,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1231_VALUE.p() }),
        );
        CallOrConstructBuiltinsAssembler::call_function_template(
            this as *mut CallOrConstructBuiltinsAssembler,
            CallFunctionTemplateMode::Generic,
            function_template_info,
            argc,
            context,
            topmost_script_having_context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateGenericDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateGenericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateGenericAssembler) {
        CallFunctionTemplateGenericAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccess(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallFunctionTemplateCheckAccessAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallFunctionTemplate_CheckAccess".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            880,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CallFunctionTemplate_CheckAccess,
        );
        CallFunctionTemplateCheckAccessAssembler::generate_call_function_template_check_access_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateCheckAccessAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallFunctionTemplateCheckAccessAssembler {
    pub unsafe fn generate_call_function_template_check_access_impl(this: *mut Self) {
        let context = Self::parameter(
            this,
            CallFunctionTemplateDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1222_VALUE.p() }),
        );
        let function_template_info = Self::unchecked_parameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc =
            Self::unchecked_parameter::<Int32T>(this, CallFunctionTemplateDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        CallOrConstructBuiltinsAssembler::call_function_template(
            this as *mut CallOrConstructBuiltinsAssembler,
            CallFunctionTemplateMode::CheckAccess,
            function_template_info,
            argc,
            context,
            TNode::<Object>::from_t_node_context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CallFunctionTemplateDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateCheckAccessAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateCheckAccessAssembler) {
        CallFunctionTemplateCheckAccessAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckCompatibleReceiver(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallFunctionTemplateCheckCompatibleReceiverAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallFunctionTemplate_CheckCompatibleReceiver".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            895,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CallFunctionTemplate_CheckCompatibleReceiver,
        );
        CallFunctionTemplateCheckCompatibleReceiverAssembler::generate_call_function_template_check_compatible_receiver_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateCheckCompatibleReceiverAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallFunctionTemplateCheckCompatibleReceiverAssembler {
    pub unsafe fn generate_call_function_template_check_compatible_receiver_impl(this: *mut Self) {
        let context = Self::parameter(
            this,
            CallFunctionTemplateDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_194_VALUE.p() }),
        );
        let function_template_info = Self::unchecked_parameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc =
            Self::unchecked_parameter::<Int32T>(this, CallFunctionTemplateDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        CallOrConstructBuiltinsAssembler::call_function_template(
            this as *mut CallOrConstructBuiltinsAssembler,
            CallFunctionTemplateMode::CheckCompatibleReceiver,
            function_template_info,
            argc,
            context,
            TNode::<Object>::from_t_node_context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CallFunctionTemplateDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateCheckCompatibleReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateCheckCompatibleReceiverAssembler) {
        CallFunctionTemplateCheckCompatibleReceiverAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccessAndCompatibleReceiver(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CallFunctionTemplate_CheckAccessAndCompatibleReceiver".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            910,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver,
        );
        CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler::generate_call_function_template_check_access_and_compatible_receiver_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler {
    pub unsafe fn generate_call_function_template_check_access_and_compatible_receiver_impl(this: *mut Self) {
        let context = Self::parameter(
            this,
            CallFunctionTemplateDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1077_VALUE.p() }),
        );
        let function_template_info = Self::unchecked_parameter::<FunctionTemplateInfo>(
            this,
            CallFunctionTemplateDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc =
            Self::unchecked_parameter::<Int32T>(this, CallFunctionTemplateDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        CallOrConstructBuiltinsAssembler::call_function_template(
            this as *mut CallOrConstructBuiltinsAssembler,
            CallFunctionTemplateMode::CheckAccessAndCompatibleReceiver,
            function_template_info,
            argc,
            context,
            TNode::<Object>::from_t_node_context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CallFunctionTemplateDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CallFunctionTemplateDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler) {
        CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn HandleApiCallOrConstruct(state: *mut CodeAssemblerState) {
        rt::object!(assembler = HandleApiCallOrConstructAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"HandleApiCallOrConstruct".as_ptr(),
            c"../../src/builtins/builtins-call-gen.cc".as_ptr(),
            924,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::HandleApiCallOrConstruct);
        HandleApiCallOrConstructAssembler::generate_handle_api_call_or_construct_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleApiCallOrConstructAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

impl HandleApiCallOrConstructAssembler {
    pub unsafe fn generate_handle_api_call_or_construct_impl(this: *mut Self) {
        let target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1512_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            JSTrampolineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_773_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            JSTrampolineDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2021_VALUE.p() }),
        );
        let argc =
            Self::unchecked_parameter::<Int32T>(this, JSTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let dispatch_handle = Self::unchecked_parameter::<JSDispatchHandleT>(
            this,
            JSTrampolineDescriptorParameterIndices::DispatchHandle,
        );
        rt::object!(
            if_call = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_construct = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2019_VALUE.p() }),
            )),
            if_call,
            if_construct,
            BranchHint::None,
        );
        bind_2!(this, if_call);
        let shared = TorqueGeneratedExportedMacrosAssembler::LoadJSFunctionSharedFunctionInfo(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_function_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    target,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        let function_template_info = <CodeAssemblerCheckedNode<Object, true>>::to_function_template_info_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadSharedFunctionInfoUntrustedFunctionData(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    shared,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        // The topmost script-having context is not guaranteed to be equal to
        // current context at this point. For example, if target function was
        // called via Function.prototype.call or other similar builtins, or if it
        // was called directly from C++ via Execution::Call*(). So we pass
        // kNoContext in order to ensure that Isolate::get_incumbent_context()
        // does the right thing (by taking a slow path).
        let topmost_script_having_context =
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(&raw mut (*this).base.base));
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        CodeAssembler::tail_call_builtin_t_node_t_node::<FunctionTemplateInfo, Int32T, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CallFunctionTemplate_Generic,
            TNode::<Object>::from_t_node_context(context),
            function_template_info,
            argc,
            topmost_script_having_context,
        );
        bind_2!(this, if_construct);
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        CodeAssembler::tail_call_js_builtin(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::HandleApiConstruct,
            TNode::<Object>::from_t_node_context(context),
            TNode::<Object>::from_t_node_js_any(target),
            new_target,
            argc,
            dispatch_handle,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CallOrConstructBuiltinsAssembler::destroy(this as *mut CallOrConstructBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CallOrConstructBuiltinsAssembler::construct(this as *mut CallOrConstructBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: JSTrampolineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for HandleApiCallOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleApiCallOrConstructAssembler) { HandleApiCallOrConstructAssembler::destroy(this) }
}
