// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-wasm-gen.cc, src/builtins/builtins-wasm-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_WasmConstructorWrapper_InterfaceDescriptor,
    Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices, Builtin_WasmMethodWrapper_InterfaceDescriptor,
    Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__utility::pair::make_pair_MachineType_TNode_String__ref;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_50cf2, __Cr_source_location___impl_value_7da08,
    __Cr_source_location___impl_value_87794, __Cr_source_location___impl_value_9d1cd,
    __Cr_source_location___impl_value_9f570, __Cr_source_location___impl_value_b68a7,
    __Cr_source_location___impl_value_d309b, __Cr_source_location___impl_value_f705e,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_Name, TNode_NativeContext, TNode_Symbol, TNode_WasmImportData, TNode_WasmInstanceObject,
    TNode_WasmTrustedInstanceData,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_HeapObject,
    TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_NativeContext, TypedCodeAssemblerVariable_Uint32T,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    SingleParameterOnStackDescriptor, SingleParameterOnStackDescriptor_ParameterIndices, WasmFloat32ToNumberDescriptor,
    WasmFloat32ToNumberDescriptor_ParameterIndices, WasmFloat64ToTaggedDescriptor,
    WasmFloat64ToTaggedDescriptor_ParameterIndices, WasmGetOwnPropertyDescriptor,
    WasmGetOwnPropertyDescriptor_ParameterIndices, WasmToJSWrapperDescriptor,
    WasmToJSWrapperDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_Context, TNode_FixedArray, TNode_Float32T, TNode_Float64T, TNode_HeapObject, TNode_Int32T,
    TNode_IntPtrT, TNode_IntegralT, TNode_JSFunction, TNode_MaybeObject, TNode_Object, TNode_String_, TNode_Word32T,
    TNode_WordT,
};
use crate::src::common::globals::goto_hint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode_Object_0,
    TypedCodeAssemblerVariable_Object,
};
use crate::src::copies::lib::__optional::optional::optional_MachineType;
use crate::src::execution::frame_constants::{CommonFrameConstants, WasmFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::property_details::property_kind;
use crate::src::runtime::runtime::Runtime;
use crate::src::wasm::wasm_objects::{
    WasmImportData, WasmInstanceObject, WasmTrustedInstanceData, kConstructorFunctionContextSlot,
    kMethodWrapperContextSlot,
};
use std::mem::offset_of;

impl WasmBuiltinsAssembler {
    pub unsafe fn LoadInstanceDataFromFrame(this: *mut Self) -> TNode_WasmTrustedInstanceData {
        CodeAssembler::TrustedCast_WasmTrustedInstanceData_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadFromParentFrame(
                this as *mut CodeStubAssembler,
                WasmFrameConstants::kWasmInstanceDataOffset,
            ),
            c"from trusted stack slot".as_ptr(),
            rt::EMPTY.as_ptr(),
        )
    }

    pub unsafe fn LoadTrustedDataFromInstance(
        this: *mut Self,
        instance_object: TNode_WasmInstanceObject,
    ) -> TNode_WasmTrustedInstanceData {
        CodeStubAssembler::LoadTrustedPointerFromObject_4_4(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_WasmInstanceObject(instance_object),
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
        )
    }

    pub unsafe fn LoadContextFromWasmOrJsFrame(this: *mut Self) -> TNode_NativeContext {
        let mut context_result = rt::room!(TypedCodeAssemblerVariable_NativeContext);
        TypedCodeAssemblerVariable_NativeContext::ctor(
            &raw mut context_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _context_result = rt::guard(&raw mut context_result);
        let marker_or_context = CodeStubAssembler::LoadFromParentFrame(
            this as *mut CodeStubAssembler,
            CommonFrameConstants::kContextOrFrameTypeOffset,
        );
        let mut is_js_function = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut is_js_function,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_js_function = rt::guard(&raw mut is_js_function);
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        // The marker is not really a Smi (see `StackFrame::TypeToMarker`, but it
        // has a Smi tag, so the check does the right thing).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsNotSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(marker_or_context),
            )),
            &raw mut is_js_function,
            goto_hint::kNone,
        );
        // Otherwise this must be a proper `WASM` frame, holding a
        // `WasmTrustedInstanceData` in the slot.
        let marker = CodeAssembler::BitcastTaggedToWord(&raw mut (*this).base.base_CodeAssembler, marker_or_context);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(marker),
                TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    StackFrame::TypeToMarker(StackFrame::WASM) as isize,
                )),
            ),
        );
        let instance_data =
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFromParentFrame(
                    this as *mut CodeStubAssembler,
                    WasmFrameConstants::kWasmInstanceDataOffset,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable_NativeContext::op_assign(
            &raw mut context_result,
            Self::LoadContextFromInstanceData(
                this,
                CodeAssembler::TrustedCast_feaa(
                    &raw mut (*this).base.base_CodeAssembler,
                    instance_data,
                    c"from trusted stack slot".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut is_js_function);
        let context = CodeAssembler_CheckedNode_Object_1::to_TNode_Context_Context(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base_CodeAssembler,
            marker_or_context,
            rt::EMPTY.as_ptr(),
        ));
        TypedCodeAssemblerVariable_NativeContext::op_assign(
            &raw mut context_result,
            CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        TypedCodeAssemblerVariable_NativeContext::value(&raw const context_result)
    }

    pub unsafe fn LoadContextFromInstanceData(
        this: *mut Self,
        trusted_data: TNode_WasmTrustedInstanceData,
    ) -> TNode_NativeContext {
        CodeAssembler_CheckedNode_Object_0::to_TNode_NativeContext_NativeContext(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_Node_ptr(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::AnyTagged(),
                trusted_data.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    (WasmTrustedInstanceData::kNativeContextOffset as i32 - kHeapObjectTag) as isize,
                )
                .to_Node_ptr(),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn LoadTablesFromInstanceData(
        this: *mut Self,
        trusted_data: TNode_WasmTrustedInstanceData,
    ) -> TNode_FixedArray {
        CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_WasmTrustedInstanceData(trusted_data),
            WasmTrustedInstanceData::kTablesOffset as i32,
        )
    }

    pub unsafe fn LoadFuncRefsFromInstanceData(
        this: *mut Self,
        trusted_data: TNode_WasmTrustedInstanceData,
    ) -> TNode_FixedArray {
        CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_WasmTrustedInstanceData(trusted_data),
            WasmTrustedInstanceData::kFuncRefsOffset as i32,
        )
    }

    pub unsafe fn LoadManagedObjectMapsFromInstanceData(
        this: *mut Self,
        trusted_data: TNode_WasmTrustedInstanceData,
    ) -> TNode_FixedArray {
        CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode_HeapObject::new_WasmTrustedInstanceData(trusted_data),
            WasmTrustedInstanceData::kManagedObjectMapsOffset as i32,
        )
    }

    pub unsafe fn StringToFloat64(this: *mut Self, input: TNode_String_) -> TNode_Float64T {
        let string_to_float64 = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::wasm_string_to_f64(),
        );
        TNode_Float64T::UncheckedCast(CodeAssembler::CallCFunction_pair_MachineType_TNode_String_(
            &raw mut (*this).base.base_CodeAssembler,
            string_to_float64.to_Node_ptr(),
            optional_MachineType::new_MachineType_0(MachineType::Float64()),
            make_pair_MachineType_TNode_String__ref(MachineType::AnyTagged(), input),
        ))
    }
}

