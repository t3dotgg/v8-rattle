// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-wasm-gen.cc, src/builtins/builtins-wasm-gen.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional_3;
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1031_VALUE, SOURCE_LOCATION_IMPL_133_VALUE, SOURCE_LOCATION_IMPL_171_VALUE,
    SOURCE_LOCATION_IMPL_1896_VALUE, SOURCE_LOCATION_IMPL_1913_VALUE, SOURCE_LOCATION_IMPL_383_VALUE,
    SOURCE_LOCATION_IMPL_595_VALUE, SOURCE_LOCATION_IMPL_833_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
    PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT,
};
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_54, SingleParameterOnStackDescriptorParameterIndices,
    WasmFloat32ToNumberDescriptorParameterIndices, WasmFloat64ToTaggedDescriptorParameterIndices,
    WasmToJSWrapperDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Float32T, Float64T, Int32T, IntPtrT, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint32T,
};
use crate::src::common::globals::GotoHint;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::execution::frame_constants::{BuiltinFrameConstants, CommonFrameConstants, WasmFrameConstants};
use crate::src::execution::frames::StackFrame;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::PropertyKind;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{JSAny, JSAnyOrSharedFunctionInfo};
use crate::src::runtime::runtime::FunctionId;
use crate::src::wasm::wasm_objects::{
    CONSTRUCTOR_FUNCTION_CONTEXT_SLOT, METHOD_WRAPPER_CONTEXT_SLOT, WasmImportData, WasmInstanceObject,
    WasmTrustedInstanceData,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(WasmBuiltinsAssembler, base: CodeStubAssembler);

impl WasmBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for WasmBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmBuiltinsAssembler) { WasmBuiltinsAssembler::destroy(&*this) }
}

impl WasmBuiltinsAssembler {
    pub unsafe fn load_instance_data_from_frame(&self) -> TNode<WasmTrustedInstanceData> {
        self.trusted_cast::<WasmTrustedInstanceData, Object>(
            self.load_from_parent_frame(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET),
            c"from trusted stack slot".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
        )
    }

    pub unsafe fn load_trusted_data_from_instance(
        &self,
        instance_object: TNode<WasmInstanceObject>,
    ) -> TNode<WasmTrustedInstanceData> {
        self.load_trusted_pointer_from_object_4_4(
            TNode::<HeapObject>::from_t_node_wasm_instance_object(instance_object),
            offset_of!(WasmInstanceObject, trusted_data) as i32,
        )
    }

    pub unsafe fn load_context_from_wasm_or_js_frame(&self) -> TNode<NativeContext> {
        const { assert!(BuiltinFrameConstants::FUNCTION_OFFSET == WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET) };
        rt::object!(
            TypedCodeAssemblerVariable<NativeContext>,
            context_result = TypedCodeAssemblerVariable::<NativeContext>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_NATIVE_CONTEXT as u8 },
            >(self.base_code_assembler.p())
        );
        let marker_or_context = self.load_from_parent_frame(CommonFrameConstants::CONTEXT_OR_FRAME_TYPE_OFFSET);
        rt::object!(
            is_js_function =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // The marker is not really a Smi (see `StackFrame::type_to_marker`, but it
        // has a Smi tag, so the check does the right thing).
        self.goto_if(
            TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(marker_or_context))),
            is_js_function,
            GotoHint::None,
        );
        // Otherwise this must be a proper `WASM` frame, holding a
        // `WasmTrustedInstanceData` in the slot.
        let marker = self.bitcast_tagged_to_word(marker_or_context);
        self.fast_check(self.word_equal(
            TNode::from_t_node_int_ptr_t(marker),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(StackFrame::type_to_marker(StackFrame::WASM) as isize)),
        ));
        let instance_data =
            cast!(self, self.load_from_parent_frame(WasmFrameConstants::WASM_INSTANCE_DATA_OFFSET), Object, HeapObject);
        context_result.assign(self.load_context_from_instance_data(
            self.trusted_cast::<WasmTrustedInstanceData, HeapObject>(
                instance_data,
                c"from trusted stack slot".p(),
                Ptr::new(rt::EMPTY.as_ptr()),
            ),
        ));
        self.goto(done);
        self.bind(is_js_function);
        let context = cast!(self, marker_or_context, Object, Context);
        context_result.assign(self.load_native_context(context));
        self.goto(done);
        self.bind(done);
        context_result.value()
    }

    pub unsafe fn load_context_from_instance_data(
        &self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<NativeContext> {
        cast!(
            self,
            self.load_machine_type_with_offset(
                MachineType::AnyTagged(),
                trusted_data.to_node_ptr(),
                self.int_ptr_constant(
                    (WasmTrustedInstanceData::NATIVE_CONTEXT_OFFSET as i32 - HEAP_OBJECT_TAG) as isize
                )
                .to_node_ptr()
            ),
            NativeContext
        )
    }

    pub unsafe fn load_tables_from_instance_data(
        &self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_wasm_trusted_instance_data(trusted_data),
            WasmTrustedInstanceData::TABLES_OFFSET as i32,
        )
    }

    pub unsafe fn load_func_refs_from_instance_data(
        &self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_wasm_trusted_instance_data(trusted_data),
            WasmTrustedInstanceData::FUNC_REFS_OFFSET as i32,
        )
    }

    pub unsafe fn load_managed_object_maps_from_instance_data(
        &self,
        trusted_data: TNode<WasmTrustedInstanceData>,
    ) -> TNode<FixedArray> {
        self.load_object_field_as::<FixedArray, MachineTypeOf_2<FixedArray>>(
            TNode::<HeapObject>::from_t_node_wasm_trusted_instance_data(trusted_data),
            WasmTrustedInstanceData::MANAGED_OBJECT_MAPS_OFFSET as i32,
        )
    }

    pub unsafe fn string_to_float64(&self, input: TNode<String>) -> TNode<Float64T> {
        let string_to_float64 = self.external_constant(ExternalReference::wasm_string_to_f64());
        TNode::unchecked_cast(self.call_c_function_with_carg::<String>(
            string_to_float64.to_node_ptr(),
            optional_3::from_value(MachineType::Float64()),
            make_pair::<MachineType, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(
                MachineType::AnyTagged(),
                input,
            ),
        ))
    }
}

