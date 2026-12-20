// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-wasm-gen.cc, src/builtins/builtins-wasm-gen.h

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional;
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1128_VALUE, SOURCE_LOCATION_IMPL_1617_VALUE, SOURCE_LOCATION_IMPL_1651_VALUE,
    SOURCE_LOCATION_IMPL_501_VALUE, SOURCE_LOCATION_IMPL_746_VALUE, SOURCE_LOCATION_IMPL_837_VALUE,
    SOURCE_LOCATION_IMPL_856_VALUE, SOURCE_LOCATION_IMPL_966_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
    PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_51, SingleParameterOnStackDescriptorParameterIndices,
    WasmFloat32ToNumberDescriptorParameterIndices, WasmFloat64ToTaggedDescriptorParameterIndices,
    WasmToJSWrapperDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Float32T, Float64T, Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint32T, Word32T, WordT,
};
use crate::src::common::globals::GotoHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    TypedCodeAssemblerVariable, cast_2, cast_4,
};
use crate::src::execution::frame_constants::{BuiltinFrameConstants, CommonFrameConstants, WasmFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::PropertyKind;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::MaybeObject;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG;
use crate::src::wasm::wasm_objects::{
    CONSTRUCTOR_FUNCTION_CONTEXT_SLOT, METHOD_WRAPPER_CONTEXT_SLOT, WasmImportData, WasmInstanceObject,
    WasmTrustedInstanceData,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl WasmBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for WasmBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmBuiltinsAssembler) { WasmBuiltinsAssembler::destroy(this) }
}

impl WasmBuiltinsAssembler {
    pub unsafe fn load_instance_data_from_frame(this: *mut Self) -> TNode<WasmTrustedInstanceData> {
        CodeAssembler::trusted_cast_wasm_trusted_instance_data::<Object>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::load_from_parent_frame(
                this as *mut CodeStubAssembler,
                WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET,
            ),
            c"from trusted stack slot".as_ptr(),
            rt::EMPTY.as_ptr(),
        )
    }

    pub unsafe fn load_trusted_data_from_instance(
        this: *mut Self,
        instance_object: TNode<WasmInstanceObject>,
    ) -> TNode<WasmTrustedInstanceData> {
        CodeStubAssembler::load_trusted_pointer_from_object_2::<
            WasmTrustedInstanceData,
            { WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_wasm_instance_object(instance_object),
            offset_of!(WasmInstanceObject, trusted_data) as i32,
        )
    }

    pub unsafe fn load_context_from_wasm_or_js_frame(this: *mut Self) -> TNode<NativeContext> {
        const { assert!(BuiltinFrameConstants::FUNCTION_OFFSET == WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET) };
        rt::object!(
            TypedCodeAssemblerVariable<NativeContext>,
            context_result = TypedCodeAssemblerVariable::<NativeContext>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let marker_or_context = CodeStubAssembler::load_from_parent_frame(
            this as *mut CodeStubAssembler,
            CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET,
        );
        rt::object!(
            is_js_function = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // The marker is not really a Smi (see `StackFrame::type_to_marker`, but it
        // has a Smi tag, so the check does the right thing).
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_not_smi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::from_t_node_object(marker_or_context),
            )),
            is_js_function,
            GotoHint::None,
        );
        // Otherwise this must be a proper `WASM` frame, holding a
        // `WasmTrustedInstanceData` in the slot.
        let marker =
            CodeAssembler::bitcast_tagged_to_word(&raw mut (*this).base.base_code_assembler, marker_or_context);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeAssembler::word_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(marker),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    StackFrame::type_to_marker(StackFrame::WASM) as isize,
                )),
            ),
        );
        let instance_data = cast_2!(
            this,
            CodeStubAssembler::load_from_parent_frame(
                this as *mut CodeStubAssembler,
                WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET
            )
        );
        TypedCodeAssemblerVariable::<NativeContext>::assign(
            context_result,
            Self::load_context_from_instance_data(
                this,
                CodeAssembler::trusted_cast_wasm_trusted_instance_data::<HeapObject>(
                    &raw mut (*this).base.base_code_assembler,
                    instance_data,
                    c"from trusted stack slot".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, is_js_function);
        let context =
            <CodeAssemblerCheckedNode<Object, true>>::to_context_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                marker_or_context,
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<NativeContext>::assign(
            context_result,
            CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        TypedCodeAssemblerVariable::<NativeContext>::value(context_result)
    }

    pub unsafe fn load_context_from_instance_data(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<NativeContext> {
        <CodeAssemblerCheckedNode<Object, false>>::to_native_context_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::AnyTagged(),
                trusted_data.to_node_ptr(),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    (WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32 - HEAP_OBJECT_TAG) as isize,
                )
                .to_node_ptr(),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn load_tables_from_instance_data(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        CodeStubAssembler::load_object_field_as_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_wasm_trusted_instance_data(trusted_data),
            WasmTrustedInstanceData::TABLES_OFFSET as i32,
        )
    }

    pub unsafe fn load_func_refs_from_instance_data(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        CodeStubAssembler::load_object_field_as_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_wasm_trusted_instance_data(trusted_data),
            WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
        )
    }

    pub unsafe fn load_managed_object_maps_from_instance_data(
        this: *mut Self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        CodeStubAssembler::load_object_field_as_fixed_array(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_wasm_trusted_instance_data(trusted_data),
            WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32,
        )
    }

    pub unsafe fn string_to_float64(this: *mut Self, input: TNode<String>) -> TNode<Float64T> {
        let string_to_float64 = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::wasm_string_to_f64(),
        );
        TNode::unchecked_cast(CodeAssembler::call_c_function_machine_type_optional::<String>(
            &raw mut (*this).base.base_code_assembler,
            string_to_float64.to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::Float64()),
            make_pair::<MachineType, TNode<String>>(MachineType::AnyTagged(), input),
        ))
    }
}

