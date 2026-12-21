// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-call-gen.cc, src/builtins/builtins-call-gen.h

use std::marker::PhantomData;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BIT_FIELD_MASK_8, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_8, BitField};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins::{Builtin, Builtins, CallOrConstructMode, Generate};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_106_VALUE, SOURCE_LOCATION_IMPL_1078_VALUE, SOURCE_LOCATION_IMPL_1116_VALUE,
    SOURCE_LOCATION_IMPL_1212_VALUE, SOURCE_LOCATION_IMPL_1214_VALUE, SOURCE_LOCATION_IMPL_1222_VALUE,
    SOURCE_LOCATION_IMPL_125_VALUE, SOURCE_LOCATION_IMPL_1297_VALUE, SOURCE_LOCATION_IMPL_1336_VALUE,
    SOURCE_LOCATION_IMPL_1338_VALUE, SOURCE_LOCATION_IMPL_1390_VALUE, SOURCE_LOCATION_IMPL_1496_VALUE,
    SOURCE_LOCATION_IMPL_1503_VALUE, SOURCE_LOCATION_IMPL_1527_VALUE, SOURCE_LOCATION_IMPL_1550_VALUE,
    SOURCE_LOCATION_IMPL_1558_VALUE, SOURCE_LOCATION_IMPL_1617_VALUE, SOURCE_LOCATION_IMPL_1652_VALUE,
    SOURCE_LOCATION_IMPL_1660_VALUE, SOURCE_LOCATION_IMPL_1693_VALUE, SOURCE_LOCATION_IMPL_1721_VALUE,
    SOURCE_LOCATION_IMPL_1724_VALUE, SOURCE_LOCATION_IMPL_1751_VALUE, SOURCE_LOCATION_IMPL_1795_VALUE,
    SOURCE_LOCATION_IMPL_1879_VALUE, SOURCE_LOCATION_IMPL_1890_VALUE, SOURCE_LOCATION_IMPL_1921_VALUE,
    SOURCE_LOCATION_IMPL_1927_VALUE, SOURCE_LOCATION_IMPL_192_VALUE, SOURCE_LOCATION_IMPL_1949_VALUE,
    SOURCE_LOCATION_IMPL_1974_VALUE, SOURCE_LOCATION_IMPL_1997_VALUE, SOURCE_LOCATION_IMPL_2026_VALUE,
    SOURCE_LOCATION_IMPL_2038_VALUE, SOURCE_LOCATION_IMPL_25_VALUE, SOURCE_LOCATION_IMPL_307_VALUE,
    SOURCE_LOCATION_IMPL_327_VALUE, SOURCE_LOCATION_IMPL_482_VALUE, SOURCE_LOCATION_IMPL_554_VALUE,
    SOURCE_LOCATION_IMPL_559_VALUE, SOURCE_LOCATION_IMPL_636_VALUE, SOURCE_LOCATION_IMPL_680_VALUE,
    SOURCE_LOCATION_IMPL_706_VALUE, SOURCE_LOCATION_IMPL_708_VALUE, SOURCE_LOCATION_IMPL_72_VALUE,
    SOURCE_LOCATION_IMPL_810_VALUE, SOURCE_LOCATION_IMPL_861_VALUE, SOURCE_LOCATION_IMPL_876_VALUE,
    SOURCE_LOCATION_IMPL_902_VALUE, SOURCE_LOCATION_IMPL_99_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE, PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY, PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER,
    PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubArguments, CodeStubAssembler};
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
    Int32T, JSDispatchHandleT, MachineTypeOfHeapObject, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF, RawPtrT, TNode,
    Uint32T, UintPtrT, Word32T,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{BranchHint, CallApiCallbackMode, ConvertReceiverMode, GotoHint, js_parameter_count};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::arguments::JSArgumentsObject;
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
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData};
use crate::src::objects::union::{JSAny, JSAnyNotSmi};
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOrConstructBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(CallOrConstructBuiltinsAssembler, base: CodeStubAssembler);