impl Generate {
    pub unsafe fn WasmFloat32ToNumber(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmFloat32ToNumberAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmFloat32ToNumber".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            121,
        );
        assembler.emit_builtin_prolog(builtin::WasmFloat32ToNumber);
        assembler.generate_wasm_float32_to_number_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat32ToNumberAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmFloat32ToNumberAssembler, base: WasmBuiltinsAssembler);

impl WasmFloat32ToNumberAssembler {
    pub unsafe fn generate_wasm_float32_to_number_impl(&self) {
        let val = self.unchecked_parameter(WasmFloat32ToNumberDescriptorParameterIndices::Value);
        self.return_(TNode::from_t_node_number(self.change_float32_to_tagged(val)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: WasmFloat32ToNumberDescriptorParameterIndices) -> TNode<Float32T> {
        CodeAssembler::unchecked_parameter::<Float32T>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { WasmBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for WasmFloat32ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat32ToNumberAssembler) { WasmFloat32ToNumberAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn WasmFloat64ToNumber(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmFloat64ToNumberAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmFloat64ToNumber".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            126,
        );
        assembler.emit_builtin_prolog(builtin::WasmFloat64ToNumber);
        assembler.generate_wasm_float64_to_number_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToNumberAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmFloat64ToNumberAssembler, base: WasmBuiltinsAssembler);

impl WasmFloat64ToNumberAssembler {
    pub unsafe fn generate_wasm_float64_to_number_impl(&self) {
        let val = self.unchecked_parameter(WasmFloat64ToTaggedDescriptorParameterIndices::Value);
        self.return_(TNode::from_t_node_number(self.change_float64_to_tagged(val)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: WasmFloat64ToTaggedDescriptorParameterIndices) -> TNode<Float64T> {
        CodeAssembler::unchecked_parameter::<Float64T>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { WasmBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for WasmFloat64ToNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat64ToNumberAssembler) { WasmFloat64ToNumberAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn WasmFloat64ToString(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmFloat64ToStringAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmFloat64ToString".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            131,
        );
        assembler.emit_builtin_prolog(builtin::WasmFloat64ToString);
        assembler.generate_wasm_float64_to_string_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFloat64ToStringAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmFloat64ToStringAssembler, base: WasmBuiltinsAssembler);

impl WasmFloat64ToStringAssembler {
    pub unsafe fn generate_wasm_float64_to_string_impl(&self) {
        let val = self.unchecked_parameter(WasmFloat64ToTaggedDescriptorParameterIndices::Value);
        self.return_(TNode::from_t_node_string(self.float64_to_string(val)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: WasmFloat64ToTaggedDescriptorParameterIndices) -> TNode<Float64T> {
        CodeAssembler::unchecked_parameter::<Float64T>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { WasmBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for WasmFloat64ToStringAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFloat64ToStringAssembler) { WasmFloat64ToStringAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn JSToWasmLazyDeoptContinuation(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = JSToWasmLazyDeoptContinuationAssembler::construct(state));
        state.set_initial_debug_information(
            c"JSToWasmLazyDeoptContinuation".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            136,
        );
        assembler.emit_builtin_prolog(builtin::JSToWasmLazyDeoptContinuation);
        assembler.generate_js_to_wasm_lazy_deopt_continuation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmLazyDeoptContinuationAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(JSToWasmLazyDeoptContinuationAssembler, base: WasmBuiltinsAssembler);

impl JSToWasmLazyDeoptContinuationAssembler {
    pub unsafe fn generate_js_to_wasm_lazy_deopt_continuation_impl(&self) {
        // Return the argument.
        let value = self.parameter(
            SingleParameterOnStackDescriptorParameterIndices::Argument,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1031_VALUE.p() }),
        );
        self.return_(value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { WasmBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: SingleParameterOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }
}

impl rt::Destroy for JSToWasmLazyDeoptContinuationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSToWasmLazyDeoptContinuationAssembler) {
        JSToWasmLazyDeoptContinuationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperCSA(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmToJsWrapperCSAAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmToJsWrapperCSA".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            142,
        );
        assembler.emit_builtin_prolog(builtin::WasmToJsWrapperCSA);
        assembler.generate_wasm_to_js_wrapper_csa_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsWrapperCSAAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmToJsWrapperCSAAssembler, base: WasmBuiltinsAssembler);

impl WasmToJsWrapperCSAAssembler {
    pub unsafe fn generate_wasm_to_js_wrapper_csa_impl(&self) {
        let result = self
            .base_torque_generated_exported_macros_assembler
            .WasmToJSWrapper(self.unchecked_parameter(WasmToJSWrapperDescriptorParameterIndices::WasmImportData));
        self.pop_and_return_with_value2(
            result.pop_count.to_node_ptr(),
            result.result0.to_node_ptr(),
            result.result1.to_node_ptr(),
            result.result2.to_node_ptr(),
            result.result3.to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: WasmToJSWrapperDescriptorParameterIndices,
    ) -> TNode<WasmImportData> {
        CodeAssembler::unchecked_parameter::<WasmImportData>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { WasmBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for WasmToJsWrapperCSAAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmToJsWrapperCSAAssembler) { WasmToJsWrapperCSAAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn WasmToJsWrapperInvalidSig(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmToJsWrapperInvalidSigAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmToJsWrapperInvalidSig".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            149,
        );
        assembler.emit_builtin_prolog(builtin::WasmToJsWrapperInvalidSig);
        assembler.generate_wasm_to_js_wrapper_invalid_sig_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmToJsWrapperInvalidSigAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmToJsWrapperInvalidSigAssembler, base: WasmBuiltinsAssembler);

impl WasmToJsWrapperInvalidSigAssembler {
    pub unsafe fn generate_wasm_to_js_wrapper_invalid_sig_impl(&self) {
        let data = self.unchecked_parameter(WasmToJSWrapperDescriptorParameterIndices::WasmImportData);
        let context = self.load_object_field_as::<Context, MachineTypeOf_2<Context>>(
            TNode::<HeapObject>::from_t_node_wasm_import_data(data),
            offset_of!(WasmImportData, native_context) as i32,
        );
        self.call_runtime::<Object>(FunctionId::WasmThrowJSTypeError, TNode::from_t_node_context(context));
        self.unreachable();
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: WasmToJSWrapperDescriptorParameterIndices,
    ) -> TNode<WasmImportData> {
        CodeAssembler::unchecked_parameter::<WasmImportData>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { WasmBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for WasmToJsWrapperInvalidSigAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmToJsWrapperInvalidSigAssembler) {
        WasmToJsWrapperInvalidSigAssembler::destroy(&*this)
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
        let state = Ptr::new(state);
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
        state.set_initial_debug_information(
            c"WasmConstructorWrapper".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            182,
        );
        assembler.emit_builtin_prolog(builtin::WasmConstructorWrapper);
        assembler.generate_wasm_constructor_wrapper_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmConstructorWrapperAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmConstructorWrapperAssembler, base: WasmBuiltinsAssembler);

impl WasmConstructorWrapperAssembler {
    pub unsafe fn generate_wasm_constructor_wrapper_impl(&self) {
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSActualArgumentsCount);
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1913_VALUE.p() }),
        );
        let target = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, GENERATE_WASM_CONSTRUCTOR_WRAPPER_IMPL_SLOT),
            Object,
            JSFunction
        );
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_595_VALUE.p() }),
        );
        rt::object!(
            non_construct_call =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            create_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_undefined(
                new_target,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_133_VALUE.p() }),
            )),
            non_construct_call,
            GotoHint::None,
        );
        // When called as a constructor, we have to make sure we're returning a
        // JSReceiver.
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let mut result = self.call_builtin_with_4_args::<Object, JSFunction, Int32T, Int32T, ReadOnly<Undefined>>(
            builtin::CallFunctionForwardVarargs,
            TNode::from_t_node_context(context),
            target,
            self.int32_constant(1),
            self.int32_constant(0),
            self.undefined_constant(),
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(result))),
            create_object,
            GotoHint::Fallthrough,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_js_receiver(cast!(self, result, Object, HeapObject))),
            create_object,
            GotoHint::Fallthrough,
        );
        args.pop_and_return(cast!(self, result, Object, JSAny));
        self.bind(create_object);
        let this_constructor = self.parameter::<JSFunction>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1896_VALUE.p() }),
        );
        result = self.call_builtin_with_2_args::<Object, JSFunction, Object>(
            builtin::FastNewObject,
            TNode::from_t_node_context(context),
            this_constructor,
            new_target,
        );
        args.pop_and_return(cast!(self, result, Object, JSAny));
        self.bind(non_construct_call);
        self.tail_call_builtin_with_2_args::<JSFunction, Int32T>(
            builtin::CallFunction_ReceiverIsNullOrUndefined,
            TNode::from_t_node_context(context),
            target,
            argc,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }
}