impl Generate {
    pub unsafe fn WasmFloat32ToNumber(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmFloat32ToNumberAssembler);
        WasmFloat32ToNumberAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmFloat32ToNumber".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmFloat32ToNumber);
        WasmFloat32ToNumberAssembler::GenerateWasmFloat32ToNumberImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat32ToNumberAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmFloat32ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat32ToNumberAssembler) { WasmFloat32ToNumberAssembler::dtor(this) }
}

impl WasmFloat32ToNumberAssembler {
    pub unsafe fn GenerateWasmFloat32ToNumberImpl(this: *mut Self) {
        let val = Self::UncheckedParameter_Float32T(this, WasmFloat32ToNumberDescriptor::kValue);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeFloat32ToTagged(&raw mut (*this).base.base, val)),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float32T(
        this: *mut Self,
        index: WasmFloat32ToNumberDescriptor_ParameterIndices,
    ) -> TNode_Float32T {
        CodeAssembler::UncheckedParameter_Float32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmFloat64ToNumber(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmFloat64ToNumberAssembler);
        WasmFloat64ToNumberAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmFloat64ToNumber".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            126,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmFloat64ToNumber);
        WasmFloat64ToNumberAssembler::GenerateWasmFloat64ToNumberImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToNumberAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmFloat64ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat64ToNumberAssembler) { WasmFloat64ToNumberAssembler::dtor(this) }
}