impl CallOrConstructBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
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
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for CallOrConstructBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallOrConstructBuiltinsAssembler) { CallOrConstructBuiltinsAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn CallFunction_ReceiverIsNullOrUndefined(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallFunction(masm.raw(), ConvertReceiverMode::NullOrUndefined);
    }

    pub unsafe fn CallFunction_ReceiverIsNotNullOrUndefined(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallFunction(masm.raw(), ConvertReceiverMode::NotNullOrUndefined);
    }

    pub unsafe fn CallFunction_ReceiverIsAny(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallFunction(masm.raw(), ConvertReceiverMode::Any);
    }

    pub unsafe fn CallBoundFunction(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallBoundFunctionImpl(masm.raw());
    }

    pub unsafe fn Call_ReceiverIsNullOrUndefined(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::Call(masm.raw(), ConvertReceiverMode::NullOrUndefined);
    }

    pub unsafe fn Call_ReceiverIsNotNullOrUndefined(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::Call(masm.raw(), ConvertReceiverMode::NotNullOrUndefined);
    }

    pub unsafe fn Call_ReceiverIsAny(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::Call(masm.raw(), ConvertReceiverMode::Any);
    }

    pub unsafe fn CallVarargs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallOrConstructVarargs(masm.raw(), Builtins::Call(ConvertReceiverMode::Any));
    }

    pub unsafe fn CallForwardVarargs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallOrConstructForwardVarargs(
            masm.raw(),
            CallOrConstructMode::Call,
            Builtins::Call(ConvertReceiverMode::Any),
        );
    }

    pub unsafe fn CallFunctionForwardVarargs(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallOrConstructForwardVarargs(
            masm.raw(),
            CallOrConstructMode::Call,
            Builtins::CallFunction(ConvertReceiverMode::Any),
        );
    }

    pub unsafe fn CallApiCallbackGeneric(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallApiCallbackImpl(masm.raw(), CallApiCallbackMode::Generic);
    }

    pub unsafe fn CallApiCallbackOptimizedNoProfiling(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallApiCallbackImpl(masm.raw(), CallApiCallbackMode::OptimizedNoProfiling);
    }

    pub unsafe fn CallApiCallbackOptimized(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallApiCallbackImpl(masm.raw(), CallApiCallbackMode::Optimized);
    }

    pub unsafe fn CallApiGetter(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallApiAccessorImpl(masm.raw(), false, false);
    }

    pub unsafe fn CallNamedInterceptorGetter(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallApiAccessorImpl(masm.raw(), true, false);
    }

    pub unsafe fn CallNamedInterceptorSetter(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CallApiAccessorImpl(masm.raw(), true, true);
    }

    /// TODO(cbruni): Try reusing code between builtin versions to avoid binary
    /// overhead.
    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // TODO(cbruni): Try reusing code between builtin versions to avoid binary
        // overhead.
        rt::object!(assembler = CallReceiverIsNullOrUndefinedBaselineCompactAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsNullOrUndefined_Baseline_Compact".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            101,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsNullOrUndefined_Baseline_Compact);
        assembler.generate_call_receiver_is_null_or_undefined_baseline_compact_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNullOrUndefinedBaselineCompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsNullOrUndefinedBaselineCompactAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsNullOrUndefinedBaselineCompactAssembler {
    pub unsafe fn generate_call_receiver_is_null_or_undefined_baseline_compact_impl(&self) {
        let receiver = self.undefined_constant();
        self.call_receiver(builtin::Call_ReceiverIsNullOrUndefined, optional_3::from_value_6(receiver));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
        // TODO(cbruni): Try reusing code between builtin versions to avoid binary
        // overhead.
    }
}

impl rt::Destroy for CallReceiverIsNullOrUndefinedBaselineCompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNullOrUndefinedBaselineCompactAssembler) {
        CallReceiverIsNullOrUndefinedBaselineCompactAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsNullOrUndefinedBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsNullOrUndefined_Baseline".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            107,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsNullOrUndefined_Baseline);
        assembler.generate_call_receiver_is_null_or_undefined_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNullOrUndefinedBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsNullOrUndefinedBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsNullOrUndefinedBaselineAssembler {
    pub unsafe fn generate_call_receiver_is_null_or_undefined_baseline_impl(&self) {
        let argc =
            self.unchecked_parameter::<Int32T>(CallTrampolineBaselineDescriptorParameterIndices::ActualArgumentsCount);
        let slot = self.unchecked_parameter::<UintPtrT>(CallTrampolineBaselineDescriptorParameterIndices::Slot);
        let receiver = self.undefined_constant();
        self.call_receiver_int32_t_call_trampoline_baseline_descriptor(
            builtin::Call_ReceiverIsNullOrUndefined,
            argc,
            slot,
            optional_3::from_value_6(receiver),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallTrampolineBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNullOrUndefinedBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNullOrUndefinedBaselineAssembler) {
        CallReceiverIsNullOrUndefinedBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline_Compact(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsNotNullOrUndefined_Baseline_Compact".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            116,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsNotNullOrUndefined_Baseline_Compact);
        assembler.generate_call_receiver_is_not_null_or_undefined_baseline_compact_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler {
    pub unsafe fn generate_call_receiver_is_not_null_or_undefined_baseline_compact_impl(&self) {
        self.call_receiver(builtin::Call_ReceiverIsNotNullOrUndefined, optional_3::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }
}

impl rt::Destroy for CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler) {
        CallReceiverIsNotNullOrUndefinedBaselineCompactAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsNotNullOrUndefinedBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsNotNullOrUndefined_Baseline".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            121,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsNotNullOrUndefined_Baseline);
        assembler.generate_call_receiver_is_not_null_or_undefined_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNotNullOrUndefinedBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsNotNullOrUndefinedBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsNotNullOrUndefinedBaselineAssembler {
    pub unsafe fn generate_call_receiver_is_not_null_or_undefined_baseline_impl(&self) {
        let argc =
            self.unchecked_parameter::<Int32T>(CallTrampolineBaselineDescriptorParameterIndices::ActualArgumentsCount);
        let slot = self.unchecked_parameter::<UintPtrT>(CallTrampolineBaselineDescriptorParameterIndices::Slot);
        self.call_receiver_int32_t_call_trampoline_baseline_descriptor(
            builtin::Call_ReceiverIsNotNullOrUndefined,
            argc,
            slot,
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallTrampolineBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNotNullOrUndefinedBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNotNullOrUndefinedBaselineAssembler) {
        CallReceiverIsNotNullOrUndefinedBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline_Compact(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsAnyBaselineCompactAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsAny_Baseline_Compact".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            129,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsAny_Baseline_Compact);
        assembler.generate_call_receiver_is_any_baseline_compact_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsAnyBaselineCompactAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsAnyBaselineCompactAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsAnyBaselineCompactAssembler {
    pub unsafe fn generate_call_receiver_is_any_baseline_compact_impl(&self) {
        self.call_receiver(builtin::Call_ReceiverIsAny, optional_3::from_nullopt_t(NULLOPT));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }
}

impl rt::Destroy for CallReceiverIsAnyBaselineCompactAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsAnyBaselineCompactAssembler) {
        CallReceiverIsAnyBaselineCompactAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsAnyBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsAny_Baseline".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            133,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsAny_Baseline);
        assembler.generate_call_receiver_is_any_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsAnyBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsAnyBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsAnyBaselineAssembler {
    pub unsafe fn generate_call_receiver_is_any_baseline_impl(&self) {
        let argc =
            self.unchecked_parameter::<Int32T>(CallTrampolineBaselineDescriptorParameterIndices::ActualArgumentsCount);
        let slot = self.unchecked_parameter::<UintPtrT>(CallTrampolineBaselineDescriptorParameterIndices::Slot);
        self.call_receiver_int32_t_call_trampoline_baseline_descriptor(
            builtin::Call_ReceiverIsAny,
            argc,
            slot,
            optional_3::from_nullopt_t(NULLOPT),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallTrampolineBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsAnyBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsAnyBaselineAssembler) {
        CallReceiverIsAnyBaselineAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsNullOrUndefinedWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsNullOrUndefined_WithFeedback".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            140,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsNullOrUndefined_WithFeedback);
        assembler.generate_call_receiver_is_null_or_undefined_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsNullOrUndefinedWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    pub unsafe fn generate_call_receiver_is_null_or_undefined_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_482_VALUE.p() }),
        );
        let argc = self
            .unchecked_parameter::<Int32T>(CallTrampolineWithFeedbackDescriptorParameterIndices::ActualArgumentsCount);
        let context = self.parameter::<Context>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1558_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1297_VALUE.p() }),
        );
        let slot = self.unchecked_parameter::<UintPtrT>(CallTrampolineWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = self.parameter::<JSAny>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1652_VALUE.p() }),
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped::<function_3<TNode<JSAny>>>(rt::function!(move || receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.tail_call_builtin_with_2_args::<JSAny, Int32T>(
            builtin::Call_ReceiverIsNullOrUndefined,
            TNode::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNullOrUndefinedWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNullOrUndefinedWithFeedbackAssembler) {
        CallReceiverIsNullOrUndefinedWithFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsNotNullOrUndefined_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsNotNullOrUndefined_WithFeedback".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            154,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsNotNullOrUndefined_WithFeedback);
        assembler.generate_call_receiver_is_not_null_or_undefined_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    pub unsafe fn generate_call_receiver_is_not_null_or_undefined_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1927_VALUE.p() }),
        );
        let argc = self
            .unchecked_parameter::<Int32T>(CallTrampolineWithFeedbackDescriptorParameterIndices::ActualArgumentsCount);
        let context = self.parameter::<Context>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_99_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_327_VALUE.p() }),
        );
        let slot = self.unchecked_parameter::<UintPtrT>(CallTrampolineWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = self.parameter::<JSAny>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1751_VALUE.p() }),
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped::<function_3<TNode<JSAny>>>(rt::function!(move || receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.tail_call_builtin_with_2_args::<JSAny, Int32T>(
            builtin::Call_ReceiverIsNotNullOrUndefined,
            TNode::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler) {
        CallReceiverIsNotNullOrUndefinedWithFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn Call_ReceiverIsAny_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallReceiverIsAnyWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"Call_ReceiverIsAny_WithFeedback".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            167,
        );
        assembler.emit_builtin_prolog(builtin::Call_ReceiverIsAny_WithFeedback);
        assembler.generate_call_receiver_is_any_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverIsAnyWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallReceiverIsAnyWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallReceiverIsAnyWithFeedbackAssembler {
    pub unsafe fn generate_call_receiver_is_any_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::Function,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1795_VALUE.p() }),
        );
        let argc = self
            .unchecked_parameter::<Int32T>(CallTrampolineWithFeedbackDescriptorParameterIndices::ActualArgumentsCount);
        let context = self.parameter::<Context>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_708_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_876_VALUE.p() }),
        );
        let slot = self.unchecked_parameter::<UintPtrT>(CallTrampolineWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = self.parameter::<JSAny>(
            CallTrampolineWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_125_VALUE.p() }),
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped::<function_3<TNode<JSAny>>>(rt::function!(move || receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.tail_call_builtin_with_2_args::<JSAny, Int32T>(
            builtin::Call_ReceiverIsAny,
            TNode::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallTrampolineWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallReceiverIsAnyWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallReceiverIsAnyWithFeedbackAssembler) {
        CallReceiverIsAnyWithFeedbackAssembler::destroy(&*this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn call_or_construct_with_array_like(
        &self,
        target: TNode<JSAny>,
        new_target: optional_3<TNode<Object>>,
        arguments_list: TNode<Object>,
        context: TNode<Context>,
    ) {
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_arguments =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_array = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Perform appropriate checks on {target} (and {new_target} first).
        if !new_target.to_bool() {
            // Check that {target} is Callable.
            rt::object!(
                if_target_callable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_target_not_callable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(target))),
                if_target_not_callable,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_callable(cast!(self, target, JSAny, HeapObject))),
                if_target_callable,
                if_target_not_callable,
                BranchHint::None,
            );
            self.bind(if_target_not_callable);
            self.call_runtime_with_2_args_2::<Object, JSAny, InternalizedString>(
                FunctionId::ThrowTargetNonFunction,
                TNode::from_t_node_context(context),
                target,
                self.heap_constant_no_hole::<InternalizedString, Handle_2<InternalizedString>>(
                    self.isolate().factory().function_prototype_apply_string(),
                ),
            );
            self.unreachable();
            self.bind(if_target_callable);
        } else {
            // Check that {target} is a Constructor.
            rt::object!(
                if_target_constructor =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_target_not_constructor =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(target))),
                if_target_not_constructor,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_constructor(cast!(self, target, JSAny, HeapObject))),
                if_target_constructor,
                if_target_not_constructor,
                BranchHint::None,
            );
            self.bind(if_target_not_constructor);
            self.call_runtime_with_arg_2::<Object, JSAny>(
                FunctionId::ThrowNotConstructor,
                TNode::from_t_node_context(context),
                target,
            );
            self.unreachable();
            self.bind(if_target_constructor);
            // Check that {new_target} is a Constructor.
            rt::object!(
                if_new_target_constructor =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_new_target_not_constructor =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(*new_target.deref_mut_2()))),
                if_new_target_not_constructor,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_constructor(cast!(self, *new_target.deref_mut_2(), Object, HeapObject))),
                if_new_target_constructor,
                if_new_target_not_constructor,
                BranchHint::None,
            );
            self.bind(if_new_target_not_constructor);
            self.call_runtime_with_arg::<Object>(
                FunctionId::ThrowNotConstructor,
                TNode::from_t_node_context(context),
                *new_target.deref_mut_2(),
            );
            self.unreachable();
            self.bind(if_new_target_constructor);
        }
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(arguments_list))),
            if_runtime,
            GotoHint::None,
        );
        let arguments_list_map = self.load_map(cast!(self, arguments_list, Object, HeapObject));
        let native_context = self.load_native_context(context);
        // Check if {arguments_list} is an (unmodified) arguments object.
        let sloppy_arguments_map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::SLOPPY_ARGUMENTS_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(arguments_list_map),
                TNode::from_t_node_map(sloppy_arguments_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_902_VALUE.p() }),
            )),
            if_arguments,
            GotoHint::None,
        );
        let strict_arguments_map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::STRICT_ARGUMENTS_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(arguments_list_map),
                TNode::from_t_node_map(strict_arguments_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_636_VALUE.p() }),
            )),
            if_arguments,
            GotoHint::None,
        );
        // Check if {arguments_list} is a fast JSArray.
        self.branch_integral_t(
            TNode::from_t_node(self.is_js_array_map(arguments_list_map)),
            if_array,
            if_runtime,
            BranchHint::None,
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_length = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        self.bind(if_array);
        let kind = self.load_map_elements_kind(arguments_list_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_elements_kind_greater_than(kind, ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND),
            ),
            if_runtime,
            GotoHint::None,
        );
        let js_object = cast!(self, arguments_list, Object, JSObject);
        // Try to extract the elements from a JSArray object.
        var_elements.assign(self.load_elements(js_object));
        var_length.assign(self.unsigned(TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
            TNode::from_t_node_js_object(js_object),
            offset_of!(JSArray, length) as i32,
        ))));
        // Holey arrays and double backing stores need special treatment.
        const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
        const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
        const { assert!(ElementsKind::PACKED_ELEMENTS as i32 == 2) };
        const { assert!(ElementsKind::HOLEY_ELEMENTS as i32 == 3) };
        const { assert!(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32 == 4) };
        const { assert!(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32 == 5) };
        const { assert!(ElementsKind::LAST_FAST_ELEMENTS_KIND as i32 == ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32) };
        self.branch_integral_t(
            TNode::from_t_node_int32_t(self.word32_and(kind, self.int32_constant(1))),
            if_holey_array,
            if_done,
            BranchHint::None,
        );
        self.bind(if_holey_array);
        // For holey JSArrays we need to check that the array prototype chain
        // protector is intact and our prototype is the Array.prototype actually.
        self.goto_if_not(
            TNode::from_t_node(self.is_prototype_initial_array_prototype(context, arguments_list_map)),
            if_runtime,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_no_elements_protector_cell_invalid()),
            if_runtime,
            if_done,
            BranchHint::None,
        );
        self.bind(if_arguments);
        let js_arguments = cast!(self, arguments_list, Object, JSArgumentsObject);
        // Try to extract the elements from a JSArgumentsObject with standard map.
        let length = self.load_js_arguments_object_length(context, js_arguments);
        let elements = self.load_elements(TNode::from_t_node_js_arguments_object(js_arguments));
        let elements_length = self.load_fixed_array_base_length(elements);
        self.goto_if_not(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(length),
                TNode::from_t_node_smi(self.smi_tag(elements_length)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1997_VALUE.p() }),
            )),
            if_runtime,
            GotoHint::None,
        );
        var_elements.assign(elements);
        var_length
            .assign(self.unsigned(TNode::from_t_node_int32_t(self.smi_to_int32(cast!(self, length, Object, Smi)))));
        self.goto(if_done);
        self.bind(if_runtime);
        // Ask the runtime to create the list (actually a FixedArray).
        var_elements.assign(cast!(
            self,
            self.call_runtime_with_arg::<Object>(
                FunctionId::CreateListFromArrayLike,
                TNode::from_t_node_context(context),
                arguments_list
            ),
            Object,
            FixedArrayBase
        ));
        var_length.assign(self.load_fixed_array_base_length_as_uint32(var_elements.value()));
        self.goto(if_done);
        // Tail call to the appropriate builtin (depending on whether we have
        // a {new_target} passed).
        self.bind(if_done);
        rt::object!(
            if_not_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let args_count = self.int32_constant(js_parameter_count(0)); // args already on the stack
        let length = var_length.value();
        {
            rt::object!(
                normalize_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(length),
                    TNode::from_t_node_int32_t(self.int32_constant(0)),
                )),
                normalize_done,
                GotoHint::None,
            );
            // Make sure we don't accidentally pass along the
            // empty_fixed_double_array since the tailed-called stubs cannot handle
            // the normalization yet.
            var_elements
                .assign(TNode::<FixedArrayBase>::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
            self.goto(normalize_done);
            self.bind(normalize_done);
        }
        let elements = var_elements.value();
        self.branch_integral_t(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler
                    .IsFixedDoubleArray(TNode::from_t_node_fixed_array_base(elements)),
            ),
            if_double,
            if_not_double,
            BranchHint::None,
        );
        self.bind(if_not_double);
        if !new_target.to_bool() {
            self.tail_call_builtin_with_4_args::<JSAny, Int32T, Uint32T, FixedArrayBase>(
                builtin::CallVarargs,
                TNode::from_t_node_context(context),
                target,
                args_count,
                length,
                elements,
            );
        } else {
            self.tail_call_builtin_with_5_args::<JSAny, Object, Int32T, Uint32T, FixedArrayBase>(
                builtin::ConstructVarargs,
                TNode::from_t_node_context(context),
                target,
                *new_target.deref_mut_2(),
                args_count,
                length,
                elements,
            );
        }
        self.bind(if_double);
        // Kind is hardcoded here because create_list_from_array_like will only
        // produce holey double arrays.
        self.call_or_construct_double_varargs(
            target,
            new_target,
            cast!(self, elements, FixedArrayBase, FixedDoubleArray),
            length,
            args_count,
            context,
            self.int32_constant(ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32),
        );
    }

    /// Takes a FixedArray of doubles and creates a new FixedArray with those doubles
    /// boxed as HeapNumbers, then tail calls CallVarargs/ConstructVarargs depending
    /// on whether {new_target} was passed.
    pub unsafe fn call_or_construct_double_varargs(
        &self,
        target: TNode<JSAny>,
        new_target: optional_3<TNode<Object>>,
        elements: TNode<FixedDoubleArray>,
        length: TNode<Uint32T>,
        args_count: TNode<Int32T>,
        context: TNode<Context>,
        kind: TNode<Int32T>,
    ) {
        let new_kind = ElementsKind::PACKED_ELEMENTS;
        let barrier_mode = WriteBarrierMode::UPDATE_WRITE_BARRIER;
        let intptr_length = self.change_int32_to_int_ptr(TNode::from_t_node_uint32_t(length));
        // Allocate a new FixedArray of Objects.
        let new_elements = cast!(
            self,
            self.allocate_fixed_array_int_ptr_t(
                new_kind,
                intptr_length,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                optional_3::from_nullopt_t(NULLOPT)
            ),
            FixedArrayBase,
            FixedArray
        );
        // copy_fixed_array_elements does not distinguish between holey and packed for
        // its first argument, so we don't need to dispatch on {kind} here.
        self.copy_fixed_array_elements_elements_kind(
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            TNode::from_t_node_fixed_double_array(elements),
            new_kind,
            TNode::from_t_node_fixed_array(new_elements),
            intptr_length,
            intptr_length,
            barrier_mode,
        );
        if !new_target.to_bool() {
            self.tail_call_builtin_with_4_args::<JSAny, Int32T, Uint32T, FixedArray>(
                builtin::CallVarargs,
                TNode::from_t_node_context(context),
                target,
                args_count,
                length,
                new_elements,
            );
        } else {
            self.tail_call_builtin_with_5_args::<JSAny, Object, Int32T, Uint32T, FixedArray>(
                builtin::ConstructVarargs,
                TNode::from_t_node_context(context),
                target,
                *new_target.deref_mut_2(),
                args_count,
                length,
                new_elements,
            );
        }
    }

    pub unsafe fn call_or_construct_with_spread(
        &self,
        target: TNode<JSAny>,
        new_target: optional_3<TNode<Object>>,
        maybe_spread: TNode<JSAny>,
        args_count: TNode<Int32T>,
        context: TNode<Context>,
    ) {
        rt::object!(
            if_smiorobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_double =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_generic = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_js_array = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_elements_kind = TypedCodeAssemblerVariable::<Int32T>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.base_code_assembler.p())
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(maybe_spread))),
            if_generic,
            GotoHint::None,
        );
        // Check FastJSArrayForReadWithNoCustomIteration case.
        {
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let spread = cast!(self, maybe_spread, JSAny, JSAnyNotSmi);
            // TODO(ishell): unify checking code with CastFastJSArray() or
            // Cast<FastJSArrayForReadWithNoCustomIteration>() Torque macros.
            let spread_map = self.load_map(TNode::from_t_node_js_any_not_smi(spread));
            self.goto_if_not(TNode::from_t_node(self.is_js_array_map(spread_map)), check_next, GotoHint::None);
            let spread_array = cast!(self, spread, JSAnyNotSmi, JSArray);
            // Check that we have the original Array.prototype.
            self.goto_if_not(
                TNode::from_t_node(self.is_prototype_initial_array_prototype(context, spread_map)),
                if_generic,
                GotoHint::None,
            );
            // Check that there are no elements on the Array.prototype chain.
            self.goto_if(TNode::from_t_node(self.is_no_elements_protector_cell_invalid()), if_generic, GotoHint::None);
            // Check that the Array.prototype hasn't been modified in a way that would
            // affect iteration.
            let protector_cell = self.array_iterator_protector_constant();
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(self.load_object_field(
                        TNode::from_t_node_property_cell(protector_cell),
                        offset_of!(PropertyCell, value) as i32,
                    )),
                    TNode::from_t_node_smi(self.smi_constant_i32(Protectors::PROTECTOR_INVALID)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1336_VALUE.p() }),
                )),
                if_generic,
                GotoHint::None,
            );
            // The fast-path accesses the {spread} elements directly.
            let spread_kind = self.load_map_elements_kind(spread_map);
            var_js_array.assign(spread_array);
            var_elements_kind.assign(spread_kind);
            var_elements.assign(self.load_elements(TNode::from_t_node_js_array(spread_array)));
            // Check elements kind of {spread}.
            self.goto_if(
                TNode::from_t_node(self.is_elements_kind_less_than_or_equal(spread_kind, ElementsKind::HOLEY_ELEMENTS)),
                if_smiorobject,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(
                    self.is_elements_kind_less_than_or_equal(spread_kind, ElementsKind::LAST_FAST_ELEMENTS_KIND),
                ),
                if_double,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_elements_kind_less_than_or_equal(
                    spread_kind,
                    ElementsKind::LAST_ANY_NONEXTENSIBLE_ELEMENTS_KIND,
                )),
                if_smiorobject,
                if_generic,
                BranchHint::None,
            );
            self.bind(check_next);
        }
        // Check FastIterableToListInterceptor case.
        {
            rt::object!(
                if_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_next =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let spread = cast!(self, maybe_spread, JSAny, JSAnyNotSmi);
            self.branch_if_fast_iterable_to_list_interceptor(spread, if_fast, check_next);
            self.bind(if_fast);
            let list = cast!(
                self,
                self.call_runtime_with_arg_2::<Object, JSAnyNotSmi>(
                    FunctionId::IterableToListWithInterceptor,
                    TNode::from_t_node_context(context),
                    spread
                ),
                Object,
                JSArray
            );
            var_js_array.assign(list);
            var_elements.assign(self.load_elements(TNode::from_t_node_js_array(list)));
            var_elements_kind.assign(self.load_elements_kind(TNode::from_t_node_js_array(list)));
            self.branch_integral_t(
                TNode::from_t_node(self.is_double_elements_kind_int32_t(var_elements_kind.value())),
                if_double,
                if_smiorobject,
                BranchHint::None,
            );
            self.bind(check_next);
        }
        self.goto(if_generic);
        self.bind(if_generic);
        {
            rt::object!(
                if_iterator_fn_not_callable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                if_iterator_is_null_or_undefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                throw_spread_error =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                message_id = TypedCodeAssemblerVariable::<Smi>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            let spread = maybe_spread;
            self.goto_if(
                TNode::from_t_node(self.is_null_or_undefined(TNode::from_t_node_js_any(spread))),
                if_iterator_is_null_or_undefined,
                GotoHint::None,
            );
            let iterator_fn = TNode::<Object>::from_t_node_js_any(self.get_property_object(
                context,
                spread,
                TNode::from_t_node_symbol_read_only(self.iterator_symbol_constant()),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_is_callable(iterator_fn)),
                if_iterator_fn_not_callable,
                GotoHint::None,
            );
            let list = cast!(
                self,
                self.call_builtin_with_2_args::<Object, JSAny, Object>(
                    builtin::IterableToListMayPreserveHoles,
                    TNode::from_t_node_context(context),
                    spread,
                    iterator_fn
                ),
                Object,
                JSArray
            );
            var_js_array.assign(list);
            var_elements.assign(self.load_elements(TNode::from_t_node_js_array(list)));
            var_elements_kind.assign(self.load_elements_kind(TNode::from_t_node_js_array(list)));
            self.branch_integral_t(
                TNode::from_t_node(self.int32_less_than(
                    TNode::from_t_node_int32_t(var_elements_kind.value()),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::PACKED_DOUBLE_ELEMENTS as i32)),
                )),
                if_smiorobject,
                if_double,
                BranchHint::None,
            );
            self.bind(if_iterator_fn_not_callable);
            message_id.assign(self.smi_constant_i32(MessageTemplate::SpreadIteratorSymbolNonCallable as i32));
            self.goto(throw_spread_error);
            self.bind(if_iterator_is_null_or_undefined);
            message_id.assign(self.smi_constant_i32(MessageTemplate::NotIterableNoSymbolLoad as i32));
            self.goto(throw_spread_error);
            self.bind(throw_spread_error);
            self.call_runtime_with_2_args_2::<Object, Smi, JSAny>(
                FunctionId::ThrowSpreadArgError,
                TNode::from_t_node_context(context),
                message_id.value(),
                spread,
            );
            self.unreachable();
        }
        self.bind(if_smiorobject);
        let length = self.load_and_untag_to_word32_object_field(
            TNode::from_t_node_js_array(var_js_array.value()),
            offset_of!(JSArray, length) as i32,
        );
        let elements = var_elements.value();
        if !new_target.to_bool() {
            self.tail_call_builtin_with_4_args::<JSAny, Int32T, Int32T, FixedArrayBase>(
                builtin::CallVarargs,
                TNode::from_t_node_context(context),
                target,
                args_count,
                length,
                elements,
            );
        } else {
            self.tail_call_builtin_with_5_args::<JSAny, Object, Int32T, Int32T, FixedArrayBase>(
                builtin::ConstructVarargs,
                TNode::from_t_node_context(context),
                target,
                *new_target.deref_mut_2(),
                args_count,
                length,
                elements,
            );
        }
        self.bind(if_double);
        let length = self.unsigned(TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
            TNode::from_t_node_js_array(var_js_array.value()),
            offset_of!(JSArray, length) as i32,
        )));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(length),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_smiorobject,
            GotoHint::None,
        );
        self.call_or_construct_double_varargs(
            target,
            new_target,
            cast!(self, var_elements.value(), FixedArrayBase, FixedDoubleArray),
            length,
            args_count,
            context,
            var_elements_kind.value(),
        );
    }

    pub unsafe fn call_receiver(&self, id: Builtin, receiver: optional_3<TNode<JSAny>>) {
        let bitfield = self
            .unchecked_parameter::<Word32T>(CallTrampolineBaselineCompactDescriptorParameterIndices::BitField as i32);
        let argc = self.signed(TNode::from_t_node_uint32_t(
            self.decode_word32::<{ BIT_FIELD_SHIFT_0 }, { BitField::<u32, 0, 8, u32>::MASK_U32 }>(bitfield),
        ));
        let slot = self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.decode_word32::<{ BIT_FIELD_SHIFT_8 }, { BIT_FIELD_MASK_8 }>(bitfield),
        ));
        self.call_receiver_int32_t_call_trampoline_baseline_compact_descriptor(id, argc, slot, receiver);
    }

    pub unsafe fn call_receiver_int32_t_call_trampoline_baseline_descriptor(
        &self,
        id: Builtin,
        argc: TNode<Int32T>,
        slot: TNode<UintPtrT>,
        maybe_receiver: optional_3<TNode<JSAny>>,
    ) {
        let target = self.parameter::<JSAny>(
            CallTrampolineBaselineDescriptorParameterIndices::Function as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1503_VALUE.p() }),
        );
        let context = self.load_context_from_baseline();
        let feedback_vector = self.load_feedback_vector_from_baseline();
        rt::object!(
            function_3<TNode<JSAny>>,
            receiver = function_3::<TNode<JSAny>>::construct::<CallReceiverClosure<CallTrampolineBaselineDescriptor>>(
                CallReceiverClosure::<CallTrampolineBaselineDescriptor> {
                    this_: self.p(),
                    maybe_receiver,
                    argc,
                    _of: PhantomData
                }
            )
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped(function_3::new_copy(receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.tail_call_builtin_with_2_args::<JSAny, Int32T>(id, TNode::from_t_node_context(context), target, argc);
    }

    pub unsafe fn call_receiver_int32_t_call_trampoline_baseline_compact_descriptor(
        &self,
        id: Builtin,
        argc: TNode<Int32T>,
        slot: TNode<UintPtrT>,
        maybe_receiver: optional_3<TNode<JSAny>>,
    ) {
        let target = self.parameter::<JSAny>(
            CallTrampolineBaselineCompactDescriptorParameterIndices::Function as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1949_VALUE.p() }),
        );
        let context = self.load_context_from_baseline();
        let feedback_vector = self.load_feedback_vector_from_baseline();
        rt::object!(
            function_3<TNode<JSAny>>,
            receiver = function_3::<TNode<JSAny>>::construct::<
                CallReceiverClosure<CallTrampolineBaselineCompactDescriptor>,
            >(CallReceiverClosure::<CallTrampolineBaselineCompactDescriptor> {
                this_: self.p(),
                maybe_receiver,
                argc,
                _of: PhantomData
            })
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped(function_3::new_copy(receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.tail_call_builtin_with_2_args::<JSAny, Int32T>(id, TNode::from_t_node_context(context), target, argc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallReceiverClosure<Descriptor> {
    pub this_: Ptr<CallOrConstructBuiltinsAssembler>,
    pub maybe_receiver: optional_3<TNode<JSAny>>,
    pub argc: TNode<Int32T>,
    pub _of: PhantomData<Descriptor>,
}

impl<Descriptor: Copy> CallReceiverClosure<Descriptor> {
    #[inline]
    pub unsafe fn call(&self) -> TNode<JSAny> {
        if self.maybe_receiver.to_bool() {
            *self.maybe_receiver.deref()
        } else {
            rt::local!(args = CodeStubArguments::construct_int32_t(self.this_.cast(), self.argc));
            args.get_receiver()
        }
    }
}

impl Generate {
    pub unsafe fn CallWithArrayLike(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallWithArrayLikeAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallWithArrayLike".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            565,
        );
        assembler.emit_builtin_prolog(builtin::CallWithArrayLike);
        assembler.generate_call_with_array_like_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLikeAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallWithArrayLikeAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallWithArrayLikeAssembler {
    pub unsafe fn generate_call_with_array_like_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallWithArrayLikeDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_559_VALUE.p() }),
        );
        let new_target = optional_3::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let arguments_list = self.parameter::<Object>(
            CallWithArrayLikeDescriptorParameterIndices::ArgumentsList,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_861_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CallWithArrayLikeDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1390_VALUE.p() }),
        );
        self.call_or_construct_with_array_like(target, new_target, arguments_list, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallWithArrayLikeDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CallWithArrayLikeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithArrayLikeAssembler) { CallWithArrayLikeAssembler::destroy(&*this) }
}

impl Generate {
    /// TODO(ishell): not used, consider removing.
    pub unsafe fn CallWithArrayLike_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // TODO(ishell): not used, consider removing.
        rt::object!(assembler = CallWithArrayLikeWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallWithArrayLike_WithFeedback".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            574,
        );
        assembler.emit_builtin_prolog(builtin::CallWithArrayLike_WithFeedback);
        assembler.generate_call_with_array_like_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithArrayLikeWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallWithArrayLikeWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallWithArrayLikeWithFeedbackAssembler {
    pub unsafe fn generate_call_with_array_like_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1974_VALUE.p() }),
        );
        let new_target = optional_3::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let arguments_list = self.parameter::<Object>(
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::ArgumentsList,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_72_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_810_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1214_VALUE.p() }),
        );
        let slot = self.unchecked_parameter(CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = self.parameter::<JSAny>(
            CallWithArrayLikeWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_554_VALUE.p() }),
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped::<function_3<TNode<JSAny>>>(rt::function!(move || receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.call_or_construct_with_array_like(target, new_target, arguments_list, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
        // TODO(ishell): not used, consider removing.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallWithArrayLikeWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: CallWithArrayLikeWithFeedbackDescriptorParameterIndices,
    ) -> TNode<UintPtrT> {
        // TODO(ishell): not used, consider removing.
        CodeAssembler::unchecked_parameter::<UintPtrT>(self, index as i32)
    }
}

impl rt::Destroy for CallWithArrayLikeWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithArrayLikeWithFeedbackAssembler) {
        CallWithArrayLikeWithFeedbackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CallWithSpread(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallWithSpreadAssembler::construct(state));
        state.set_initial_debug_information(c"CallWithSpread".p(), c"../../src/builtins/builtins-call-gen.cc".p(), 587);
        assembler.emit_builtin_prolog(builtin::CallWithSpread);
        assembler.generate_call_with_spread_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallWithSpreadAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallWithSpreadAssembler {
    pub unsafe fn generate_call_with_spread_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallWithSpreadDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_192_VALUE.p() }),
        );
        let new_target = optional_3::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let spread = self.parameter::<JSAny>(
            CallWithSpreadDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1212_VALUE.p() }),
        );
        let args_count = self.unchecked_parameter(CallWithSpreadDescriptorParameterIndices::ArgumentsCount);
        let context = self.parameter::<Context>(
            CallWithSpreadDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1693_VALUE.p() }),
        );
        self.call_or_construct_with_spread(target, new_target, spread, args_count, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallWithSpreadDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: CallWithSpreadDescriptorParameterIndices) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }
}