impl Generate {
    pub unsafe fn WasmFloat32ToNumber(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmFloat32ToNumberAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmFloat32ToNumber".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            121,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmFloat32ToNumber);
        WasmFloat32ToNumberAssembler::generate_wasm_float32_to_number_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat32ToNumberAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmFloat32ToNumberAssembler {
    pub unsafe fn generate_wasm_float32_to_number_impl(this: *mut Self) {
        let val = Self::unchecked_parameter(this, WasmFloat32ToNumberDescriptorParameterIndices::Value);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float32_to_tagged(
                &raw mut (*this).base.base,
                val,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: WasmFloat32ToNumberDescriptorParameterIndices,
    ) -> TNode<Float32T> {
        CodeAssembler::unchecked_parameter::<Float32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmFloat32ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat32ToNumberAssembler) { WasmFloat32ToNumberAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn WasmFloat64ToNumber(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmFloat64ToNumberAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmFloat64ToNumber".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            126,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmFloat64ToNumber);
        WasmFloat64ToNumberAssembler::generate_wasm_float64_to_number_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToNumberAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmFloat64ToNumberAssembler {
    pub unsafe fn generate_wasm_float64_to_number_impl(this: *mut Self) {
        let val = Self::unchecked_parameter(this, WasmFloat64ToTaggedDescriptorParameterIndices::Value);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                &raw mut (*this).base.base,
                val,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: WasmFloat64ToTaggedDescriptorParameterIndices,
    ) -> TNode<Float64T> {
        CodeAssembler::unchecked_parameter::<Float64T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmFloat64ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat64ToNumberAssembler) { WasmFloat64ToNumberAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn WasmFloat64ToString(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmFloat64ToStringAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmFloat64ToString".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            131,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmFloat64ToString);
        WasmFloat64ToStringAssembler::generate_wasm_float64_to_string_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToStringAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmFloat64ToStringAssembler {
    pub unsafe fn generate_wasm_float64_to_string_impl(this: *mut Self) {
        let val = Self::unchecked_parameter(this, WasmFloat64ToTaggedDescriptorParameterIndices::Value);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_string(CodeStubAssembler::float64_to_string(&raw mut (*this).base.base, val)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: WasmFloat64ToTaggedDescriptorParameterIndices,
    ) -> TNode<Float64T> {
        CodeAssembler::unchecked_parameter::<Float64T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmFloat64ToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat64ToStringAssembler) { WasmFloat64ToStringAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn JSToWasmLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        rt::object!(assembler = JSToWasmLazyDeoptContinuationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"JSToWasmLazyDeoptContinuation".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            136,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::JSToWasmLazyDeoptContinuation);
        JSToWasmLazyDeoptContinuationAssembler::generate_js_to_wasm_lazy_deopt_continuation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmLazyDeoptContinuationAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl JSToWasmLazyDeoptContinuationAssembler {
    pub unsafe fn generate_js_to_wasm_lazy_deopt_continuation_impl(this: *mut Self) {
        // Return the argument.
        let value = Self::parameter(
            this,
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_856_VALUE.p() }),
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for JSToWasmLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSToWasmLazyDeoptContinuationAssembler) {
        JSToWasmLazyDeoptContinuationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperCSA(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmToJsWrapperCSAAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmToJsWrapperCSA".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            142,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmToJsWrapperCSA);
        WasmToJsWrapperCSAAssembler::generate_wasm_to_js_wrapper_csa_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsWrapperCSAAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmToJsWrapperCSAAssembler {
    pub unsafe fn generate_wasm_to_js_wrapper_csa_impl(this: *mut Self) {
        let result = TorqueGeneratedExportedMacrosAssembler::WasmToJSWrapper(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            Self::unchecked_parameter(this, WasmToJSWrapperDescriptorParameterIndices::WasmImportData),
        );
        CodeAssembler::pop_and_return_with_value2(
            &raw mut (*this).base.base.base_code_assembler,
            result.pop_count.to_node_ptr(),
            result.result0.to_node_ptr(),
            result.result1.to_node_ptr(),
            result.result2.to_node_ptr(),
            result.result3.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: WasmToJSWrapperDescriptorParameterIndices,
    ) -> TNode<WasmImportData> {
        CodeAssembler::unchecked_parameter::<WasmImportData>(
            &raw mut (*this).base.base.base_code_assembler,
            index as i32,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmToJsWrapperCSAAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmToJsWrapperCSAAssembler) { WasmToJsWrapperCSAAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperInvalidSig(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmToJsWrapperInvalidSigAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmToJsWrapperInvalidSig".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            149,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmToJsWrapperInvalidSig);
        WasmToJsWrapperInvalidSigAssembler::generate_wasm_to_js_wrapper_invalid_sig_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsWrapperInvalidSigAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmToJsWrapperInvalidSigAssembler {
    pub unsafe fn generate_wasm_to_js_wrapper_invalid_sig_impl(this: *mut Self) {
        let data = Self::unchecked_parameter(this, WasmToJSWrapperDescriptorParameterIndices::WasmImportData);
        let context = CodeStubAssembler::load_object_field_as_context(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_wasm_import_data(data),
            offset_of!(WasmImportData, native_context) as i32,
        );
        CodeAssembler::call_runtime::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::WasmThrowJSTypeError,
            TNode::<Object>::from_t_node_context(context),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: WasmToJSWrapperDescriptorParameterIndices,
    ) -> TNode<WasmImportData> {
        CodeAssembler::unchecked_parameter::<WasmImportData>(
            &raw mut (*this).base.base.base_code_assembler,
            index as i32,
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
    }
}

impl rt::Destroy for WasmToJsWrapperInvalidSigAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmToJsWrapperInvalidSigAssembler) {
        WasmToJsWrapperInvalidSigAssembler::destroy(this)
    }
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
        rt::object!(assembler = WasmConstructorWrapperAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmConstructorWrapper".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            182,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmConstructorWrapper);
        WasmConstructorWrapperAssembler::generate_wasm_constructor_wrapper_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmConstructorWrapperAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmConstructorWrapperAssembler {
    pub unsafe fn generate_wasm_constructor_wrapper_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSActualArgumentsCount,
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1617_VALUE.p() }),
        );
        let target =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    GENERATE_WASM_CONSTRUCTOR_WRAPPER_IMPL_SLOT,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1651_VALUE.p() }),
        );
        rt::object!(
            non_construct_call = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            create_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                &raw mut (*this).base.base,
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1128_VALUE.p() }),
            )),
            non_construct_call,
            GotoHint::None,
        );
        // When called as a constructor, we have to make sure we're returning a
        // JSReceiver.
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let mut result =
            CodeAssembler::call_builtin_t_node_builtin::<JSFunction, Int32T, Int32T, ReadOnly<Undefined>, Object>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::CallFunctionForwardVarargs,
                TNode::<Object>::from_t_node_context(context),
                target,
                CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, 1),
                CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                CodeStubAssembler::undefined_constant(&raw mut (*this).base.base),
            );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::from_t_node_object(result),
            )),
            create_object,
            GotoHint::Fallthrough,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver(
                &raw mut (*this).base.base,
                cast_4!(this, result),
            )),
            create_object,
            GotoHint::Fallthrough,
        );
        CodeStubArguments::pop_and_return(
            args,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        bind_2!(this, create_object);
        let this_constructor = Self::parameter::<JSFunction>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_501_VALUE.p() }),
        );
        result = CodeAssembler::call_builtin::<JSFunction, Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::FastNewObject,
            TNode::<Object>::from_t_node_context(context),
            this_constructor,
            new_target,
        );
        CodeStubArguments::pop_and_return(
            args,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
        bind_2!(this, non_construct_call);
        CodeAssembler::tail_call_builtin_builtin::<JSFunction, Int32T>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CallFunction_ReceiverIsNullOrUndefined,
            TNode::<Object>::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }
}

pub const GENERATE_WASM_CONSTRUCTOR_WRAPPER_IMPL_SLOT: i32 = CONSTRUCTOR_FUNCTION_CONTEXT_SLOT;

impl WasmConstructorWrapperAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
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
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34,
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
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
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
}