impl WasmFloat64ToNumberAssembler {
    pub unsafe fn GenerateWasmFloat64ToNumberImpl(this: *mut Self) {
        let val = Self::UncheckedParameter_Float64T(this, WasmFloat64ToTaggedDescriptor::kValue);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeFloat64ToTagged(&raw mut (*this).base.base, val)),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float64T(
        this: *mut Self,
        index: WasmFloat64ToTaggedDescriptor_ParameterIndices,
    ) -> TNode_Float64T {
        CodeAssembler::UncheckedParameter_Float64T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmFloat64ToString(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmFloat64ToStringAssembler);
        WasmFloat64ToStringAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmFloat64ToString".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            131,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmFloat64ToString);
        WasmFloat64ToStringAssembler::GenerateWasmFloat64ToStringImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToStringAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmFloat64ToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat64ToStringAssembler) { WasmFloat64ToStringAssembler::dtor(this) }
}

impl WasmFloat64ToStringAssembler {
    pub unsafe fn GenerateWasmFloat64ToStringImpl(this: *mut Self) {
        let val = Self::UncheckedParameter_Float64T(this, WasmFloat64ToTaggedDescriptor::kValue);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_String_(CodeStubAssembler::Float64ToString(&raw mut (*this).base.base, val)),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float64T(
        this: *mut Self,
        index: WasmFloat64ToTaggedDescriptor_ParameterIndices,
    ) -> TNode_Float64T {
        CodeAssembler::UncheckedParameter_Float64T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn JSToWasmLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(JSToWasmLazyDeoptContinuationAssembler);
        JSToWasmLazyDeoptContinuationAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JSToWasmLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::JSToWasmLazyDeoptContinuation);
        JSToWasmLazyDeoptContinuationAssembler::GenerateJSToWasmLazyDeoptContinuationImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmLazyDeoptContinuationAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for JSToWasmLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSToWasmLazyDeoptContinuationAssembler) {
        JSToWasmLazyDeoptContinuationAssembler::dtor(this)
    }
}

impl JSToWasmLazyDeoptContinuationAssembler {
    pub unsafe fn GenerateJSToWasmLazyDeoptContinuationImpl(this: *mut Self) {
        // Return the argument.
        let value = Self::Parameter_Object(
            this,
            SingleParameterOnStackDescriptor::kArgument,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f705e.p() }),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: SingleParameterOnStackDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperCSA(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmToJsWrapperCSAAssembler);
        WasmToJsWrapperCSAAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmToJsWrapperCSA".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            142,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmToJsWrapperCSA);
        WasmToJsWrapperCSAAssembler::GenerateWasmToJsWrapperCSAImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsWrapperCSAAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmToJsWrapperCSAAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmToJsWrapperCSAAssembler) { WasmToJsWrapperCSAAssembler::dtor(this) }
}