impl rt::Destroy for CallWithSpreadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadAssembler) { CallWithSpreadAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn CallWithSpread_Baseline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallWithSpreadBaselineAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallWithSpread_Baseline".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            596,
        );
        assembler.emit_builtin_prolog(builtin::CallWithSpread_Baseline);
        assembler.generate_call_with_spread_baseline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadBaselineAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallWithSpreadBaselineAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallWithSpreadBaselineAssembler {
    pub unsafe fn generate_call_with_spread_baseline_impl(&self) {
        let target = self.parameter(
            CallWithSpreadBaselineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1890_VALUE.p() }),
        );
        let new_target = optional_3::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let spread = self.parameter(
            CallWithSpreadBaselineDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1222_VALUE.p() }),
        );
        let args_count =
            self.unchecked_parameter::<Int32T>(CallWithSpreadBaselineDescriptorParameterIndices::ArgumentsCount);
        let context = self.load_context_from_baseline();
        let feedback_vector = self.load_feedback_vector_from_baseline();
        let slot = self.unchecked_parameter::<UintPtrT>(CallWithSpreadBaselineDescriptorParameterIndices::Slot);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), args_count));
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<JSAny>>>(rt::function!({
                    let args = *args;
                    move || args.get_receiver()
                }))
                .0,
            ),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.call_or_construct_with_spread(target, new_target, spread, args_count, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CallWithSpreadBaselineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::parameter::<JSAny>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallWithSpreadBaselineDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallWithSpreadBaselineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadBaselineAssembler) { CallWithSpreadBaselineAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn CallWithSpread_WithFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallWithSpreadWithFeedbackAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallWithSpread_WithFeedback".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            611,
        );
        assembler.emit_builtin_prolog(builtin::CallWithSpread_WithFeedback);
        assembler.generate_call_with_spread_with_feedback_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallWithSpreadWithFeedbackAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallWithSpreadWithFeedbackAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallWithSpreadWithFeedbackAssembler {
    pub unsafe fn generate_call_with_spread_with_feedback_impl(&self) {
        let target = self.parameter::<JSAny>(
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_106_VALUE.p() }),
        );
        let new_target = optional_3::<TNode<Object>>::from_nullopt_t(NULLOPT);
        let spread = self.parameter::<JSAny>(
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Spread,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1116_VALUE.p() }),
        );
        let args_count =
            self.unchecked_parameter::<Int32T>(CallWithSpreadWithFeedbackDescriptorParameterIndices::ArgumentsCount);
        let context = self.parameter::<Context>(
            CallWithSpreadWithFeedbackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2026_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            CallWithSpreadWithFeedbackDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1617_VALUE.p() }),
        );
        let slot = self.unchecked_parameter::<UintPtrT>(CallWithSpreadWithFeedbackDescriptorParameterIndices::Slot);
        let receiver = self.parameter::<JSAny>(
            CallWithSpreadWithFeedbackDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1496_VALUE.p() }),
        );
        self.base_torque_generated_exported_macros_assembler.CollectCallFeedback(
            target,
            Ptr::to(&mut rt::scoped::<function_3<TNode<JSAny>>>(rt::function!(move || receiver)).0),
            context,
            TNode::from_t_node_feedback_vector(feedback_vector),
            slot,
        );
        self.call_or_construct_with_spread(target, new_target, spread, args_count, context);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallWithSpreadWithFeedbackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallWithSpreadWithFeedbackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallWithSpreadWithFeedbackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallWithSpreadWithFeedbackAssembler) {
        CallWithSpreadWithFeedbackAssembler::destroy(&*this)
    }
}