impl rt::Destroy for WasmConstructorWrapperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmConstructorWrapperAssembler) { WasmConstructorWrapperAssembler::destroy(this) }
}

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
        rt::object!(assembler = WasmMethodWrapperAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmMethodWrapper".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            238,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmMethodWrapper);
        WasmMethodWrapperAssembler::generate_wasm_method_wrapper_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMethodWrapperAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmMethodWrapperAssembler {
    pub unsafe fn generate_wasm_method_wrapper_impl(this: *mut Self) {
        let argc = Self::unchecked_parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125::JSActualArgumentsCount,
        );
        rt::local!(args = CodeStubArguments::construct_int32_t(&raw mut (*this).base.base, argc));
        let context = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_746_VALUE.p() }),
        );
        let target =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    context,
                    GENERATE_WASM_METHOD_WRAPPER_IMPL_SLOT,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let start_index = CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, 0);
        let receiver = TNode::<Object>::from_t_node_js_any(CodeStubArguments::get_receiver(args));
        // We push the receiver twice: once into the usual receiver slot, where
        // the Wasm function callee ignores it; once more as the first parameter.
        let already_on_stack = CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, 2);
        let result = CodeAssembler::call_builtin_t_node_t_node::<JSFunction, Int32T, Int32T, Object, Object, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            builtin::CallFunctionForwardVarargs,
            TNode::<Object>::from_t_node_context(context),
            target,
            already_on_stack,
            start_index,
            receiver,
            receiver,
        );
        CodeStubArguments::pop_and_return(
            args,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                result,
                rt::EMPTY.as_ptr(),
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }
}