pub const GENERATE_WASM_CONSTRUCTOR_WRAPPER_IMPL_SLOT: i32 = CONSTRUCTOR_FUNCTION_CONTEXT_SLOT;

impl WasmConstructorWrapperAssembler {
    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_34,
        loc: SourceLocation,
    ) -> TNode<T> {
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
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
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
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WasmBuiltinsAssembler::construct(self, state);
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
    unsafe fn destroy(this: *mut WasmConstructorWrapperAssembler) { WasmConstructorWrapperAssembler::destroy(&*this) }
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
        let state = Ptr::new(state);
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
        state.set_initial_debug_information(
            c"WasmMethodWrapper".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            238,
        );
        assembler.emit_builtin_prolog(builtin::WasmMethodWrapper);
        assembler.generate_wasm_method_wrapper_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmMethodWrapperAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmMethodWrapperAssembler, base: WasmBuiltinsAssembler);

impl WasmMethodWrapperAssembler {
    pub unsafe fn generate_wasm_method_wrapper_impl(&self) {
        let argc = self
            .unchecked_parameter(BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125::JSActualArgumentsCount);
        rt::local!(args = CodeStubArguments::construct_int32_t(self.base.base.p(), argc));
        let context = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_125::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_383_VALUE.p() }),
        );
        let target = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, GENERATE_WASM_METHOD_WRAPPER_IMPL_SLOT),
            Object,
            JSFunction
        );
        let start_index = self.int32_constant(0);
        let receiver = TNode::<Object>::from_t_node_js_any(args.get_receiver());
        // We push the receiver twice: once into the usual receiver slot, where
        // the Wasm function callee ignores it; once more as the first parameter.
        let already_on_stack = self.int32_constant(2);
        let result = self.call_builtin_with_5_args::<Object, JSFunction, Int32T, Int32T, Object, Object>(
            builtin::CallFunctionForwardVarargs,
            TNode::from_t_node_context(context),
            target,
            already_on_stack,
            start_index,
            receiver,
            receiver,
        );
        args.pop_and_return(cast!(self, result, Object, JSAny));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }
}

