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
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_DisposableStackState_0_1, base_kShift_185f4};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_WasmConstructorWrapper_InterfaceDescriptor,
    Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices, Builtin_WasmMethodWrapper_InterfaceDescriptor,
    Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_50cf2, __Cr_source_location___impl_value_7da08,
    __Cr_source_location___impl_value_87794, __Cr_source_location___impl_value_9d1cd,
    __Cr_source_location___impl_value_9f570, __Cr_source_location___impl_value_b68a7,
    __Cr_source_location___impl_value_d309b, __Cr_source_location___impl_value_f705e,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_NativeContext,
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
    BoolT, Float32T, Float64T, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf,
    PhiMachineRepresentationOf_Object, TNode, Uint16T, Uint32T, Word32T, WordT,
};
use crate::src::common::globals::goto_hint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::execution::frame_constants::{BuiltinFrameConstants, CommonFrameConstants, WasmFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::property_kind;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, MaybeObject, internal_Union_e13b5};
use crate::src::runtime::runtime::Runtime;
use crate::src::wasm::wasm_objects::{
    WasmImportData, WasmInstanceObject, WasmTrustedInstanceData, kConstructorFunctionContextSlot,
    kMethodWrapperContextSlot,
};
use rt::offset_of;

impl WasmBuiltinsAssembler {
    pub unsafe fn LoadInstanceDataFromFrame(this: *mut Self) -> TNode<WasmTrustedInstanceData> {
        CodeAssembler::compiler_TrustedCast_T_i8_ptr_i8_ptr_600_51e69::<Object>(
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
        instance_object: TNode<WasmInstanceObject>,
    ) -> TNode<WasmTrustedInstanceData> {
        CodeStubAssembler::LoadTrustedPointerFromObject_4_4(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<WasmInstanceObject>(instance_object),
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
        )
    }

    pub unsafe fn LoadContextFromWasmOrJsFrame(this: *mut Self) -> TNode<NativeContext> {
        const { assert!(BuiltinFrameConstants::kFunctionOffset == WasmFrameConstants::kWasmInstanceDataOffset) };
        rt::local!(context_result, TypedCodeAssemblerVariable<NativeContext>);
        TypedCodeAssemblerVariable::<NativeContext>::ctor::<{ PhiMachineRepresentationOf_NativeContext }>(
            context_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _context_result = rt::guard(context_result);
        let marker_or_context = CodeStubAssembler::LoadFromParentFrame(
            this as *mut CodeStubAssembler,
            CommonFrameConstants::kContextOrFrameTypeOffset,
        );
        rt::local!(is_js_function, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            is_js_function,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _is_js_function = rt::guard(is_js_function);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        // The marker is not really a Smi (see `StackFrame::TypeToMarker`, but it
        // has a Smi tag, so the check does the right thing).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsNotSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(marker_or_context),
            )),
            is_js_function,
            goto_hint::kNone,
        );
        // Otherwise this must be a proper `WASM` frame, holding a
        // `WasmTrustedInstanceData` in the slot.
        let marker = CodeAssembler::BitcastTaggedToWord(&raw mut (*this).base.base_CodeAssembler, marker_or_context);
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(marker),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    StackFrame::TypeToMarker(StackFrame::WASM) as isize,
                )),
            ),
        );
        let instance_data =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadFromParentFrame(
                    this as *mut CodeStubAssembler,
                    WasmFrameConstants::kWasmInstanceDataOffset,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<NativeContext>::op_assign(
            context_result,
            Self::LoadContextFromInstanceData(
                this,
                CodeAssembler::compiler_TrustedCast_T_i8_ptr_i8_ptr_600_51e69::<HeapObject>(
                    &raw mut (*this).base.base_CodeAssembler,
                    instance_data,
                    c"from trusted stack slot".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, is_js_function);
        let context =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Context(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                marker_or_context,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<NativeContext>::op_assign(
            context_result,
            CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::<NativeContext>::value(context_result)
    }

    pub unsafe fn LoadContextFromInstanceData(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<NativeContext> {
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_NativeContext(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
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
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<WasmTrustedInstanceData>(trusted_data),
            WasmTrustedInstanceData::kTablesOffset as i32,
        )
    }

    pub unsafe fn LoadFuncRefsFromInstanceData(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<WasmTrustedInstanceData>(trusted_data),
            WasmTrustedInstanceData::kFuncRefsOffset as i32,
        )
    }

    pub unsafe fn LoadManagedObjectMapsFromInstanceData(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        CodeStubAssembler::LoadObjectField_FixedArray(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<WasmTrustedInstanceData>(trusted_data),
            WasmTrustedInstanceData::kManagedObjectMapsOffset as i32,
        )
    }

    pub unsafe fn StringToFloat64(this: *mut Self, input: TNode<String_>) -> TNode<Float64T> {
        let string_to_float64 = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::wasm_string_to_f64(),
        );
        TNode::<Float64T>::UncheckedCast(CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_1647::<String_>(
            &raw mut (*this).base.base_CodeAssembler,
            string_to_float64.to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Float64()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<String_>>(MachineType::AnyTagged(), input),
        ))
    }
}

impl Generate {
    pub unsafe fn WasmFloat32ToNumber(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WasmFloat32ToNumberAssembler);
        WasmFloat32ToNumberAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmFloat32ToNumber".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmFloat32ToNumber);
        WasmFloat32ToNumberAssembler::GenerateWasmFloat32ToNumberImpl(assembler);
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
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeFloat32ToTagged(
                &raw mut (*this).base.base,
                val,
            )),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float32T(
        this: *mut Self,
        index: WasmFloat32ToNumberDescriptor_ParameterIndices,
    ) -> TNode<Float32T> {
        CodeAssembler::UncheckedParameter::<Float32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
        rt::local!(assembler, WasmFloat64ToNumberAssembler);
        WasmFloat64ToNumberAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmFloat64ToNumber".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            126,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmFloat64ToNumber);
        WasmFloat64ToNumberAssembler::GenerateWasmFloat64ToNumberImpl(assembler);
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
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeFloat64ToTagged(
                &raw mut (*this).base.base,
                val,
            )),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float64T(
        this: *mut Self,
        index: WasmFloat64ToTaggedDescriptor_ParameterIndices,
    ) -> TNode<Float64T> {
        CodeAssembler::UncheckedParameter::<Float64T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
        rt::local!(assembler, WasmFloat64ToStringAssembler);
        WasmFloat64ToStringAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmFloat64ToString".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            131,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmFloat64ToString);
        WasmFloat64ToStringAssembler::GenerateWasmFloat64ToStringImpl(assembler);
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
            TNode::<Object>::new_T::<String_>(CodeStubAssembler::Float64ToString(&raw mut (*this).base.base, val)),
        );
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Float64T(
        this: *mut Self,
        index: WasmFloat64ToTaggedDescriptor_ParameterIndices,
    ) -> TNode<Float64T> {
        CodeAssembler::UncheckedParameter::<Float64T>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
        rt::local!(assembler, JSToWasmLazyDeoptContinuationAssembler);
        JSToWasmLazyDeoptContinuationAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"JSToWasmLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::JSToWasmLazyDeoptContinuation);
        JSToWasmLazyDeoptContinuationAssembler::GenerateJSToWasmLazyDeoptContinuationImpl(assembler);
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
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperCSA(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WasmToJsWrapperCSAAssembler);
        WasmToJsWrapperCSAAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmToJsWrapperCSA".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            142,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmToJsWrapperCSA);
        WasmToJsWrapperCSAAssembler::GenerateWasmToJsWrapperCSAImpl(assembler);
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
    ) -> TNode<WasmImportData> {
        CodeAssembler::UncheckedParameter::<WasmImportData>(&raw mut (*this).base.base.base_CodeAssembler, index)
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
        rt::local!(assembler, WasmToJsWrapperInvalidSigAssembler);
        WasmToJsWrapperInvalidSigAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmToJsWrapperInvalidSig".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            149,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmToJsWrapperInvalidSig);
        WasmToJsWrapperInvalidSigAssembler::GenerateWasmToJsWrapperInvalidSigImpl(assembler);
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
            TNode::<HeapObject>::new_T::<WasmImportData>(data),
            offset_of!(WasmImportData, native_context_) as i32,
        );
        CodeAssembler::CallRuntime::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kWasmThrowJSTypeError,
            TNode::<Object>::new_T::<Context>(context),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn UncheckedParameter_WasmImportData(
        this: *mut Self,
        index: WasmToJSWrapperDescriptor_ParameterIndices,
    ) -> TNode<WasmImportData> {
        CodeAssembler::UncheckedParameter::<WasmImportData>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

impl Generate {
    /// Suppose we wanted to generate JavaScript constructor functions that wrap
    /// exported Wasm functions as follows:
    ///
    ///   function MakeConstructor(wasm_instance, name) {
    ///     let wasm_func = wasm_instance.exports[name];
    ///     return function(...args) {
    ///       return wasm_func(...args);
    ///     }
    ///   }
    ///   let Foo = MakeConstructor(...);
    ///   let foo = new Foo(1, 2, 3);
    ///
    /// This builtin models the code that these functions would have: it fetches the
    /// target Wasm function from a Context slot and tail-calls to it with the
    /// existing arguments on the stack. So when mass-creating such constructors,
    /// we don't need to compile any bytecode, we only need to allocate an
    /// appropriate Context and use this builtin as the code.
    /// Ideas for future optimizations:
    /// (1) Introduce a fast path version of this wrapper that immediately and
    ///     unconditionally performs the tail call; it can be used whenever the
    ///     wrapped function's (dynamic) signature guarantees that it always
    ///     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
    /// (2) Build inlining support in Turbofan that skips the wrapper entirely.
    pub unsafe fn WasmConstructorWrapper(state: *mut CodeAssemblerState) {
        // Suppose we wanted to generate JavaScript constructor functions that wrap
        // exported Wasm functions as follows:
        //
        //   function MakeConstructor(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(...args);
        //     }
        //   }
        //   let Foo = MakeConstructor(...);
        //   let foo = new Foo(1, 2, 3);
        //
        // This builtin models the code that these functions would have: it fetches the
        // target Wasm function from a Context slot and tail-calls to it with the
        // existing arguments on the stack. So when mass-creating such constructors,
        // we don't need to compile any bytecode, we only need to allocate an
        // appropriate Context and use this builtin as the code.
        // Ideas for future optimizations:
        // (1) Introduce a fast path version of this wrapper that immediately and
        //     unconditionally performs the tail call; it can be used whenever the
        //     wrapped function's (dynamic) signature guarantees that it always
        //     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
        // (2) Build inlining support in Turbofan that skips the wrapper entirely.
        rt::local!(assembler, WasmConstructorWrapperAssembler);
        WasmConstructorWrapperAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmConstructorWrapper".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            182,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmConstructorWrapper);
        WasmConstructorWrapperAssembler::GenerateWasmConstructorWrapperImpl(assembler);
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
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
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
        rt::local!(non_construct_call, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            non_construct_call,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _non_construct_call = rt::guard(non_construct_call);
        rt::local!(create_object, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            create_object,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _create_object = rt::guard(create_object);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50cf2.p() }),
            )),
            non_construct_call,
            goto_hint::kNone,
        );
        // When called as a constructor, we have to make sure we're returning a
        // JSReceiver.
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let mut result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_1449::<
            JSFunction,
            Int32T,
            Int32T,
            ReadOnly<Undefined>,
            Object,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunctionForwardVarargs,
            TNode::<Object>::new_T::<Context>(context),
            target,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(result),
            )),
            create_object,
            goto_hint::kFallthrough,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    result,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            create_object,
            goto_hint::kFallthrough,
        );
        CodeStubArguments::PopAndReturn(
            args,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, create_object);
        let this_constructor = Self::Parameter_JSFunction(
            this,
            Builtin_WasmConstructorWrapper_InterfaceDescriptor::kJSTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9d1cd.p() }),
        );
        result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<JSFunction, Object, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::FastNewObject,
            TNode::<Object>::new_T::<Context>(context),
            this_constructor,
            new_target,
        );
        CodeStubArguments::PopAndReturn(
            args,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, non_construct_call);
        CodeAssembler::TailCallBuiltin_Builtin_TNode_Object_T_T_1481::<JSFunction, Int32T>(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunction_ReceiverIsNullOrUndefined,
            TNode::<Object>::new_T::<Context>(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // Suppose we wanted to generate JavaScript constructor functions that wrap
        // exported Wasm functions as follows:
        //
        //   function MakeConstructor(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(...args);
        //     }
        //   }
        //   let Foo = MakeConstructor(...);
        //   let foo = new Foo(1, 2, 3);
        //
        // This builtin models the code that these functions would have: it fetches the
        // target Wasm function from a Context slot and tail-calls to it with the
        // existing arguments on the stack. So when mass-creating such constructors,
        // we don't need to compile any bytecode, we only need to allocate an
        // appropriate Context and use this builtin as the code.
        // Ideas for future optimizations:
        // (1) Introduce a fast path version of this wrapper that immediately and
        //     unconditionally performs the tail call; it can be used whenever the
        //     wrapped function's (dynamic) signature guarantees that it always
        //     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
        // (2) Build inlining support in Turbofan that skips the wrapper entirely.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSFunction(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSFunction> {
        // Suppose we wanted to generate JavaScript constructor functions that wrap
        // exported Wasm functions as follows:
        //
        //   function MakeConstructor(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(...args);
        //     }
        //   }
        //   let Foo = MakeConstructor(...);
        //   let foo = new Foo(1, 2, 3);
        //
        // This builtin models the code that these functions would have: it fetches the
        // target Wasm function from a Context slot and tail-calls to it with the
        // existing arguments on the stack. So when mass-creating such constructors,
        // we don't need to compile any bytecode, we only need to allocate an
        // appropriate Context and use this builtin as the code.
        // Ideas for future optimizations:
        // (1) Introduce a fast path version of this wrapper that immediately and
        //     unconditionally performs the tail call; it can be used whenever the
        //     wrapped function's (dynamic) signature guarantees that it always
        //     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
        // (2) Build inlining support in Turbofan that skips the wrapper entirely.
        CodeAssembler::Parameter_JSFunction(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // Suppose we wanted to generate JavaScript constructor functions that wrap
        // exported Wasm functions as follows:
        //
        //   function MakeConstructor(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(...args);
        //     }
        //   }
        //   let Foo = MakeConstructor(...);
        //   let foo = new Foo(1, 2, 3);
        //
        // This builtin models the code that these functions would have: it fetches the
        // target Wasm function from a Context slot and tail-calls to it with the
        // existing arguments on the stack. So when mass-creating such constructors,
        // we don't need to compile any bytecode, we only need to allocate an
        // appropriate Context and use this builtin as the code.
        // Ideas for future optimizations:
        // (1) Introduce a fast path version of this wrapper that immediately and
        //     unconditionally performs the tail call; it can be used whenever the
        //     wrapped function's (dynamic) signature guarantees that it always
        //     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
        // (2) Build inlining support in Turbofan that skips the wrapper entirely.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // Suppose we wanted to generate JavaScript constructor functions that wrap
        // exported Wasm functions as follows:
        //
        //   function MakeConstructor(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(...args);
        //     }
        //   }
        //   let Foo = MakeConstructor(...);
        //   let foo = new Foo(1, 2, 3);
        //
        // This builtin models the code that these functions would have: it fetches the
        // target Wasm function from a Context slot and tail-calls to it with the
        // existing arguments on the stack. So when mass-creating such constructors,
        // we don't need to compile any bytecode, we only need to allocate an
        // appropriate Context and use this builtin as the code.
        // Ideas for future optimizations:
        // (1) Introduce a fast path version of this wrapper that immediately and
        //     unconditionally performs the tail call; it can be used whenever the
        //     wrapped function's (dynamic) signature guarantees that it always
        //     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
        // (2) Build inlining support in Turbofan that skips the wrapper entirely.
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
        // Suppose we wanted to generate JavaScript constructor functions that wrap
        // exported Wasm functions as follows:
        //
        //   function MakeConstructor(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(...args);
        //     }
        //   }
        //   let Foo = MakeConstructor(...);
        //   let foo = new Foo(1, 2, 3);
        //
        // This builtin models the code that these functions would have: it fetches the
        // target Wasm function from a Context slot and tail-calls to it with the
        // existing arguments on the stack. So when mass-creating such constructors,
        // we don't need to compile any bytecode, we only need to allocate an
        // appropriate Context and use this builtin as the code.
        // Ideas for future optimizations:
        // (1) Introduce a fast path version of this wrapper that immediately and
        //     unconditionally performs the tail call; it can be used whenever the
        //     wrapped function's (dynamic) signature guarantees that it always
        //     returns a JSReceiver (in Wasm terms: a subtype of (ref struct)).
        // (2) Build inlining support in Turbofan that skips the wrapper entirely.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

pub const WasmConstructorWrapperAssembler_GenerateWasmConstructorWrapperImpl_kSlot: i32 =
    kConstructorFunctionContextSlot;

impl Generate {
    /// Similar, but for exported Wasm functions that can be called as methods,
    /// i.e. that pass their JS-side receiver as their Wasm-side first parameter.
    /// To wrap a Wasm function like the following:
    ///
    ///   (func (export "bar") (param $recv externref) (param $other ...)
    ///     (do-something-with $recv)
    ///   )
    ///
    /// we create wrappers here that behave as if they were created by this
    /// JS snippet:
    ///
    ///   function MakeMethod(wasm_instance, name) {
    ///     let wasm_func = wasm_instance.exports[name];
    ///     return function(...args) {
    ///       return wasm_func(this, ...args);
    ///     }
    ///   }
    ///   Foo.prototype.bar = MakeMethod(..., "bar");
    ///
    /// So that when called like this:
    ///
    ///   let foo = new Foo();
    ///   foo.bar("other");
    ///
    /// the Wasm function receives {foo} as $recv and "other" as $other.
    pub unsafe fn WasmMethodWrapper(state: *mut CodeAssemblerState) {
        // Similar, but for exported Wasm functions that can be called as methods,
        // i.e. that pass their JS-side receiver as their Wasm-side first parameter.
        // To wrap a Wasm function like the following:
        //
        //   (func (export "bar") (param $recv externref) (param $other ...)
        //     (do-something-with $recv)
        //   )
        //
        // we create wrappers here that behave as if they were created by this
        // JS snippet:
        //
        //   function MakeMethod(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(this, ...args);
        //     }
        //   }
        //   Foo.prototype.bar = MakeMethod(..., "bar");
        //
        // So that when called like this:
        //
        //   let foo = new Foo();
        //   foo.bar("other");
        //
        // the Wasm function receives {foo} as $recv and "other" as $other.
        rt::local!(assembler, WasmMethodWrapperAssembler);
        WasmMethodWrapperAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmMethodWrapper".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            238,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmMethodWrapper);
        WasmMethodWrapperAssembler::GenerateWasmMethodWrapperImpl(assembler);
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
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base, argc);
        let context = Self::Parameter_Context(
            this,
            Builtin_WasmMethodWrapper_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b68a7.p() }),
        );
        let target =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    WasmMethodWrapperAssembler_GenerateWasmMethodWrapperImpl_kSlot,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let start_index = CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 0);
        let receiver = TNode::<Object>::new_T::<JSAny>(CodeStubArguments::GetReceiver(args));
        // We push the receiver twice: once into the usual receiver slot, where
        // the Wasm function callee ignores it; once more as the first parameter.
        let already_on_stack = CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 2);
        let result = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_T_T_1449::<
            JSFunction,
            Int32T,
            Int32T,
            Object,
            Object,
            Object,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            builtin::CallFunctionForwardVarargs,
            TNode::<Object>::new_T::<Context>(context),
            target,
            already_on_stack,
            start_index,
            receiver,
            receiver,
        );
        CodeStubArguments::PopAndReturn(
            args,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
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
    ) -> TNode<Context> {
        // Similar, but for exported Wasm functions that can be called as methods,
        // i.e. that pass their JS-side receiver as their Wasm-side first parameter.
        // To wrap a Wasm function like the following:
        //
        //   (func (export "bar") (param $recv externref) (param $other ...)
        //     (do-something-with $recv)
        //   )
        //
        // we create wrappers here that behave as if they were created by this
        // JS snippet:
        //
        //   function MakeMethod(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(this, ...args);
        //     }
        //   }
        //   Foo.prototype.bar = MakeMethod(..., "bar");
        //
        // So that when called like this:
        //
        //   let foo = new Foo();
        //   foo.bar("other");
        //
        // the Wasm function receives {foo} as $recv and "other" as $other.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // Similar, but for exported Wasm functions that can be called as methods,
        // i.e. that pass their JS-side receiver as their Wasm-side first parameter.
        // To wrap a Wasm function like the following:
        //
        //   (func (export "bar") (param $recv externref) (param $other ...)
        //     (do-something-with $recv)
        //   )
        //
        // we create wrappers here that behave as if they were created by this
        // JS snippet:
        //
        //   function MakeMethod(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(this, ...args);
        //     }
        //   }
        //   Foo.prototype.bar = MakeMethod(..., "bar");
        //
        // So that when called like this:
        //
        //   let foo = new Foo();
        //   foo.bar("other");
        //
        // the Wasm function receives {foo} as $recv and "other" as $other.
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
        // Similar, but for exported Wasm functions that can be called as methods,
        // i.e. that pass their JS-side receiver as their Wasm-side first parameter.
        // To wrap a Wasm function like the following:
        //
        //   (func (export "bar") (param $recv externref) (param $other ...)
        //     (do-something-with $recv)
        //   )
        //
        // we create wrappers here that behave as if they were created by this
        // JS snippet:
        //
        //   function MakeMethod(wasm_instance, name) {
        //     let wasm_func = wasm_instance.exports[name];
        //     return function(...args) {
        //       return wasm_func(this, ...args);
        //     }
        //   }
        //   Foo.prototype.bar = MakeMethod(..., "bar");
        //
        // So that when called like this:
        //
        //   let foo = new Foo();
        //   foo.bar("other");
        //
        // the Wasm function receives {foo} as $recv and "other" as $other.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmBuiltinsAssembler::dtor(this as *mut WasmBuiltinsAssembler); }
}