pub const GENERATE_WASM_METHOD_WRAPPER_IMPL_SLOT: i32 = METHOD_WRAPPER_CONTEXT_SLOT;

impl WasmMethodWrapperAssembler {
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125,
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
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125,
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
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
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
}

impl rt::Destroy for WasmMethodWrapperAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmMethodWrapperAssembler) { WasmMethodWrapperAssembler::destroy(this) }
}

impl WasmBuiltinsAssembler {
    pub unsafe fn in_shared_space(this: *mut Self, object: TNode<HeapObject>) -> TNode<BoolT> {
        let address = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(object),
        );
        CodeStubAssembler::is_page_flag_set(
            this as *mut CodeStubAssembler,
            address,
            MemoryChunk::IN_SHARED_HEAP.to_usize() as i32,
        )
    }

    pub unsafe fn load_wasm_ref_from_slot(
        this: *mut Self,
        object: TNode<Object>,
        offset: TNode<IntPtrT>,
    ) -> TNode<Object> {
        let untagged_offset = CodeAssembler::int_ptr_sub(
            &raw mut (*this).base.base_code_assembler,
            offset,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, HEAP_OBJECT_TAG as isize),
        );
        <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_from_object(
                &raw mut (*this).base.base_code_assembler,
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
        rt::object!(assembler = WasmGetOwnPropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmGetOwnProperty".as_ptr(),
            c"../../src/builtins/builtins-wasm-gen.cc".as_ptr(),
            279,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::WasmGetOwnProperty);
        WasmGetOwnPropertyAssembler::generate_wasm_get_own_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGetOwnPropertyAssembler {
    pub base: WasmBuiltinsAssembler,
}

impl WasmGetOwnPropertyAssembler {
    pub unsafe fn generate_wasm_get_own_property_impl(this: *mut Self) {
        let object = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_51::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_837_VALUE.p() }),
        );
        let symbol = Self::parameter::<Symbol>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_51::Symbol,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_966_VALUE.p() }),
        );
        rt::object!(
            return_undefined = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::from_t_node_object(object),
            )),
            return_undefined,
            GotoHint::None,
        );
        let heap_object = cast_4!(this, object);
        let map = CodeStubAssembler::load_map(&raw mut (*this).base.base, heap_object);
        let instance_type = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::load_map_instance_type(
            &raw mut (*this).base.base,
            map,
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_instance_type(
                &raw mut (*this).base.base,
                instance_type,
            )),
            return_undefined,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_instance_type(
                &raw mut (*this).base.base,
                instance_type,
            )),
            return_undefined,
            GotoHint::None,
        );
        let js_object =
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                heap_object,
                rt::EMPTY.as_ptr(),
            ));
        {
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                var_meta_storage = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    &raw mut (*this).base.base.base_code_assembler
                )
            );
            rt::object!(
                if_found_fast = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_found_dict = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                got_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeStubAssembler::try_lookup_property_in_simple_object(
                &raw mut (*this).base.base,
                js_object,
                map,
                TNode::<Name>::from_t_node_symbol(symbol),
                if_found_fast,
                if_found_dict,
                var_meta_storage,
                var_entry,
                return_undefined,
                return_undefined,
            );
            bind_2!(this, if_found_fast);
            let descriptors = <CodeAssemblerCheckedNode<HeapObject, true>>::to_descriptor_array_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::load_property_from_fast_object(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_object(js_object),
                map,
                descriptors,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                var_details,
                var_value,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, got_value);
            bind_2!(this, if_found_dict);
            let dictionary = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::load_property_from_dictionary_name_dictionary(
                &raw mut (*this).base.base,
                dictionary,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                var_details,
                var_value,
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, got_value);
            bind_2!(this, got_value);
            let kind = CodeStubAssembler::decode_word32::<
                { BIT_FIELD_SHIFT_0 },
                { <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(TypedCodeAssemblerVariable::<Uint32T>::value(var_details)),
            );
            let data = PropertyKind::Data as i32;
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(kind),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        data,
                    )),
                )),
                return_undefined,
                GotoHint::None,
            );
            CodeStubAssembler::goto_if_lazy_closure(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_any_or_shared_function_info_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Object>::value(var_value),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                return_undefined,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<Object>::value(var_value),
            );
        }
        bind_2!(this, return_undefined);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmBuiltinsAssembler::destroy(this as *mut WasmBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_51,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WasmBuiltinsAssembler::construct(this as *mut WasmBuiltinsAssembler, state);
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
    }
}

impl rt::Destroy for WasmGetOwnPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGetOwnPropertyAssembler) { WasmGetOwnPropertyAssembler::destroy(this) }
}