impl WasmToJsWrapperCSAAssembler {
    pub unsafe fn GenerateWasmToJsWrapperCSAImpl(this: *mut Self) {
        let result = TorqueGeneratedExportedMacrosAssembler::WasmToJSWrapper(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            Self::UncheckedParameter_WasmImportData(this, WasmToJSWrapperDescriptor::kWasmImportData),
        );
        CodeAssembler::PopAndReturn_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            result.popCount.to_Node_ptr(),
            result.result0.to_Node_ptr(),
            result.result1.to_Node_ptr(),
            result.result2.to_Node_ptr(),
            result.result3.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_WasmImportData(
        this: *mut Self,
        index: WasmToJSWrapperDescriptor_ParameterIndices,
    ) -> TNode_WasmImportData {
        CodeAssembler::UncheckedParameter_WasmImportData(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperInvalidSig(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmToJsWrapperInvalidSigAssembler);
        WasmToJsWrapperInvalidSigAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmToJsWrapperInvalidSig".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            149,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmToJsWrapperInvalidSig);
        WasmToJsWrapperInvalidSigAssembler::GenerateWasmToJsWrapperInvalidSigImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsWrapperInvalidSigAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmToJsWrapperInvalidSigAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmToJsWrapperInvalidSigAssembler) { WasmToJsWrapperInvalidSigAssembler::dtor(this) }
}

impl WasmToJsWrapperInvalidSigAssembler {
    pub unsafe fn GenerateWasmToJsWrapperInvalidSigImpl(this: *mut Self) {
        let data = Self::UncheckedParameter_WasmImportData(this, WasmToJSWrapperDescriptor::kWasmImportData);
        let context = CodeStubAssembler::LoadObjectField_Context(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_WasmImportData(data),
            offset_of!(WasmImportData, native_context_) as i32,
        );
        CodeAssembler::CallRuntime_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kWasmThrowJSTypeError,
            TNode_Object::new_Context(context),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_WasmImportData(
        this: *mut Self,
        index: WasmToJSWrapperDescriptor_ParameterIndices,
    ) -> TNode_WasmImportData {
        CodeAssembler::UncheckedParameter_WasmImportData(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmConstructorWrapper(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmConstructorWrapperAssembler);
        WasmConstructorWrapperAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmConstructorWrapper".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            182,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmConstructorWrapper);
        WasmConstructorWrapperAssembler::GenerateWasmConstructorWrapperImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmConstructorWrapperAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmConstructorWrapperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmConstructorWrapperAssembler) { WasmConstructorWrapperAssembler::dtor(this) }
}

impl WasmConstructorWrapperAssembler {
    pub unsafe fn GenerateWasmConstructorWrapperImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_WasmConstructorWrapper_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_WasmConstructorWrapper_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87794.p() }),
        );
        let target =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    WasmConstructorWrapperAssembler_GenerateWasmConstructorWrapperImpl_kSlot,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let new_target = Self::Parameter_Object(
            this,
            Builtin_WasmConstructorWrapper_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7da08.p() }),
        );
        let mut non_construct_call = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut non_construct_call,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _non_construct_call = rt::guard(&raw mut non_construct_call);
        let mut create_object = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut create_object,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_object = rt::guard(&raw mut create_object);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50cf2.p() }),
            )),
            &raw mut non_construct_call,
            goto_hint::kNone,
        );
        // When called as a constructor, we have to make sure we're returning a
        // JSReceiver.
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let mut result = CodeAssembler::CallBuiltin_Object_e470(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunctionForwardVarargs,
            TNode_Object::new_Context(context),
            target,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(result),
            )),
            &raw mut create_object,
            goto_hint::kFallthrough,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiver(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    result,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            &raw mut create_object,
            goto_hint::kFallthrough,
        );
        CodeStubArguments::PopAndReturn(
            &raw mut args,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut create_object);
        let this_constructor = Self::Parameter_JSFunction(
            this,
            Builtin_WasmConstructorWrapper_InterfaceDescriptor::kJSTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9d1cd.p() }),
        );
        result = CodeAssembler::CallBuiltin_Object_c77c(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::FastNewObject,
            TNode_Object::new_Context(context),
            this_constructor,
            new_target,
        );
        CodeStubArguments::PopAndReturn(
            &raw mut args,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut non_construct_call);
        CodeAssembler::TailCallBuiltin_TNode_JSFunction_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunction_ReceiverIsNullOrUndefined,
            TNode_Object::new_Context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSFunction {
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

pub const WasmConstructorWrapperAssembler_GenerateWasmConstructorWrapperImpl_kSlot: i32 =
    kConstructorFunctionContextSlot;

impl Generate {
    pub unsafe fn WasmMethodWrapper(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmMethodWrapperAssembler);
        WasmMethodWrapperAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmMethodWrapper".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            238,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmMethodWrapper);
        WasmMethodWrapperAssembler::GenerateWasmMethodWrapperImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMethodWrapperAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmMethodWrapperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmMethodWrapperAssembler) { WasmMethodWrapperAssembler::dtor(this) }
}