pub const WasmMethodWrapperAssembler_GenerateWasmMethodWrapperImpl_kSlot: i32 = kMethodWrapperContextSlot;

impl WasmBuiltinsAssembler {
    pub unsafe fn InSharedSpace(this: *mut Self, object: TNode<HeapObject>) -> TNode<BoolT> {
        let address = CodeAssembler::BitcastTaggedToWord(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapObject>(object),
        );
        CodeStubAssembler::IsPageFlagSet(
            this as *mut CodeStubAssembler,
            address,
            MemoryChunk::kInSharedHeap.to_usize() as i32,
        )
    }

    pub unsafe fn LoadWasmRefFromSlot(this: *mut Self, object: TNode<Object>, offset: TNode<IntPtrT>) -> TNode<Object> {
        let untagged_offset = CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            offset,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kHeapObjectTag as isize),
        );
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Object(&mut CodeAssembler::Cast(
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
    /// Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
    /// objects. This builtin checks for presence of such symbols; it is a
    /// specialization of "GetOwnProperty" behavior: if the object is not a plain
    /// JS object or the property is not an own data property, return undefined.
    /// To allow compilers to assume no side effects from this builtin, it's
    /// particularly important to not invoke any getters.
    pub unsafe fn WasmGetOwnProperty(state: *mut CodeAssemblerState) {
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
        rt::local!(assembler, WasmGetOwnPropertyAssembler);
        WasmGetOwnPropertyAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WasmGetOwnProperty".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            279,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::WasmGetOwnProperty);
        WasmGetOwnPropertyAssembler::GenerateWasmGetOwnPropertyImpl(assembler);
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
        rt::local!(return_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_undefined,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _return_undefined = rt::guard(return_undefined);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            return_undefined,
            goto_hint::kNone,
        );
        let heap_object =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            ));
        let map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, heap_object);
        let instance_type =
            TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, map));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiverInstanceType(
                &raw mut (*this).base.base,
                instance_type,
            )),
            return_undefined,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSpecialReceiverInstanceType(
                &raw mut (*this).base.base,
                instance_type,
            )),
            return_undefined,
            goto_hint::kNone,
        );
        let js_object =
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSObject(&mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base.base_CodeAssembler,
                heap_object,
                rt::EMPTY.as_ptr(),
            ));
        {
            rt::local!(var_meta_storage, TypedCodeAssemblerVariable<HeapObject>);
            TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
                var_meta_storage,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_meta_storage = rt::guard(var_meta_storage);
            rt::local!(var_entry, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_entry,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_entry = rt::guard(var_entry);
            rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
            TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
                var_value,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_value = rt::guard(var_value);
            rt::local!(var_details, TypedCodeAssemblerVariable<Uint32T>);
            TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
                var_details,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_details = rt::guard(var_details);
            rt::local!(if_found_fast, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_found_fast,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_fast = rt::guard(if_found_fast);
            rt::local!(if_found_dict, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_found_dict,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_dict = rt::guard(if_found_dict);
            rt::local!(got_value, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                got_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _got_value = rt::guard(got_value);
            CodeStubAssembler::TryLookupPropertyInSimpleObject(
                &raw mut (*this).base.base,
                js_object,
                map,
                TNode::<Name>::new_T::<Symbol>(symbol),
                if_found_fast,
                if_found_dict,
                var_meta_storage,
                var_entry,
                return_undefined,
                return_undefined,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_found_fast);
            let descriptors =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_DescriptorArray(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::LoadPropertyFromFastObject_TypedCodeAssemblerVariable_Uint32T_ptr(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSObject>(js_object),
                map,
                descriptors,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                var_details,
                var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, got_value);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_found_dict);
            let dictionary =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::LoadPropertyFromDictionary_NameDictionary(
                &raw mut (*this).base.base,
                dictionary,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                var_details,
                var_value,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, got_value);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, got_value);
            let kind = CodeStubAssembler::DecodeWord32::<
                { base_kShift_185f4 },
                { BitField_DisposableStackState_0_1::base_kMask_b80cf },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::new_T::<Uint32T>(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
            );
            let kData = property_kind::kData;
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(kind),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        kData,
                    )),
                )),
                return_undefined,
                goto_hint::kNone,
            );
            CodeStubAssembler::GotoIfLazyClosure(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAnyOrSharedFunctionInfo_JSAnyOrSharedFunctionInfo(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Object>::value(var_value),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                return_undefined,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_undefined);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: WasmGetOwnPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Symbol(
        this: *mut Self,
        index: WasmGetOwnPropertyDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Symbol> {
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
        CodeAssembler::Parameter_Symbol(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::ctor(this as *mut WasmBuiltinsAssembler, state);
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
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