impl CallOrConstructBuiltinsAssembler {
    pub unsafe fn get_compatible_receiver(
        &self,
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
            var_holder =
                TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(TNode::<HeapObject>::from_t_node_js_receiver(receiver), self.base_code_assembler.p())
        );
        rt::object!(
            holder_loop = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_holder.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holder_found = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_holder.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            holder_next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto(holder_loop);
        self.bind(holder_loop);
        {
            // Find the template to compare against the {signature}. We don't
            // bother checking that the template is a FunctionTemplateInfo here,
            // but instead do that as part of the template loop below. The only
            // thing we care about is that the template is actually a HeapObject.
            let holder = var_holder.value();
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                var_template = TypedCodeAssemblerVariable::<HeapObject>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(
                    TNode::<HeapObject>::from_t_node_map(self.load_map(holder)),
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                template_map_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_template.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                template_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_template.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                template_from_closure = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_template.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.goto(template_map_loop);
            self.bind(template_map_loop);
            // Load the constructor field from the current map (in the
            // {var_template} variable), and see if that is a HeapObject.
            // If it's a Smi then it is non-instance prototype on some
            // initial map, which cannot be the case for API instances.
            let constructor = self.load_object_field(
                var_template.value(),
                offset_of!(Map, constructor_or_back_pointer_or_native_context) as i32,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(constructor))),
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
            var_template.assign(cast!(self, constructor, Object, HeapObject));
            let template_type = self.load_instance_type(var_template.value());
            self.goto_if(
                TNode::from_t_node(self.is_js_function_instance_type(TNode::from_t_node_uint16_t(template_type))),
                template_from_closure,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_map_instance_type(TNode::from_t_node_uint16_t(template_type))),
                template_map_loop,
                template_loop,
                BranchHint::None,
            );
            self.bind(template_from_closure);
            // The first case from above, where we load the template from the
            // SharedFunctionInfo of the closure. We only check that the
            // SharedFunctionInfo::function_data is a HeapObject and blindly
            // use that as a template, since a non-FunctionTemplateInfo objects
            // will be ruled out automatically by the template loop below.
            let template_shared = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
                var_template.value(),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            let template_data = self
                .base_torque_generated_exported_macros_assembler
                .LoadSharedFunctionInfoUntrustedFunctionData(template_shared);
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(template_data))),
                holder_next,
                GotoHint::None,
            );
            var_template.assign(cast!(self, template_data, Object, HeapObject));
            self.goto(template_loop);
            self.bind(template_loop);
            // This loop compares the template to the expected {signature},
            // following the chain of parent templates until it hits the
            // end, in which case we continue with the next holder (the
            // hidden prototype) if there's any.
            let current = var_template.value();
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_heap_object(current),
                    TNode::from_t_node_heap_object(signature),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1879_VALUE.p() }),
                )),
                holder_found,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_function_template_info_map(
                    TNode::from_t_node_map(self.load_map(current)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_706_VALUE.p() }),
                )),
                holder_next,
                GotoHint::None,
            );
            let current_rare = self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                current,
                offset_of!(FunctionTemplateInfo, rare_data) as i32,
            );
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(current_rare),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1338_VALUE.p() }),
                )),
                holder_next,
                GotoHint::None,
            );
            var_template.assign(self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                current_rare,
                offset_of!(FunctionTemplateRareData, parent_template) as i32,
            ));
            self.goto(template_loop);
            self.bind(holder_next);
            // Continue with the hidden prototype of the {holder} if it is a
            // JSGlobalProxy (the hidden prototype can either be null or a
            // JSObject in that case), or throw an illegal invocation exception,
            // since the receiver did not pass the {signature} check.
            let holder_map = self.load_map(holder);
            var_holder.assign(TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(holder_map)));
            self.goto_if(TNode::from_t_node(self.is_js_global_proxy_map(holder_map)), holder_loop, GotoHint::None);
            self.throw_type_error(context, MessageTemplate::IllegalInvocation, Ptr::null(), Ptr::null());
        }
        self.bind(holder_found);
        cast!(self, var_holder.value(), HeapObject, JSReceiver)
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
        &self,
        mode: CallFunctionTemplateMode,
        function_template_info: TNode<FunctionTemplateInfo>,
        argc: TNode<Int32T>,
        context: TNode<Context>,
        topmost_script_having_context: TNode<Object>,
    ) {
        rt::local!(args = CodeStubArguments::construct_int32_t(self.p().cast(), argc));
        rt::object!(
            throw_illegal_invocation =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // For API callbacks the receiver is always a JSReceiver (since
        // they are treated like sloppy mode functions). We might need
        // to perform access checks in the current {context}, depending
        // on whether the "needs access check" bit is set on the receiver
        // _and_ the {function_template_info} doesn't have the "accepts
        // any receiver" bit set.
        let receiver = cast!(self, args.get_receiver(), JSAny, JSReceiver);
        if Self::is_access_check_required(mode) {
            let receiver_map = self.load_map(TNode::from_t_node_js_receiver(receiver));
            rt::object!(
                receiver_needs_access_check =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                receiver_done =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word32_2::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(
                    TNode::from_t_node_int32_t(self.load_map_bit_field(receiver_map)),
                )),
                receiver_done,
                GotoHint::None,
            );
            let function_template_info_flags = self.load_object_field_as_2::<Uint32T>(
                TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
                offset_of!(FunctionTemplateInfo, flag) as i32,
            );
            self.branch_integral_t(
                TNode::from_t_node(self.is_set_word32::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(
                    TNode::from_t_node_uint32_t(function_template_info_flags),
                )),
                receiver_done,
                receiver_needs_access_check,
                BranchHint::None,
            );
            self.bind(receiver_needs_access_check);
            self.call_runtime_with_arg_2::<Object, JSReceiver>(
                FunctionId::AccessCheck,
                TNode::from_t_node_context(context),
                receiver,
            );
            self.goto(receiver_done);
            self.bind(receiver_done);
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
                let signature = self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                    TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
                    offset_of!(FunctionTemplateInfo, signature) as i32,
                );
                // TODO(ishell, http://crbug.com/326505377): rename to
                // CheckCompatibleReceiverOrThrow().
                self.get_compatible_receiver(receiver, signature, context)
            }
            CallFunctionTemplateMode::Generic => {
                // If the {function_template_info} doesn't specify any signature, we
                // just use the receiver as the holder for the API callback, otherwise
                // we need to look for a compatible holder in the receiver's hidden
                // prototype chain.
                let signature = self.load_object_field_as::<HeapObject, MachineTypeOfHeapObject>(
                    TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
                    offset_of!(FunctionTemplateInfo, signature) as i32,
                );
                self.select::<JSReceiver, { PHI_MACHINE_REPRESENTATION_OF_JS_RECEIVER as u8 }>(
                    /* -- */
                    self.is_undefined(
                        TNode::from_t_node_heap_object(signature),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1078_VALUE.p() }),
                    ),
                    Ptr::to(
                        &mut rt::scoped::<function_3<TNode<JSReceiver>>>(rt::function!({
                            let receiver = receiver.p();
                            move || *receiver
                        }))
                        .0,
                    ),
                    Ptr::to(
                        &mut rt::scoped::<function_3<TNode<JSReceiver>>>(rt::function!({
                            let receiver = receiver.p();
                            let signature = signature.p();
                            let context = context.p();
                            move || self.get_compatible_receiver(*receiver, *signature, *context)
                        }))
                        .0,
                    ),
                    BranchHint::None,
                )
            }
        };
        let callback_data = self.load_object_field(
            TNode::<HeapObject>::from_t_node_function_template_info(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data) as i32,
        );
        // If the function doesn't have an associated C++ code to execute, just
        // return the receiver as would an empty function do (see
        // handle_api_call_helper).
        {
            rt::object!(
                if_continue =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_the_hole(
                    callback_data,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1660_VALUE.p() }),
                )),
                if_continue,
                GotoHint::None,
            );
            args.pop_and_return(TNode::from_t_node_js_receiver(receiver));
            self.bind(if_continue);
        }
        // Perform the actual API callback invocation via CallApiCallback.
        match mode {
            CallFunctionTemplateMode::Generic => {
                self.tail_call_builtin_with_3_args::<Int32T, Object, FunctionTemplateInfo>(
                    builtin::CallApiCallbackGeneric,
                    TNode::from_t_node_context(context),
                    self.truncate_int_ptr_to_int32(args.get_length_without_receiver()),
                    topmost_script_having_context,
                    function_template_info,
                );
            }
            CallFunctionTemplateMode::CheckAccess
            | CallFunctionTemplateMode::CheckAccessAndCompatibleReceiver
            | CallFunctionTemplateMode::CheckCompatibleReceiver => {
                let callback_address = self.load_function_template_info_js_callback_ptr(function_template_info);
                self.tail_call_builtin_with_3_args::<RawPtrT, Int32T, FunctionTemplateInfo>(
                    builtin::CallApiCallbackOptimized,
                    TNode::from_t_node_context(context),
                    callback_address,
                    self.truncate_int_ptr_to_int32(args.get_length_without_receiver()),
                    function_template_info,
                );
            }
        }
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_Generic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallFunctionTemplateGenericAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallFunctionTemplate_Generic".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            865,
        );
        assembler.emit_builtin_prolog(builtin::CallFunctionTemplate_Generic);
        assembler.generate_call_function_template_generic_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateGenericAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallFunctionTemplateGenericAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallFunctionTemplateGenericAssembler {
    pub unsafe fn generate_call_function_template_generic_impl(&self) {
        let context = self.parameter::<Context>(
            CallFunctionTemplateGenericDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2038_VALUE.p() }),
        );
        let function_template_info = self.unchecked_parameter::<FunctionTemplateInfo>(
            CallFunctionTemplateGenericDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc =
            self.unchecked_parameter::<Int32T>(CallFunctionTemplateGenericDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from IC where the topmost script-having context is
        // known precisely and from Builtin::kHandleApiCallOrConstruct where the
        // caller context is not guranteed to be known.
        let topmost_script_having_context = self.parameter::<Object>(
            CallFunctionTemplateGenericDescriptorParameterIndices::TopmostScriptHavingContext,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1721_VALUE.p() }),
        );
        self.call_function_template(
            CallFunctionTemplateMode::Generic,
            function_template_info,
            argc,
            context,
            topmost_script_having_context,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: CallFunctionTemplateGenericDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallFunctionTemplateGenericDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateGenericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateGenericAssembler) {
        CallFunctionTemplateGenericAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccess(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallFunctionTemplateCheckAccessAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallFunctionTemplate_CheckAccess".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            880,
        );
        assembler.emit_builtin_prolog(builtin::CallFunctionTemplate_CheckAccess);
        assembler.generate_call_function_template_check_access_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateCheckAccessAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallFunctionTemplateCheckAccessAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallFunctionTemplateCheckAccessAssembler {
    pub unsafe fn generate_call_function_template_check_access_impl(&self) {
        let context = self.parameter(
            CallFunctionTemplateDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1724_VALUE.p() }),
        );
        let function_template_info = self.unchecked_parameter::<FunctionTemplateInfo>(
            CallFunctionTemplateDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc = self.unchecked_parameter::<Int32T>(CallFunctionTemplateDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        self.call_function_template(
            CallFunctionTemplateMode::CheckAccess,
            function_template_info,
            argc,
            context,
            TNode::from_t_node_context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CallFunctionTemplateDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallFunctionTemplateDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateCheckAccessAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateCheckAccessAssembler) {
        CallFunctionTemplateCheckAccessAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckCompatibleReceiver(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallFunctionTemplateCheckCompatibleReceiverAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallFunctionTemplate_CheckCompatibleReceiver".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            895,
        );
        assembler.emit_builtin_prolog(builtin::CallFunctionTemplate_CheckCompatibleReceiver);
        assembler.generate_call_function_template_check_compatible_receiver_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateCheckCompatibleReceiverAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallFunctionTemplateCheckCompatibleReceiverAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallFunctionTemplateCheckCompatibleReceiverAssembler {
    pub unsafe fn generate_call_function_template_check_compatible_receiver_impl(&self) {
        let context = self.parameter(
            CallFunctionTemplateDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1550_VALUE.p() }),
        );
        let function_template_info = self.unchecked_parameter::<FunctionTemplateInfo>(
            CallFunctionTemplateDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc = self.unchecked_parameter::<Int32T>(CallFunctionTemplateDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        self.call_function_template(
            CallFunctionTemplateMode::CheckCompatibleReceiver,
            function_template_info,
            argc,
            context,
            TNode::from_t_node_context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CallFunctionTemplateDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallFunctionTemplateDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateCheckCompatibleReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateCheckCompatibleReceiverAssembler) {
        CallFunctionTemplateCheckCompatibleReceiverAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CallFunctionTemplate_CheckAccessAndCompatibleReceiver(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler::construct(state));
        state.set_initial_debug_information(
            c"CallFunctionTemplate_CheckAccessAndCompatibleReceiver".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            910,
        );
        assembler.emit_builtin_prolog(builtin::CallFunctionTemplate_CheckAccessAndCompatibleReceiver);
        assembler.generate_call_function_template_check_access_and_compatible_receiver_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler, base: CallOrConstructBuiltinsAssembler);

impl CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler {
    pub unsafe fn generate_call_function_template_check_access_and_compatible_receiver_impl(&self) {
        let context = self.parameter(
            CallFunctionTemplateDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_680_VALUE.p() }),
        );
        let function_template_info = self.unchecked_parameter::<FunctionTemplateInfo>(
            CallFunctionTemplateDescriptorParameterIndices::FunctionTemplateInfo,
        );
        let argc = self.unchecked_parameter::<Int32T>(CallFunctionTemplateDescriptorParameterIndices::ArgumentsCount);
        // This builtin is called from optimized code where the topmost script-having
        // context is always equal to the current context because we don't inline
        // calls cross context.
        let topmost_script_having_context = context;
        self.call_function_template(
            CallFunctionTemplateMode::CheckAccessAndCompatibleReceiver,
            function_template_info,
            argc,
            context,
            TNode::from_t_node_context(topmost_script_having_context),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CallFunctionTemplateDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CallFunctionTemplateDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler) {
        CallFunctionTemplateCheckAccessAndCompatibleReceiverAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn HandleApiCallOrConstruct(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = HandleApiCallOrConstructAssembler::construct(state));
        state.set_initial_debug_information(
            c"HandleApiCallOrConstruct".p(),
            c"../../src/builtins/builtins-call-gen.cc".p(),
            924,
        );
        assembler.emit_builtin_prolog(builtin::HandleApiCallOrConstruct);
        assembler.generate_handle_api_call_or_construct_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleApiCallOrConstructAssembler {
    pub base: CallOrConstructBuiltinsAssembler,
}

rt::derives!(HandleApiCallOrConstructAssembler, base: CallOrConstructBuiltinsAssembler);

impl HandleApiCallOrConstructAssembler {
    pub unsafe fn generate_handle_api_call_or_construct_impl(&self) {
        let target = self.parameter::<JSAny>(
            JSTrampolineDescriptorParameterIndices::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_25_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            JSTrampolineDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_307_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            JSTrampolineDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1921_VALUE.p() }),
        );
        let argc = self.unchecked_parameter::<Int32T>(JSTrampolineDescriptorParameterIndices::ActualArgumentsCount);
        let dispatch_handle =
            self.unchecked_parameter::<JSDispatchHandleT>(JSTrampolineDescriptorParameterIndices::DispatchHandle);
        rt::object!(
            if_call = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_construct =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_undefined(
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1527_VALUE.p() }),
            )),
            if_call,
            if_construct,
            BranchHint::None,
        );
        self.bind(if_call);
        let shared = self
            .base_torque_generated_exported_macros_assembler
            .LoadJSFunctionSharedFunctionInfo(cast!(self, target, JSAny, JSFunction));
        let function_template_info = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadSharedFunctionInfoUntrustedFunctionData(shared),
            Object,
            FunctionTemplateInfo
        );
        // The topmost script-having context is not guaranteed to be equal to
        // current context at this point. For example, if target function was
        // called via Function.prototype.call or other similar builtins, or if it
        // was called directly from C++ via Execution::Call*(). So we pass
        // kNoContext in order to ensure that Isolate::get_incumbent_context()
        // does the right thing (by taking a slow path).
        let topmost_script_having_context = TNode::<Object>::from_t_node_smi(self.no_context_constant());
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        self.tail_call_builtin_with_3_args::<FunctionTemplateInfo, Int32T, Object>(
            builtin::CallFunctionTemplate_Generic,
            TNode::from_t_node_context(context),
            function_template_info,
            argc,
            topmost_script_having_context,
        );
        self.bind(if_construct);
        // Tail call to the stub while leaving all the incoming JS arguments on
        // the stack.
        self.tail_call_js_builtin(
            builtin::HandleApiConstruct,
            TNode::from_t_node_context(context),
            TNode::from_t_node_js_any(target),
            new_target,
            argc,
            dispatch_handle,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CallOrConstructBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CallOrConstructBuiltinsAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: JSTrampolineDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(&self, index: JSTrampolineDescriptorParameterIndices) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for HandleApiCallOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HandleApiCallOrConstructAssembler) {
        HandleApiCallOrConstructAssembler::destroy(&*this)
    }
}