pub const GENERATE_WASM_METHOD_WRAPPER_IMPL_SLOT: i32 = METHOD_WRAPPER_CONTEXT_SLOT;

impl WasmMethodWrapperAssembler {
    #[inline]
    pub unsafe fn parameter(
        &self,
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
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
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
        CodeAssembler::unchecked_parameter::<Int32T>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WasmBuiltinsAssembler::construct(self, state);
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
    unsafe fn destroy(this: *mut WasmMethodWrapperAssembler) { WasmMethodWrapperAssembler::destroy(&*this) }
}

impl WasmBuiltinsAssembler {
    pub unsafe fn in_shared_space(&self, object: TNode<HeapObject>) -> TNode<BoolT> {
        let address = self.bitcast_tagged_to_word(TNode::from_t_node_heap_object(object));
        self.is_page_flag_set(address, MemoryChunk::IN_SHARED_HEAP.to_mask_type() as i32)
    }

    pub unsafe fn load_wasm_ref_from_slot(&self, object: TNode<Object>, offset: TNode<IntPtrT>) -> TNode<Object> {
        let untagged_offset = self.int_ptr_sub(offset, self.int_ptr_constant(HEAP_OBJECT_TAG as isize));
        cast!(self, self.load_from_object(MachineType::AnyTagged(), object, untagged_offset), Object)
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
        let state = Ptr::new(state);
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
        rt::object!(assembler = WasmGetOwnPropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmGetOwnProperty".p(),
            c"../../src/builtins/builtins-wasm-gen.cc".p(),
            279,
        );
        assembler.emit_builtin_prolog(builtin::WasmGetOwnProperty);
        assembler.generate_wasm_get_own_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGetOwnPropertyAssembler {
    pub base: WasmBuiltinsAssembler,
}

rt::derives!(WasmGetOwnPropertyAssembler, base: WasmBuiltinsAssembler);

impl WasmGetOwnPropertyAssembler {
    pub unsafe fn generate_wasm_get_own_property_impl(&self) {
        let object = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_54::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_833_VALUE.p() }),
        );
        let symbol = self.parameter::<Symbol>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_54::Symbol,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_171_VALUE.p() }),
        );
        rt::object!(
            return_undefined =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            return_undefined,
            GotoHint::None,
        );
        let heap_object = cast!(self, object, Object, HeapObject);
        let map = self.load_map(heap_object);
        let instance_type = TNode::<Int32T>::from_t_node_uint16_t(self.load_map_instance_type(map));
        self.goto_if_not(
            TNode::from_t_node(self.is_js_receiver_instance_type(instance_type)),
            return_undefined,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_special_receiver_instance_type(instance_type)),
            return_undefined,
            GotoHint::None,
        );
        let js_object = cast!(self, heap_object, HeapObject, JSObject);
        {
            rt::object!(
                TypedCodeAssemblerVariable<HeapObject>,
                var_meta_storage = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Uint32T>,
                var_details = TypedCodeAssemblerVariable::<Uint32T>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                if_found_fast =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_found_dict =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                got_value =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.try_lookup_property_in_simple_object(
                js_object,
                map,
                TNode::from_t_node_symbol(symbol),
                if_found_fast,
                if_found_dict,
                var_meta_storage,
                var_entry,
                return_undefined,
                return_undefined,
            );
            self.bind(if_found_fast);
            let descriptors = cast!(self, var_meta_storage.value(), HeapObject, DescriptorArray);
            self.load_property_from_fast_object(
                TNode::from_t_node_js_object(js_object),
                map,
                descriptors,
                var_entry.value(),
                var_details,
                var_value,
            );
            self.goto(got_value);
            self.bind(if_found_dict);
            let dictionary = cast!(self, var_meta_storage.value(), HeapObject, NameDictionary);
            self.load_property_from_dictionary_name_dictionary(dictionary, var_entry.value(), var_details, var_value);
            self.goto(got_value);
            self.bind(got_value);
            let kind = self
                .decode_word32::<{ BIT_FIELD_SHIFT_0 }, { <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND }>(
                    TNode::from_t_node_uint32_t(var_details.value()),
                );
            let data = PropertyKind::Data as i32;
            self.goto_if_not(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint32_t(kind),
                    TNode::from_t_node_int32_t(self.int32_constant(data)),
                )),
                return_undefined,
                GotoHint::None,
            );
            self.goto_if_lazy_closure(
                cast!(self, var_value.value(), Object, JSAnyOrSharedFunctionInfo),
                return_undefined,
            );
            self.return_(var_value.value());
        }
        self.bind(return_undefined);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_54,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Wasm uses private symbols (e.g. wasm_exception_tag_symbol) to stamp certain
        // objects. This builtin checks for presence of such symbols; it is a
        // specialization of "GetOwnProperty" behavior: if the object is not a plain
        // JS object or the property is not an own data property, return undefined.
        // To allow compilers to assume no side effects from this builtin, it's
        // particularly important to not invoke any getters.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WasmBuiltinsAssembler::construct(self, state);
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
    unsafe fn destroy(this: *mut WasmGetOwnPropertyAssembler) { WasmGetOwnPropertyAssembler::destroy(&*this) }
}