impl WasmMethodWrapperAssembler {
    pub unsafe fn GenerateWasmMethodWrapperImpl(this: *mut Self) {
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_WasmMethodWrapper_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let mut args = rt::room!(CodeStubArguments);
        CodeStubArguments::ctor(&raw mut args, &raw mut (*this).base.base, argc);
        let context = Self::Parameter_Context(
            this,
            Builtin_WasmMethodWrapper_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b68a7.p() }),
        );
        let target =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSFunction_JSFunction(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    WasmMethodWrapperAssembler_GenerateWasmMethodWrapperImpl_kSlot,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let start_index = CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        let receiver = TNode_Object::new_JSAny(CodeStubArguments::GetReceiver(&raw const args));
        // We push the receiver twice: once into the usual receiver slot, where
        // the Wasm function callee ignores it; once more as the first parameter.
        let already_on_stack = CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 2);
        let result = CodeAssembler::CallBuiltin_Object_c85f(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunctionForwardVarargs,
            TNode_Object::new_Context(context),
            target,
            already_on_stack,
            start_index,
            receiver,
            receiver,
        );
        CodeStubArguments::PopAndReturn(
            &raw mut args,
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSAny_JSAny(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices,
    ) -> TNode_Int32T {
        CodeAssembler::UncheckedParameter_Int32T(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

pub const WasmMethodWrapperAssembler_GenerateWasmMethodWrapperImpl_kSlot: i32 = kMethodWrapperContextSlot;

impl WasmBuiltinsAssembler {
    pub unsafe fn InSharedSpace(this: *mut Self, object: TNode_HeapObject) -> TNode_BoolT {
        let address = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_HeapObject(object),
        );
        CodeStubAssembler::IsPageFlagSet(
            this as *mut CodeStubAssembler,
            address,
            MemoryChunk::kInSharedHeap.to_usize() as i32,
        )
    }

    pub unsafe fn LoadWasmRefFromSlot(this: *mut Self, object: TNode_Object, offset: TNode_IntPtrT) -> TNode_Object {
        let untagged_offset = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            offset,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kHeapObjectTag as isize),
        );
        CodeAssembler_CheckedNode_Object_0::to_TNode_Object_Object(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::LoadFromObject(
                &raw mut (*this).base.base_CodeAssembler,
                MachineType::AnyTagged(),
                object,
                untagged_offset,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl Generate {
    pub unsafe fn WasmGetOwnProperty(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(WasmGetOwnPropertyAssembler);
        WasmGetOwnPropertyAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmGetOwnProperty".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            279,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::WasmGetOwnProperty);
        WasmGetOwnPropertyAssembler::GenerateWasmGetOwnPropertyImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGetOwnPropertyAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl rt::Destroy for WasmGetOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGetOwnPropertyAssembler) { WasmGetOwnPropertyAssembler::dtor(this) }
}

impl WasmGetOwnPropertyAssembler {
    pub unsafe fn GenerateWasmGetOwnPropertyImpl(this: *mut Self) {
        let object = Self::Parameter_Object(
            this,
            WasmGetOwnPropertyDescriptor::kObject,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f570.p() }),
        );
        let symbol = Self::Parameter_Symbol(
            this,
            WasmGetOwnPropertyDescriptor::kSymbol,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d309b.p() }),
        );
        let mut return_undefined = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut return_undefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _return_undefined = rt::guard(&raw mut return_undefined);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_Object(object),
            )),
            &raw mut return_undefined,
            goto_hint::kNone,
        );
        let heap_object = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base.base_CodeAssembler, object, rt::EMPTY.as_ptr()),
        );
        let map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, heap_object);
        let instance_type =
            TNode_Int32T::new_Uint16T(CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, map));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSReceiverInstanceType(
                &raw mut (*this).base.base,
                instance_type,
            )),
            &raw mut return_undefined,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverInstanceType(
                &raw mut (*this).base.base,
                instance_type,
            )),
            &raw mut return_undefined,
            goto_hint::kNone,
        );
        let js_object =
            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_HeapObject(
                &raw mut (*this).base.base.base_CodeAssembler,
                heap_object,
                rt::EMPTY.as_ptr(),
            ));
        {
            let mut var_meta_storage = rt::room!(TypedCodeAssemblerVariable_HeapObject);
            TypedCodeAssemblerVariable_HeapObject::ctor(
                &raw mut var_meta_storage,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_meta_storage = rt::guard(&raw mut var_meta_storage);
            let mut var_entry = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_entry, &raw mut (*this).base.base.base_CodeAssembler);
            let _var_entry = rt::guard(&raw mut var_entry);
            let mut var_value = rt::room!(TypedCodeAssemblerVariable_Object);
            TypedCodeAssemblerVariable_Object::ctor(&raw mut var_value, &raw mut (*this).base.base.base_CodeAssembler);
            let _var_value = rt::guard(&raw mut var_value);
            let mut var_details = rt::room!(TypedCodeAssemblerVariable_Uint32T);
            TypedCodeAssemblerVariable_Uint32T::ctor(
                &raw mut var_details,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_details = rt::guard(&raw mut var_details);
            let mut if_found_fast = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_found_fast,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_fast = rt::guard(&raw mut if_found_fast);
            let mut if_found_dict = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_found_dict,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_dict = rt::guard(&raw mut if_found_dict);
            let mut got_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut got_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _got_value = rt::guard(&raw mut got_value);
            CodeStubAssembler::TryLookupPropertyInSimpleObject(
                &raw mut (*this).base.base,
                js_object,
                map,
                TNode_Name::new_Symbol(symbol),
                &raw mut if_found_fast,
                &raw mut if_found_dict,
                &raw mut var_meta_storage,
                &raw mut var_entry,
                &raw mut return_undefined,
                &raw mut return_undefined,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_found_fast);
            let descriptors = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_DescriptorArray_DescriptorArray(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_HeapObject::value(&raw const var_meta_storage),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::LoadPropertyFromFastObject_TypedCodeAssemblerVariable_Uint32T_ptr(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSObject(js_object),
                map,
                descriptors,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_entry),
                &raw mut var_details,
                &raw mut var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut got_value);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_found_dict);
            let dictionary = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_HeapObject::value(&raw const var_meta_storage),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                &raw mut (*this).base.base,
                dictionary,
                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_entry),
                &raw mut var_details,
                &raw mut var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut got_value);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut got_value);
            let kind = CodeStubAssembler::DecodeWord32_BitField_PropertyKind_0_1(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(TypedCodeAssemblerVariable_Uint32T::value(&raw const var_details)),
            );
            let kData: i32 = property_kind::kData;
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_Word32T::new_Uint32T(kind),
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        kData,
                    )),
                )),
                &raw mut return_undefined,
                goto_hint::kNone,
            );
            CodeStubAssembler::GotoIfLazyClosure(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Object::value(&raw const var_value),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                &raw mut return_undefined,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_value),
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut return_undefined);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: WasmGetOwnPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Symbol(
        this: *mut Self,
        index: WasmGetOwnPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Symbol {
        CodeAssembler::Parameter_Symbol(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for WasmBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmBuiltinsAssembler) { WasmBuiltinsAssembler::dtor(this) }
}

impl WasmBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}
