// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-internal-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_10, function_3, function_35};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::Flags;
use crate::src::baseline::baseline::emit_return_baseline;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21,
};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1013_VALUE, SOURCE_LOCATION_IMPL_1034_VALUE, SOURCE_LOCATION_IMPL_1042_VALUE,
    SOURCE_LOCATION_IMPL_1043_VALUE, SOURCE_LOCATION_IMPL_1044_VALUE, SOURCE_LOCATION_IMPL_1049_VALUE,
    SOURCE_LOCATION_IMPL_1084_VALUE, SOURCE_LOCATION_IMPL_1147_VALUE, SOURCE_LOCATION_IMPL_1177_VALUE,
    SOURCE_LOCATION_IMPL_120_VALUE, SOURCE_LOCATION_IMPL_1213_VALUE, SOURCE_LOCATION_IMPL_1270_VALUE,
    SOURCE_LOCATION_IMPL_1272_VALUE, SOURCE_LOCATION_IMPL_1289_VALUE, SOURCE_LOCATION_IMPL_1314_VALUE,
    SOURCE_LOCATION_IMPL_134_VALUE, SOURCE_LOCATION_IMPL_1357_VALUE, SOURCE_LOCATION_IMPL_1362_VALUE,
    SOURCE_LOCATION_IMPL_1381_VALUE, SOURCE_LOCATION_IMPL_1394_VALUE, SOURCE_LOCATION_IMPL_1431_VALUE,
    SOURCE_LOCATION_IMPL_1451_VALUE, SOURCE_LOCATION_IMPL_1479_VALUE, SOURCE_LOCATION_IMPL_1482_VALUE,
    SOURCE_LOCATION_IMPL_1488_VALUE, SOURCE_LOCATION_IMPL_150_VALUE, SOURCE_LOCATION_IMPL_1511_VALUE,
    SOURCE_LOCATION_IMPL_1523_VALUE, SOURCE_LOCATION_IMPL_1605_VALUE, SOURCE_LOCATION_IMPL_1618_VALUE,
    SOURCE_LOCATION_IMPL_162_VALUE, SOURCE_LOCATION_IMPL_1636_VALUE, SOURCE_LOCATION_IMPL_1643_VALUE,
    SOURCE_LOCATION_IMPL_1655_VALUE, SOURCE_LOCATION_IMPL_1675_VALUE, SOURCE_LOCATION_IMPL_1752_VALUE,
    SOURCE_LOCATION_IMPL_1763_VALUE, SOURCE_LOCATION_IMPL_1771_VALUE, SOURCE_LOCATION_IMPL_1775_VALUE,
    SOURCE_LOCATION_IMPL_1786_VALUE, SOURCE_LOCATION_IMPL_178_VALUE, SOURCE_LOCATION_IMPL_1821_VALUE,
    SOURCE_LOCATION_IMPL_1824_VALUE, SOURCE_LOCATION_IMPL_1845_VALUE, SOURCE_LOCATION_IMPL_1906_VALUE,
    SOURCE_LOCATION_IMPL_1942_VALUE, SOURCE_LOCATION_IMPL_1996_VALUE, SOURCE_LOCATION_IMPL_2086_VALUE,
    SOURCE_LOCATION_IMPL_2105_VALUE, SOURCE_LOCATION_IMPL_251_VALUE, SOURCE_LOCATION_IMPL_254_VALUE,
    SOURCE_LOCATION_IMPL_275_VALUE, SOURCE_LOCATION_IMPL_289_VALUE, SOURCE_LOCATION_IMPL_32_VALUE,
    SOURCE_LOCATION_IMPL_350_VALUE, SOURCE_LOCATION_IMPL_487_VALUE, SOURCE_LOCATION_IMPL_523_VALUE,
    SOURCE_LOCATION_IMPL_525_VALUE, SOURCE_LOCATION_IMPL_534_VALUE, SOURCE_LOCATION_IMPL_546_VALUE,
    SOURCE_LOCATION_IMPL_549_VALUE, SOURCE_LOCATION_IMPL_593_VALUE, SOURCE_LOCATION_IMPL_608_VALUE,
    SOURCE_LOCATION_IMPL_614_VALUE, SOURCE_LOCATION_IMPL_626_VALUE, SOURCE_LOCATION_IMPL_640_VALUE,
    SOURCE_LOCATION_IMPL_661_VALUE, SOURCE_LOCATION_IMPL_746_VALUE, SOURCE_LOCATION_IMPL_824_VALUE,
    SOURCE_LOCATION_IMPL_850_VALUE, SOURCE_LOCATION_IMPL_853_VALUE, SOURCE_LOCATION_IMPL_992_VALUE,
    SOURCE_LOCATION_IMPL_998_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_NAME,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, HasPropertyLookupMode,
    IndexAdvanceMode, LookupMode, SameValueMode, SlackTrackingMode, extract_fixed_array_flag,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AbortDescriptorParameterIndices, AllocateDescriptorParameterIndices,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices, ArrayIncludesHoleyDoublesDescriptorParameterIndices_17,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_21, ArrayIncludesHoleyDoublesDescriptorParameterIndices_29,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_39, ArrayIncludesHoleyDoublesDescriptorParameterIndices_40,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_41, ArrayIncludesHoleyDoublesDescriptorParameterIndices_49,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_60, ArrayIncludesHoleyDoublesDescriptorParameterIndices_69,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_8, CompareNoContextDescriptorParameterIndices,
    CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices,
    CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices,
    CppBuiltinAdaptorDescriptorParameterIndices, FindNonDefaultConstructorOrConstructDescriptorParameterIndices,
    ForInPrepareDescriptorParameterIndices, GetPropertyDescriptorParameterIndices,
    GrowArrayElementsDescriptorParameterIndices, NewHeapNumberDescriptorParameterIndices,
    TrustedPointerWriteBarrierDescriptorParameterIndices, WasmAllocateSharedDescriptorParameterIndices,
    WriteBarrierDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, JSDispatchHandleT, MachineTypeOf, MachineTypeOfExternalReference,
    MachineTypeOfHeapObject, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode,
    TNodeFixedArrayBase, Uint16T, Uint8T, Word32T, WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    AllocationAlignment, ArgvMode, BranchHint, GotoHint, IsolateMarkingFlag, LANGUAGE_MODE_SIZE, LanguageMode,
    PropertiesEnumerationMode, SYSTEM_POINTER_SIZE_LOG2, SaveFPRegsMode, TAGGED_SIZE_LOG2, js_parameter_count,
    kDontAdaptArgumentsSentinel, kJSArgcReceiverSlots,
};
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    MessageWithSourceLocation, TypedCodeAssemblerVariable, cast, cast_2,
};
use crate::src::copies::base::flags::bitor;
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BITS_PER_CELL_LOG2, BasicSlotSet, CELLS_PER_BUCKET, NUM_BUCKETS_SIZE,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::keyed_store_generic::KeyedStoreGenericGenerator;
use crate::src::maglev::maglev_node_type::{NodeType, node_type};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements::ElementsAccessor;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{Hole, TheHole};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, OnNonExistent, WriteBarrierMode};
use crate::src::objects::oddball::Oddball;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::{ForInEnumeratorHolder, Tuple2};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, Union, Union4};
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::roots::roots::RootIndex, src::roots::roots::RootsTable};

impl Generate {
    // -----------------------------------------------------------------------------
    // TurboFan support builtins.

    pub unsafe fn CopyFastSmiOrObjectElements(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // -----------------------------------------------------------------------------
        // TurboFan support builtins.

        rt::object!(assembler = CopyFastSmiOrObjectElementsAssembler::construct(state));
        state.set_initial_debug_information(
            c"CopyFastSmiOrObjectElements".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            38,
        );
        assembler.emit_builtin_prolog(builtin::CopyFastSmiOrObjectElements);
        assembler.generate_copy_fast_smi_or_object_elements_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElementsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(CopyFastSmiOrObjectElementsAssembler, base: CodeStubAssembler);

impl CopyFastSmiOrObjectElementsAssembler {
    pub unsafe fn generate_copy_fast_smi_or_object_elements_impl(&self) {
        let js_object = self.parameter(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_69::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() }),
        );
        // Load the {object}s elements.
        let source = cast!(
            self,
            self.load_object_field(TNode::from_t_node_js_object(js_object), offset_of!(JSObject, elements) as i32),
            Object,
            FixedArrayBase
        );
        let target = self.clone_fixed_array(source, Flags::from_flag(extract_fixed_array_flag::FIXED_ARRAYS));
        self.store_object_field_object(
            TNode::from_t_node_js_object(js_object),
            offset_of!(JSObject, elements) as i32,
            TNode::from_t_node_fixed_array_base(target),
        );
        self.return_(TNode::from_t_node_fixed_array_base(target));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // -----------------------------------------------------------------------------
        // TurboFan support builtins.
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_69,
        loc: SourceLocation,
    ) -> TNode<JSObject> {
        // -----------------------------------------------------------------------------
        // TurboFan support builtins.

        CodeAssembler::parameter::<JSObject>(self, index as i32, loc)
    }
}

impl rt::Destroy for CopyFastSmiOrObjectElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyFastSmiOrObjectElementsAssembler) {
        CopyFastSmiOrObjectElementsAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn GrowFastDoubleElements(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GrowFastDoubleElementsAssembler::construct(state));
        state.set_initial_debug_information(
            c"GrowFastDoubleElements".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            50,
        );
        assembler.emit_builtin_prolog(builtin::GrowFastDoubleElements);
        assembler.generate_grow_fast_double_elements_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastDoubleElementsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GrowFastDoubleElementsAssembler, base: CodeStubAssembler);

impl GrowFastDoubleElementsAssembler {
    pub unsafe fn generate_grow_fast_double_elements_impl(&self) {
        let object = self.parameter::<JSObject>(
            GrowArrayElementsDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_640_VALUE.p() }),
        );
        let key = self.parameter::<Smi>(
            GrowArrayElementsDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1289_VALUE.p() }),
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut elements = self.load_elements(object);
        elements = self.try_grow_elements_capacity(
            TNode::from_t_node_js_object(object),
            elements,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            self.smi_untag(key),
            runtime,
        );
        self.return_(TNode::from_t_node_fixed_array_base(elements));
        self.bind(runtime);
        self.tail_call_runtime_with_2_args_2::<JSObject, Smi>(
            FunctionId::GrowArrayElements,
            TNode::from_t_node_smi(self.no_context_constant()),
            object,
            key,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: GrowArrayElementsDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for GrowFastDoubleElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowFastDoubleElementsAssembler) { GrowFastDoubleElementsAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn GrowFastSmiOrObjectElements(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = GrowFastSmiOrObjectElementsAssembler::construct(state));
        state.set_initial_debug_information(
            c"GrowFastSmiOrObjectElements".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            65,
        );
        assembler.emit_builtin_prolog(builtin::GrowFastSmiOrObjectElements);
        assembler.generate_grow_fast_smi_or_object_elements_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastSmiOrObjectElementsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GrowFastSmiOrObjectElementsAssembler, base: CodeStubAssembler);

impl GrowFastSmiOrObjectElementsAssembler {
    pub unsafe fn generate_grow_fast_smi_or_object_elements_impl(&self) {
        let object = self.parameter::<JSObject>(
            GrowArrayElementsDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1013_VALUE.p() }),
        );
        let key = self.parameter::<Smi>(
            GrowArrayElementsDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_608_VALUE.p() }),
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut elements = self.load_elements(object);
        elements = self.try_grow_elements_capacity(
            TNode::from_t_node_js_object(object),
            elements,
            ElementsKind::PACKED_ELEMENTS,
            self.smi_untag(key),
            runtime,
        );
        self.return_(TNode::from_t_node_fixed_array_base(elements));
        self.bind(runtime);
        self.tail_call_runtime_with_2_args_2::<JSObject, Smi>(
            FunctionId::GrowArrayElements,
            TNode::from_t_node_smi(self.no_context_constant()),
            object,
            key,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: GrowArrayElementsDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for GrowFastSmiOrObjectElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowFastSmiOrObjectElementsAssembler) {
        GrowFastSmiOrObjectElementsAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ReturnReceiver(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ReturnReceiverAssembler::construct(state));
        state.set_initial_debug_information(
            c"ReturnReceiver".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            80,
        );
        assembler.emit_builtin_prolog(builtin::ReturnReceiver);
        assembler.generate_return_receiver_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnReceiverAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ReturnReceiverAssembler, base: CodeStubAssembler);

impl ReturnReceiverAssembler {
    pub unsafe fn generate_return_receiver_impl(&self) {
        let receiver = self.parameter(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1362_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_any(receiver));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::parameter::<JSAny>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for ReturnReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnReceiverAssembler) { ReturnReceiverAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn DebugBreakTrampoline(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DebugBreakTrampolineAssembler::construct(state));
        state.set_initial_debug_information(
            c"DebugBreakTrampoline".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            85,
        );
        assembler.emit_builtin_prolog(builtin::DebugBreakTrampoline);
        assembler.generate_debug_break_trampoline_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(DebugBreakTrampolineAssembler, base: CodeStubAssembler);

impl DebugBreakTrampolineAssembler {
    pub unsafe fn generate_debug_break_trampoline_impl(&self) {
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_549_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_134_VALUE.p() }),
        );
        let arg_count = self.unchecked_parameter::<Int32T>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSActualArgumentsCount,
        );
        let dispatch_handle = self.unchecked_parameter::<JSDispatchHandleT>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSDispatchHandle,
        );
        let expected_parameter_count = self.dynamic_js_parameter_count();
        let function = self.parameter::<JSFunction>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1636_VALUE.p() }),
        );
        // Check break-at-entry flag on the debug info.
        let f = self.external_constant(ExternalReference::debug_break_at_entry_function());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        let shared = cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_js_function(function),
                offset_of!(JSFunction, shared_function_info) as i32
            ),
            Object,
            SharedFunctionInfo
        );
        let result = cast!(
            self,
            self.call_c_function_with_2_cargs::<ExternalReference, SharedFunctionInfo>(
                f.to_node_ptr(),
                optional_3::from_value(MachineType::AnyTagged()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr
                ),
                make_pair::<MachineType, Ptr<TNode<SharedFunctionInfo>>, _, _, MachineType, TNode<SharedFunctionInfo>>(
                    MachineType::TaggedPointer(),
                    shared
                )
            ),
            Object
        );
        let code = self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
            self.tagged_is_smi(TNode::from_t_node_object(result)),
            Ptr::to(
                &mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || self
                    .call_runtime_with_arg_2::<Object, JSFunction>(
                        FunctionId::DebugBreakAtEntry,
                        TNode::from_t_node_context(context),
                        function
                    )))
                .0,
            ),
            Ptr::to(&mut rt::scoped::<function_3<TNode<Object>>>(rt::function!(move || result)).0),
            BranchHint::None,
        );
        self.tail_call_js_code_code(
            self.trusted_cast::<Code, Object>(
                code,
                c"used in a call which will be checked via dispatch table".p(),
                Ptr::new(rt::EMPTY.as_ptr()),
            ),
            context,
            function,
            new_target,
            arg_count,
            dispatch_handle,
            expected_parameter_count,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for DebugBreakTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakTrampolineAssembler) { DebugBreakTrampolineAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierCodeStubAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(WriteBarrierCodeStubAssembler, base: CodeStubAssembler);

impl WriteBarrierCodeStubAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn is_marking(&self) -> TNode<BoolT> {
        let is_marking_addr = self.external_constant(ExternalReference::heap_is_marking_flag_address(self.isolate()));
        self.word32_not_equal(
            TNode::from_t_node_uint8_t(self.load::<Uint8T, MachineTypeOf<Uint8T>>(is_marking_addr.to_node_ptr())),
            TNode::from_t_node_int32_t(self.int32_constant(0)),
        )
    }

    #[inline]
    pub unsafe fn is_minor_marking(&self) -> TNode<BoolT> {
        let is_marking_addr = self.external_constant(ExternalReference::heap_is_marking_flag_address(self.isolate()));
        self.word32_not_equal(
            TNode::from_t_node_int32_t(self.word32_and(
                TNode::from_t_node_uint8_t(self.load::<Uint8T, MachineTypeOf<Uint8T>>(is_marking_addr.to_node_ptr())),
                self.int32_constant(IsolateMarkingFlag::LocalMinorMarking as i32),
            )),
            TNode::from_t_node_int32_t(self.int32_constant(0)),
        )
    }

    #[inline]
    pub unsafe fn is_shared_space_isolate(&self) -> TNode<BoolT> {
        let is_shared_space_isolate_addr =
            self.external_constant(ExternalReference::is_shared_space_isolate_flag_address(self.isolate()));
        self.word32_not_equal(
            TNode::from_t_node_uint8_t(
                self.load::<Uint8T, MachineTypeOf<Uint8T>>(is_shared_space_isolate_addr.to_node_ptr()),
            ),
            TNode::from_t_node_int32_t(self.int32_constant(0)),
        )
    }

    #[inline]
    pub unsafe fn uses_shared_heap(&self) -> TNode<BoolT> {
        let uses_shared_heap_addr = self.isolate_field(IsolateFieldId::UsesSharedHeapFlag);
        self.word32_not_equal(
            TNode::from_t_node_uint8_t(self.load::<Uint8T, MachineTypeOf<Uint8T>>(uses_shared_heap_addr.to_node_ptr())),
            TNode::from_t_node_int32_t(self.int32_constant(0)),
        )
    }

    #[inline]
    pub unsafe fn is_unmarked(&self, object: TNode<IntPtrT>) -> TNode<BoolT> {
        let mut cell = TNode::<IntPtrT>::new();
        let mut mask = TNode::<IntPtrT>::new();
        self.get_mark_bit(object, cell.p(), mask.p());
        // Marked only requires checking a single bit here.
        self.word_equal(
            TNode::from_t_node_int_ptr_t(
                self.word_and(self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(cell.to_node_ptr()), mask),
            ),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
        )
    }

    #[inline]
    pub unsafe fn insert_into_remembered_set(
        &self,
        object: TNode<IntPtrT>,
        slot: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
    ) {
        rt::object!(
            slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let chunk = self.memory_chunk_from_address(object);
        let page = self.base_page_from_memory_chunk(chunk);
        // Load address of SlotSet
        let slot_set = self.load_slot_set(page, slow_path);
        let slot_offset = self.int_ptr_sub(slot, chunk);
        let num_buckets_address = self.int_ptr_sub(slot_set, self.int_ptr_constant(NUM_BUCKETS_SIZE as isize));
        let num_buckets = self.unchecked_cast::<IntPtrT>(self.load_machine_type_with_offset(
            MachineType::Pointer(),
            num_buckets_address.to_node_ptr(),
            self.int_ptr_constant(0).to_node_ptr(),
        ));
        // Load bucket
        let bucket = self.load_bucket(slot_set, TNode::from_t_node_int_ptr_t(slot_offset), num_buckets, slow_path);
        // Update cell
        self.set_bit_in_cell(bucket, TNode::from_t_node_int_ptr_t(slot_offset));
        self.goto(next);
        self.bind(slow_path);
        let function = self.external_constant(ExternalReference::insert_remembered_set_function());
        self.call_c_function_with_caller_saved_registers_machine_type_node(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, page),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(
                MachineTypeOf::<IntPtrT>::VALUE,
                slot_offset,
            ),
        );
        self.goto(next);
        self.bind(next);
    }

    #[inline]
    pub unsafe fn load_slot_set(&self, page: TNode<IntPtrT>, slow_path: Ptr<CodeAssemblerLabel>) -> TNode<IntPtrT> {
        let slot_set = self.unchecked_cast::<IntPtrT>(self.load_machine_type_with_offset(
            MachineType::Pointer(),
            page.to_node_ptr(),
            self.int_ptr_constant(MutablePage::slot_set_offset(RememberedSetType::OLD_TO_NEW)).to_node_ptr(),
        ));
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_int_ptr_t(slot_set),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            slow_path,
            GotoHint::None,
        );
        slot_set
    }

    #[inline]
    pub unsafe fn load_bucket(
        &self,
        slot_set: TNode<IntPtrT>,
        slot_offset: TNode<WordT>,
        num_buckets: TNode<IntPtrT>,
        slow_path: Ptr<CodeAssemblerLabel>,
    ) -> TNode<IntPtrT> {
        let bucket_index =
            self.word_shr_word_t_i32(slot_offset, BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 + TAGGED_SIZE_LOG2);
        self.fast_check(self.int_ptr_less_than(bucket_index, TNode::from_t_node_int_ptr_t(num_buckets)));
        let bucket = self.unchecked_cast::<IntPtrT>(self.load_machine_type_with_offset(
            MachineType::Pointer(),
            slot_set.to_node_ptr(),
            self.word_shl_word_t_i32(bucket_index, SYSTEM_POINTER_SIZE_LOG2).to_node_ptr(),
        ));
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_int_ptr_t(bucket),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            slow_path,
            GotoHint::None,
        );
        bucket
    }

    #[inline]
    pub unsafe fn set_bit_in_cell(&self, bucket: TNode<IntPtrT>, slot_offset: TNode<WordT>) {
        // Load cell value
        let cell_offset = self.word_and_word_t(
            self.word_shr_word_t_i32(
                slot_offset,
                BITS_PER_CELL_LOG2 + TAGGED_SIZE_LOG2 - BasicSlotSet::<4>::CELL_SIZE_BYTES_LOG2,
            ),
            TNode::from_t_node_int_ptr_t(
                self.int_ptr_constant(((CELLS_PER_BUCKET - 1) << BasicSlotSet::<4>::CELL_SIZE_BYTES_LOG2) as isize),
            ),
        );
        let cell_address = self.unchecked_cast_t_node::<IntPtrT, WordT>(
            self.int_ptr_add_word_t(TNode::from_t_node_int_ptr_t(bucket), cell_offset),
        );
        let old_cell_value = self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(
            self.load::<Int32T, MachineTypeOf<Int32T>>(cell_address.to_node_ptr()),
        ));
        // Calculate new cell value
        let bit_index = self.word_and_word_t(
            self.word_shr_word_t_i32(slot_offset, TAGGED_SIZE_LOG2),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant((BITS_PER_CELL - 1) as isize)),
        );
        let new_cell_value = self.unchecked_cast_t_node::<IntPtrT, IntPtrT>(self.word_or(
            old_cell_value,
            self.word_shl(self.int_ptr_constant(1), TNode::<IntegralT>::from_t_node_word_t(bit_index)),
        ));
        // Update cell value
        self.store_no_write_barrier(
            MachineRepresentation::Word32,
            cell_address.to_node_ptr(),
            self.truncate_int_ptr_to_int32(new_cell_value).to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn write_barrier(&self, fp_mode: SaveFPRegsMode) {
        rt::object!(
            marking_is_on =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            marking_is_off =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let slot = self.unchecked_parameter::<IntPtrT>(WriteBarrierDescriptorParameterIndices::SlotAddress as i32);
        self.branch_integral_t(TNode::from_t_node(self.is_marking()), marking_is_on, marking_is_off, BranchHint::None);
        self.bind(marking_is_off);
        self.generational_or_shared_barrier_slow(slot, next, fp_mode);
        self.bind(marking_is_on);
        self.write_barrier_during_marking(slot, next, fp_mode);
        self.bind(next);
    }

    #[inline]
    pub unsafe fn trusted_pointer_write_barrier(&self, fp_mode: SaveFPRegsMode) {
        // For this barrier, the slot contains an index into a pointer table and not
        // directly a pointer to a HeapObject. Further, the slot address is tagged
        // with the indirect pointer tag of the slot, so it cannot directly be
        // dereferenced but needs to be decoded first.
        let slot = self
            .unchecked_parameter::<IntPtrT>(TrustedPointerWriteBarrierDescriptorParameterIndices::SlotAddress as i32);
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(TrustedPointerWriteBarrierDescriptorParameterIndices::Object as i32),
        );
        let tag = self.unchecked_parameter::<IntPtrT>(
            TrustedPointerWriteBarrierDescriptorParameterIndices::TrustedPointerTag as i32,
        );
        let function =
            self.external_constant(ExternalReference::write_barrier_trusted_pointer_marking_from_code_function());
        self.call_c_function_with_caller_saved_registers_machine_type::<IntPtrT, IntPtrT, IntPtrT>(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineTypeOf::<IntPtrT>::VALUE,
                object,
            ),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineTypeOf::<IntPtrT>::VALUE,
                slot,
            ),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineTypeOf::<IntPtrT>::VALUE,
                tag,
            ),
        );
    }

    #[inline]
    pub unsafe fn generational_or_shared_barrier_slow(
        &self,
        slot: TNode<IntPtrT>,
        next: Ptr<CodeAssemblerLabel>,
        fp_mode: SaveFPRegsMode,
    ) {
        // When incremental marking is not on, the fast and out-of-line fast path of
        // the write barrier already checked whether we need to run the generational
        // or shared barrier slow path.
        rt::object!(
            generational_barrier =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            shared_barrier =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let value = self.bitcast_tagged_to_word(TNode::from_t_node_heap_object(
            self.load::<HeapObject, MachineTypeOfHeapObject>(slot.to_node_ptr()),
        ));
        self.in_young_generation(value, generational_barrier, shared_barrier);
        self.bind(generational_barrier);
        if !FlagValues::STICKY_MARK_BITS.to_value() {}
        self.generational_barrier_slow(slot, next, fp_mode);
        // TODO(333906585): With sticky-mark bits and without the shared barrier
        // support, we actually never jump here. Don't put it under the flag though,
        // since the assert below has been useful.
        self.bind(shared_barrier);
        self.shared_barrier_slow(slot, next, fp_mode);
    }

    #[inline]
    pub unsafe fn generational_barrier_slow(
        &self,
        slot: TNode<IntPtrT>,
        next: Ptr<CodeAssemblerLabel>,
        fp_mode: SaveFPRegsMode,
    ) {
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        self.insert_into_remembered_set(object, slot, fp_mode);
        self.goto(next);
    }

    #[inline]
    pub unsafe fn shared_barrier_slow(
        &self,
        slot: TNode<IntPtrT>,
        next: Ptr<CodeAssemblerLabel>,
        fp_mode: SaveFPRegsMode,
    ) {
        let function = self.external_constant(ExternalReference::shared_barrier_from_code_function());
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        self.call_c_function_with_caller_saved_registers_machine_type_node(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, object),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, slot),
        );
        self.goto(next);
    }

    #[inline]
    pub unsafe fn write_barrier_during_marking(
        &self,
        slot: TNode<IntPtrT>,
        next: Ptr<CodeAssemblerLabel>,
        fp_mode: SaveFPRegsMode,
    ) {
        // When incremental marking is on, we need to perform generational, shared
        // and incremental marking write barrier.
        rt::object!(
            incremental_barrier =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.generational_or_shared_barrier_during_marking(slot, incremental_barrier, fp_mode);
        self.bind(incremental_barrier);
        self.incremental_write_barrier(slot, fp_mode);
        self.goto(next);
    }

    #[inline]
    pub unsafe fn generational_or_shared_barrier_during_marking(
        &self,
        slot: TNode<IntPtrT>,
        next: Ptr<CodeAssemblerLabel>,
        fp_mode: SaveFPRegsMode,
    ) {
        rt::object!(
            generational_barrier_check =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            shared_barrier_check =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            shared_barrier_slow =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            generational_barrier_slow =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // During incremental marking we always reach this slow path, so we need to
        // check whether this is an old-to-new or old-to-shared reference.
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            // With sticky markbits we know everything will be old after the GC so no
            // need to check the age.
            self.in_young_generation_or_shared_heap(object, next, generational_barrier_check);
        } else {
            self.in_shared_heap(object, next, generational_barrier_check);
        }
        self.bind(generational_barrier_check);
        let value = self.bitcast_tagged_to_word(TNode::from_t_node_heap_object(
            self.load::<HeapObject, MachineTypeOfHeapObject>(slot.to_node_ptr()),
        ));
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            // With sticky markbits we know everything will be old after the GC so no
            // need to track old-to-new references.
            self.in_young_generation(value, generational_barrier_slow, shared_barrier_check);
            self.bind(generational_barrier_slow);
            self.generational_barrier_slow(slot, next, fp_mode);
            self.bind(shared_barrier_check);
        }
        self.in_shared_heap(value, shared_barrier_slow, next);
        self.bind(shared_barrier_slow);
        self.shared_barrier_slow(slot, next, fp_mode);
    }

    #[inline]
    pub unsafe fn in_young_generation(
        &self,
        object: TNode<IntPtrT>,
        true_label: Ptr<CodeAssemblerLabel>,
        false_label: Ptr<CodeAssemblerLabel>,
    ) {
        let object_is_young =
            self.is_page_flag_set(object, MemoryChunk::IS_IN_YOUNG_GENERATION_MASK.to_mask_type() as i32);
        self.branch_integral_t(TNode::from_t_node(object_is_young), true_label, false_label, BranchHint::None);
    }

    #[inline]
    pub unsafe fn in_young_generation_or_shared_heap(
        &self,
        object: TNode<IntPtrT>,
        true_label: Ptr<CodeAssemblerLabel>,
        false_label: Ptr<CodeAssemblerLabel>,
    ) {
        // DCHECK(!v8_flags.sticky_mark_bits);
        let object_is_young_or_shared = self.is_page_flag_set(
            object,
            bitor(MemoryChunk::IS_IN_YOUNG_GENERATION_MASK, MemoryChunk::IN_SHARED_HEAP).to_mask_type() as i32,
        );
        self.branch_integral_t(
            TNode::from_t_node(object_is_young_or_shared),
            true_label,
            false_label,
            BranchHint::None,
        );
    }

    #[inline]
    pub unsafe fn in_shared_heap(
        &self,
        object: TNode<IntPtrT>,
        true_label: Ptr<CodeAssemblerLabel>,
        false_label: Ptr<CodeAssemblerLabel>,
    ) {
        let object_is_shared = self.is_page_flag_set(object, MemoryChunk::IN_SHARED_HEAP.to_mask_type() as i32);
        self.branch_integral_t(TNode::from_t_node(object_is_shared), true_label, false_label, BranchHint::None);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_minor(
        &self,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            check_is_unmarked =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        if !FlagValues::STICKY_MARK_BITS.to_value() {
            // With sticky markbits, in_young_generation and is_unmarked below are
            // equivalent.
            self.in_young_generation(value, check_is_unmarked, next);
            self.bind(check_is_unmarked);
        }
        self.goto_if_not(TNode::from_t_node(self.is_unmarked(value)), next, GotoHint::None);
        let function = self.external_constant(ExternalReference::write_barrier_marking_from_code_function());
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        self.call_c_function_with_caller_saved_registers_machine_type_node(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, object),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, slot),
        );
        self.goto(next);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_major(
        &self,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            marking_cpp_slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.is_value_unmarked_or_record_slot(value, marking_cpp_slow_path, next);
        self.bind(marking_cpp_slow_path);
        let function = self.external_constant(ExternalReference::write_barrier_marking_from_code_function());
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        self.call_c_function_with_caller_saved_registers_machine_type_node(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, object),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, slot),
        );
        self.goto(next);
    }

    #[inline]
    pub unsafe fn is_value_unmarked_or_record_slot(
        &self,
        value: TNode<IntPtrT>,
        true_label: Ptr<CodeAssemblerLabel>,
        false_label: Ptr<CodeAssemblerLabel>,
    ) {
        // This code implements the following condition:
        // is_unmarked(value) ||
        //   OnEvacuationCandidate(value) &&
        //   !SkipEvacuationCandidateRecording(value)

        // 1) is_unmarked(value) || ....
        self.goto_if(TNode::from_t_node(self.is_unmarked(value)), true_label, GotoHint::None);
        // 2) OnEvacuationCandidate(value) &&
        //    !SkipEvacuationCandidateRecording(value)
        self.goto_if_not(
            TNode::from_t_node(
                self.is_page_flag_set(value, MemoryChunk::EVACUATION_CANDIDATE_MASK.to_mask_type() as i32),
            ),
            false_label,
            GotoHint::None,
        );
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_page_flag_set(object, MemoryChunk::SKIP_EVACUATION_SLOTS_RECORDING_MASK.to_mask_type() as i32),
            ),
            false_label,
            true_label,
            BranchHint::None,
        );
    }

    #[inline]
    pub unsafe fn incremental_write_barrier(&self, slot: TNode<IntPtrT>, fp_mode: SaveFPRegsMode) {
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            write_into_shared_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            write_into_local_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            local_object_and_value =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        let value = self.bitcast_tagged_to_word(TNode::from_t_node_heap_object(
            self.load::<HeapObject, MachineTypeOfHeapObject>(slot.to_node_ptr()),
        ));
        // Without a shared heap, all objects are local. This is the fast path
        // always used when no shared heap exists.
        self.goto_if_not(TNode::from_t_node(self.uses_shared_heap()), local_object_and_value, GotoHint::None);
        // From the point-of-view of the shared space isolate (= the main isolate)
        // shared heap objects are just local objects.
        self.goto_if(TNode::from_t_node(self.is_shared_space_isolate()), local_object_and_value, GotoHint::None);
        // These checks here are now only reached by client isolates (= worker
        // isolates). Now first check whether incremental marking is activated for
        // that particular object's space. Incrementally marking might only be
        // enabled for either local or shared objects on client isolates.
        self.goto_if_not(
            TNode::from_t_node(self.is_page_flag_set(object, MemoryChunk::INCREMENTAL_MARKING.to_mask_type() as i32)),
            next,
            GotoHint::None,
        );
        // We now know that incremental marking is enabled for the given object.
        // Decide whether to run the shared or local incremental marking barrier.
        self.in_shared_heap(object, write_into_shared_object, write_into_local_object);
        self.bind(write_into_shared_object);
        // Run the shared incremental marking barrier.
        self.incremental_write_barrier_shared(object, slot, value, fp_mode, next);
        self.bind(write_into_local_object);
        // When writing into a local object we can ignore stores of shared object
        // values since for those no slot recording or marking is required.
        self.in_shared_heap(value, next, local_object_and_value);
        // Both object and value are now guaranteed to be local objects, run the
        // local incremental marking barrier.
        self.bind(local_object_and_value);
        self.incremental_write_barrier_local(slot, value, fp_mode, next);
        self.bind(next);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_shared(
        &self,
        object: TNode<IntPtrT>,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            shared_marking_cpp_slow_path =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.is_value_unmarked_or_record_slot(value, shared_marking_cpp_slow_path, next);
        self.bind(shared_marking_cpp_slow_path);
        let function = self.external_constant(ExternalReference::write_barrier_shared_marking_from_code_function());
        self.call_c_function_with_caller_saved_registers_machine_type_node(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, object),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, _, _>(MachineTypeOf::<IntPtrT>::VALUE, slot),
        );
        self.goto(next);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_local(
        &self,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            is_minor = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_major = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(TNode::from_t_node(self.is_minor_marking()), is_minor, is_major, BranchHint::None);
        self.bind(is_minor);
        self.incremental_write_barrier_minor(slot, value, fp_mode, next);
        self.bind(is_major);
        self.incremental_write_barrier_major(slot, value, fp_mode, next);
    }

    #[inline]
    pub unsafe fn generate_record_write(&self, fp_mode: SaveFPRegsMode) {
        self.write_barrier(fp_mode);
        self.increment_counter(self.isolate().counters().write_barriers(), 1);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
    }

    #[inline]
    pub unsafe fn generate_trusted_pointer_barrier(&self, fp_mode: SaveFPRegsMode) {
        if !true {
            self.unreachable();
            return;
        }
        self.trusted_pointer_write_barrier(fp_mode);
        self.increment_counter(self.isolate().counters().write_barriers(), 1);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
    }

    #[inline]
    pub unsafe fn generate_ephemeron_key_barrier(&self, fp_mode: SaveFPRegsMode) {
        let function = self.external_constant(ExternalReference::ephemeron_key_write_barrier_function());
        let isolate_constant = self.external_constant(ExternalReference::isolate_address());
        // In this method we limit the allocatable registers so we have to use
        // unchecked_parameter. Parameter does not work because the checked cast
        // needs more registers.
        let address = self.unchecked_parameter::<IntPtrT>(WriteBarrierDescriptorParameterIndices::SlotAddress as i32);
        let object = self.bitcast_tagged_to_word(
            self.unchecked_parameter::<Object>(WriteBarrierDescriptorParameterIndices::Object as i32),
        );
        self.call_c_function_with_caller_saved_registers_machine_type::<IntPtrT, IntPtrT, ExternalReference>(
            function.to_node_ptr(),
            MachineTypeOf::<Int32T>::VALUE,
            fp_mode,
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineTypeOf::<IntPtrT>::VALUE,
                object,
            ),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IntPtrT>>, _, _, MachineType, TNode<IntPtrT>>(
                MachineTypeOf::<IntPtrT>::VALUE,
                address,
            ),
            make_pair::<Ptr<MachineType>, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                MachineTypeOfExternalReference::VALUE,
                isolate_constant,
            ),
        );
        self.increment_counter(self.isolate().counters().write_barriers(), 1);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
    }
}

impl Generate {
    pub unsafe fn RecordWriteGenericSaveFP(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = RecordWriteGenericSaveFPAssembler::construct(state));
        state.set_initial_debug_information(
            c"RecordWriteGenericSaveFP".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            636,
        );
        assembler.emit_builtin_prolog(builtin::RecordWriteGenericSaveFP);
        assembler.generate_record_write_generic_save_fp_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteGenericSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

rt::derives!(RecordWriteGenericSaveFPAssembler, base: WriteBarrierCodeStubAssembler);

impl RecordWriteGenericSaveFPAssembler {
    pub unsafe fn generate_record_write_generic_save_fp_impl(&self) {
        self.generate_record_write(SaveFPRegsMode::Save);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WriteBarrierCodeStubAssembler::construct(self, state);
    }
}

impl rt::Destroy for RecordWriteGenericSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordWriteGenericSaveFPAssembler) {
        RecordWriteGenericSaveFPAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn RecordWriteGenericIgnoreFP(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = RecordWriteGenericIgnoreFPAssembler::construct(state));
        state.set_initial_debug_information(
            c"RecordWriteGenericIgnoreFP".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            640,
        );
        assembler.emit_builtin_prolog(builtin::RecordWriteGenericIgnoreFP);
        assembler.generate_record_write_generic_ignore_fp_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteGenericIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

rt::derives!(RecordWriteGenericIgnoreFPAssembler, base: WriteBarrierCodeStubAssembler);

impl RecordWriteGenericIgnoreFPAssembler {
    pub unsafe fn generate_record_write_generic_ignore_fp_impl(&self) {
        self.generate_record_write(SaveFPRegsMode::Ignore);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WriteBarrierCodeStubAssembler::construct(self, state);
    }
}

impl rt::Destroy for RecordWriteGenericIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordWriteGenericIgnoreFPAssembler) {
        RecordWriteGenericIgnoreFPAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn TrustedPointerBarrierSaveFP(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = TrustedPointerBarrierSaveFPAssembler::construct(state));
        state.set_initial_debug_information(
            c"TrustedPointerBarrierSaveFP".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            653,
        );
        assembler.emit_builtin_prolog(builtin::TrustedPointerBarrierSaveFP);
        assembler.generate_trusted_pointer_barrier_save_fp_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerBarrierSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

rt::derives!(TrustedPointerBarrierSaveFPAssembler, base: WriteBarrierCodeStubAssembler);

impl TrustedPointerBarrierSaveFPAssembler {
    pub unsafe fn generate_trusted_pointer_barrier_save_fp_impl(&self) {
        self.generate_trusted_pointer_barrier(SaveFPRegsMode::Save);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WriteBarrierCodeStubAssembler::construct(self, state);
    }
}

impl rt::Destroy for TrustedPointerBarrierSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerBarrierSaveFPAssembler) {
        TrustedPointerBarrierSaveFPAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn TrustedPointerBarrierIgnoreFP(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = TrustedPointerBarrierIgnoreFPAssembler::construct(state));
        state.set_initial_debug_information(
            c"TrustedPointerBarrierIgnoreFP".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            657,
        );
        assembler.emit_builtin_prolog(builtin::TrustedPointerBarrierIgnoreFP);
        assembler.generate_trusted_pointer_barrier_ignore_fp_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerBarrierIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

rt::derives!(TrustedPointerBarrierIgnoreFPAssembler, base: WriteBarrierCodeStubAssembler);

impl TrustedPointerBarrierIgnoreFPAssembler {
    pub unsafe fn generate_trusted_pointer_barrier_ignore_fp_impl(&self) {
        self.generate_trusted_pointer_barrier(SaveFPRegsMode::Ignore);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WriteBarrierCodeStubAssembler::construct(self, state);
    }
}

impl rt::Destroy for TrustedPointerBarrierIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerBarrierIgnoreFPAssembler) {
        TrustedPointerBarrierIgnoreFPAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn EphemeronKeyBarrierSaveFP(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EphemeronKeyBarrierSaveFPAssembler::construct(state));
        state.set_initial_debug_information(
            c"EphemeronKeyBarrierSaveFP".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            661,
        );
        assembler.emit_builtin_prolog(builtin::EphemeronKeyBarrierSaveFP);
        assembler.generate_ephemeron_key_barrier_save_fp_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKeyBarrierSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

rt::derives!(EphemeronKeyBarrierSaveFPAssembler, base: WriteBarrierCodeStubAssembler);

impl EphemeronKeyBarrierSaveFPAssembler {
    pub unsafe fn generate_ephemeron_key_barrier_save_fp_impl(&self) {
        self.generate_ephemeron_key_barrier(SaveFPRegsMode::Save);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WriteBarrierCodeStubAssembler::construct(self, state);
    }
}

impl rt::Destroy for EphemeronKeyBarrierSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EphemeronKeyBarrierSaveFPAssembler) {
        EphemeronKeyBarrierSaveFPAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn EphemeronKeyBarrierIgnoreFP(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = EphemeronKeyBarrierIgnoreFPAssembler::construct(state));
        state.set_initial_debug_information(
            c"EphemeronKeyBarrierIgnoreFP".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            665,
        );
        assembler.emit_builtin_prolog(builtin::EphemeronKeyBarrierIgnoreFP);
        assembler.generate_ephemeron_key_barrier_ignore_fp_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKeyBarrierIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

rt::derives!(EphemeronKeyBarrierIgnoreFPAssembler, base: WriteBarrierCodeStubAssembler);

impl EphemeronKeyBarrierIgnoreFPAssembler {
    pub unsafe fn generate_ephemeron_key_barrier_ignore_fp_impl(&self) {
        self.generate_ephemeron_key_barrier(SaveFPRegsMode::Ignore);
    }

    #[inline]
    pub unsafe fn destroy(&self) { WriteBarrierCodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        WriteBarrierCodeStubAssembler::construct(self, state);
    }
}

impl rt::Destroy for EphemeronKeyBarrierIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EphemeronKeyBarrierIgnoreFPAssembler) {
        EphemeronKeyBarrierIgnoreFPAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyBaseAssembler {
    pub base: AccessorAssembler,
}

rt::derives!(DeletePropertyBaseAssembler, base: AccessorAssembler);

impl DeletePropertyBaseAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { AccessorAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { AccessorAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn dictionary_specific_delete(
        &self,
        receiver: TNode<JSReceiver>,
        properties: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        context: TNode<Context>,
    ) {
        // Overwrite the entry itself (see NameDictionary::set_entry).
        let filler = TNode::<Hole>::from_t_node_the_hole_read_only(self.the_hole_constant());
        rt::dcheck!(RootsTable::is_immortal_immovable(RootIndex::TheHoleValue));
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            TNode::from_t_node_name_dictionary(properties),
            key_index,
            TNode::<Object>::from_t_node_hole(filler),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        self.store_value_by_key_index(
            properties,
            key_index,
            TNode::<Object>::from_t_node_hole(filler),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.store_details_by_key_index(properties, key_index, self.smi_constant_i32(0));
        // Update bookkeeping information (see NameDictionary::element_removed).
        let nof = self.get_number_of_elements::<NameDictionary>(properties);
        let new_nof = self.smi_sub(nof, self.smi_constant_i32(1));
        self.set_number_of_elements(properties, new_nof);
        let num_deleted = self.get_number_of_deleted_elements(properties);
        let new_deleted = self.smi_add(num_deleted, self.smi_constant_i32(1));
        self.set_number_of_deleted_elements(properties, new_deleted);
        // Shrink the dictionary if necessary (see NameDictionary::Shrink).
        rt::object!(
            shrinking_done =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let capacity = self.get_capacity::<NameDictionary>(properties);
        self.goto_if(
            TNode::from_t_node(self.smi_greater_than(new_nof, self.smi_shr(capacity, 2))),
            shrinking_done,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.smi_less_than(new_nof, self.smi_constant_i32(16))),
            shrinking_done,
            GotoHint::None,
        );
        let new_properties = cast!(
            self,
            self.call_runtime_with_arg_2::<Object, NameDictionary>(
                FunctionId::ShrinkNameDictionary,
                TNode::from_t_node_context(context),
                properties
            ),
            Object,
            NameDictionary
        );
        self.base_torque_generated_exported_macros_assembler.StoreJSReceiverPropertiesOrHash(
            receiver,
            TNodeFixedArrayBase::from_t_node_name_dictionary(new_properties),
        );
        self.goto(shrinking_done);
        self.bind(shrinking_done);
    }

    #[inline]
    pub unsafe fn delete_dictionary_property(
        &self,
        receiver: TNode<JSReceiver>,
        properties: TNode<NameDictionary>,
        name: TNode<Name>,
        context: TNode<Context>,
        dont_delete: Ptr<CodeAssemblerLabel>,
        notfound: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_name_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, name, dictionary_found, var_name_index, notfound, LookupMode::FindExisting);
        self.bind(dictionary_found);
        let key_index = var_name_index.value();
        let details = self
            .load_details_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                properties, key_index,
            );
        self.goto_if(
            TNode::from_t_node(self.is_set_word32_with_mask(
                TNode::from_t_node_uint32_t(details),
                PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
            )),
            dont_delete,
            GotoHint::None,
        );
        self.dictionary_specific_delete(receiver, properties, key_index, context);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
    }

    /// Deletes the element {index} if that only makes a hole.
    pub unsafe fn delete_fast_element(
        &self,
        receiver: TNode<JSReceiver>,
        map: TNode<Map>,
        type_: TNode<Uint16T>,
        index: TNode<IntPtrT>,
        notfound: Ptr<CodeAssemblerLabel>,
        slow: Ptr<CodeAssemblerLabel>,
    ) {
        // Negative indices and those out of the range of elements are names.
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(JSObject::MAX_ELEMENT_INDEX as isize)),
                TNode::from_t_node_int_ptr_t(index),
            )),
            slow,
            GotoHint::None,
        );
        // The backing store has to have holes already, or the map changes.
        let elements_kind = self.load_map_elements_kind(map);
        self.goto_if_not(
            TNode::from_t_node(self.word32_or_bool_t(
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(elements_kind),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_ELEMENTS as i32)),
                ),
                self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(elements_kind),
                    TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_SMI_ELEMENTS as i32)),
                ),
            )),
            slow,
            GotoHint::None,
        );
        let elements =
            cast!(self, self.load_elements(cast!(self, receiver, JSReceiver, JSObject)), FixedArrayBase, FixedArray);
        let length = self.load_fixed_array_base_length(TNode::from_t_node_fixed_array(elements));
        self.goto_if_not(
            TNode::from_t_node(
                self.uint_ptr_less_than(TNode::from_t_node_int_ptr_t(index), TNode::from_t_node_int_ptr_t(length)),
            ),
            notfound,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(self.unsafe_load_fixed_array_element(elements, index, 0)),
                TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1775_VALUE.p() }),
            )),
            notfound,
            GotoHint::None,
        );
        // FastElementsAccessor::delete_common() trims objects that aren't arrays at
        // their end, and it looks from time to time whether a large backing store has
        // so many holes that a dictionary is better.
        rt::object!(
            not_at_end =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(
                    self.int_ptr_constant(ElementsAccessor::MIN_LENGTH_FOR_SPARSENESS_CHECK as isize),
                ),
            )),
            slow,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(self.load_map(TNode::from_t_node_fixed_array(elements))),
                TNode::from_t_node_map_read_only(self.fixed_cow_array_map_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1523_VALUE.p() }),
            )),
            slow,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_js_array_instance_type(TNode::from_t_node_uint16_t(type_))),
            not_at_end,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(index),
                TNode::from_t_node_int_ptr_t(self.int_ptr_sub(length, self.int_ptr_constant(1))),
            )),
            slow,
            not_at_end,
            BranchHint::None,
        );
        self.bind(not_at_end);
        self.store_fixed_array_element_t_node_object::<IntPtrT>(
            elements,
            index,
            TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
    }
}

impl Generate {
    pub unsafe fn DeleteProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = DeletePropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"DeleteProperty".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1048,
        );
        assembler.emit_builtin_prolog(builtin::DeleteProperty);
        assembler.generate_delete_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyAssembler {
    pub base: DeletePropertyBaseAssembler,
}

rt::derives!(DeletePropertyAssembler, base: DeletePropertyBaseAssembler);

impl DeletePropertyAssembler {
    pub unsafe fn generate_delete_property_impl(&self) {
        let receiver = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_289_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1482_VALUE.p() }),
        );
        let language_mode = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::LanguageMode,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1511_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1147_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_unique = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_index = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unique_name =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notunique =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_notfound =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(receiver))), slow, GotoHint::None);
        let receiver_map = self.load_map(cast!(self, receiver, Object, HeapObject));
        let instance_type = self.load_map_instance_type(receiver_map);
        self.goto_if(
            TNode::from_t_node(
                self.instance_type_equal(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::JS_PROXY_TYPE as i32,
                ),
            ),
            if_proxy,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(
                self.is_custom_elements_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type)),
            ),
            slow,
            GotoHint::None,
        );
        self.try_to_name(key, if_index, var_index, if_unique_name, var_unique, slow, if_notunique);
        self.bind(if_index);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"integer index".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_120_VALUE.p() }),
        ));
        self.delete_fast_element(
            cast!(self, receiver, Object, JSReceiver),
            receiver_map,
            instance_type,
            var_index.value(),
            if_notfound,
            slow,
        );
        self.bind(if_unique_name);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"key is unique name".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_254_VALUE.p() }),
            ));
            self.check_for_associated_protector(var_unique.value(), slow);
            rt::object!(
                dictionary =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                dont_delete =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(TNode::from_t_node(self.is_dictionary_map(receiver_map)), dictionary, GotoHint::None);
            // Fast properties need to clear recorded slots and mark the deleted
            // property as mutable, which can only be done in C++. But if there is no
            // such property, nothing has to be done.
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            self.descriptor_lookup(
                var_unique.value(),
                self.load_map_descriptors(receiver_map),
                self.load_map_bit_field3(receiver_map),
                slow,
                var_name_index,
                if_notfound,
            );
            self.bind(dictionary);
            self.invalidate_validity_cell_if_prototype(receiver_map, optional_3::from_nullopt_t(NULLOPT));
            let properties = cast!(
                self,
                self.load_slow_properties(cast!(self, receiver, Object, JSReceiver)),
                HeapObject,
                NameDictionary
            );
            self.delete_dictionary_property(
                cast!(self, receiver, Object, JSReceiver),
                properties,
                var_unique.value(),
                context,
                dont_delete,
                if_notfound,
            );
            self.bind(dont_delete);
            const { assert!(LANGUAGE_MODE_SIZE == 2) };
            self.goto_if(
                TNode::from_t_node(
                    self.smi_not_equal(language_mode, self.smi_constant_language_mode(LanguageMode::Sloppy)),
                ),
                slow,
                GotoHint::None,
            );
            self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
        }
        self.bind(if_notunique);
        // If the string was not found in the string table, then no object can
        // have a property with that name.
        self.try_internalize_string(
            cast!(self, key, Object, String),
            if_index,
            var_index,
            if_unique_name,
            var_unique,
            if_notfound,
            slow,
        );
        self.bind(if_notfound);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_proxy);
        let name = cast!(
            self,
            self.call_builtin_with_arg::<Object, Object>(builtin::ToName, TNode::from_t_node_context(context), key),
            Object,
            Name
        );
        self.goto_if(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(TNode::from_t_node_name(name)),
            ),
            slow,
            GotoHint::None,
        );
        self.tail_call_builtin_with_3_args::<Object, Name, Smi>(
            builtin::ProxyDeleteProperty,
            TNode::from_t_node_context(context),
            receiver,
            name,
            language_mode,
        );
        self.bind(slow);
        self.tail_call_runtime_smi(
            FunctionId::DeleteProperty,
            TNode::from_t_node_context(context),
            receiver,
            key,
            language_mode,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeletePropertyBaseAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        DeletePropertyBaseAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for DeletePropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertyAssembler) { DeletePropertyAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SetOrCopyDataPropertiesAssembler, base: CodeStubAssembler);

impl SetOrCopyDataPropertiesAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn allocate_js_object_target(&self, context: TNode<Context>) -> TNode<JSObject> {
        let native_context = self.load_native_context(context);
        let object_function = Ptr::to(&mut self.cast_t_node::<Object>(
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::OBJECT_FUNCTION_INDEX as i32,
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<JSFunction>();
        let map = Ptr::to(&mut self.cast_t_node::<Union4<JSReceiver, Map, Tuple2, TheHole>>(
            self.load_js_function_prototype_or_initial_map(object_function),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<Map>();
        let target = self.allocate_js_object_from_map(
            map,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        target
    }

    #[inline]
    pub unsafe fn set_or_copy_data_properties(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        source: TNode<Object>,
        if_runtime: Ptr<CodeAssemblerLabel>,
        excluded_property_count: optional_3<TNode<IntPtrT>>,
        excluded_property_base: optional_3<TNode<IntPtrT>>,
        use_set: bool,
    ) -> TNode<Object> {
        rt::object!(
            if_done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_noelements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_sourcenotjsobject =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // JSPrimitiveWrapper wrappers for numbers don't have any enumerable own
        // properties, so we can immediately skip the whole operation if {source} is
        // a Smi.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(source))),
            if_done,
            GotoHint::None,
        );
        // Otherwise check if {source} is a proper JSObject, and if not, defer
        // to testing for non-empty strings below.
        let source_map = self.load_map(cast!(self, source, Object, HeapObject));
        let source_instance_type = self.load_map_instance_type(source_map);
        self.goto_if_not(
            TNode::from_t_node(self.is_js_object_instance_type(TNode::from_t_node_uint16_t(source_instance_type))),
            if_sourcenotjsobject,
            GotoHint::None,
        );
        let source_elements = self.load_elements(cast!(self, source, Object, JSObject));
        self.goto_if(
            TNode::from_t_node(self.is_empty_fixed_array(
                TNode::from_t_node_fixed_array_base(source_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1675_VALUE.p() }),
            )),
            if_noelements,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_empty_slow_element_dictionary(
                TNode::from_t_node_fixed_array_base(source_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_546_VALUE.p() }),
            )),
            if_noelements,
            if_runtime,
            BranchHint::None,
        );
        self.bind(if_noelements);
        // If the target is deprecated, the object will be updated on first
        // store. If the source for that store equals the target, this will
        // invalidate the cached representation of the source. Handle this case
        // in runtime.
        let target_map = self.load_map(TNode::from_t_node_js_receiver(target));
        self.goto_if(TNode::from_t_node(self.is_deprecated_map(target_map)), if_runtime, GotoHint::None);
        if use_set {
            let target_is_simple_receiver =
                self.base_torque_generated_exported_macros_assembler.IsSimpleObjectMap(target_map);
            rt::temp!(t, function_35);
            self.for_each_enumerable_own_property(
                context,
                source_map,
                cast!(self, source, Object, JSObject),
                PropertiesEnumerationMode::EnumerationOrder,
                {
                    t.p().construct(SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
                        this_: self.p(),
                        context,
                        target,
                        target_is_simple_receiver,
                    });
                    t.live()
                },
                if_runtime,
            );
        } else {
            rt::temp!(t, function_35);
            self.for_each_enumerable_own_property(
                context,
                source_map,
                cast!(self, source, Object, JSObject),
                PropertiesEnumerationMode::EnumerationOrder,
                {
                    t.p().construct(SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
                        this_: self.p(),
                        excluded_property_count,
                        excluded_property_base,
                        context,
                        target,
                    });
                    t.live()
                },
                if_runtime,
            );
        }
        self.goto(if_done);
        self.bind(if_sourcenotjsobject);
        // Handle other JSReceivers in the runtime.
        self.goto_if(
            TNode::from_t_node(self.is_js_receiver_instance_type(TNode::from_t_node_uint16_t(source_instance_type))),
            if_runtime,
            GotoHint::None,
        );
        // Non-empty strings are the only non-JSReceivers that need to be
        // handled explicitly by Object.assign() and copy_data_properties.
        self.goto_if_not(
            TNode::from_t_node(self.is_string_instance_type(TNode::from_t_node_uint16_t(source_instance_type))),
            if_done,
            GotoHint::None,
        );
        let source_length = self.load_string_length_as_word32(cast!(self, source, Object, String));
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(source_length),
                TNode::from_t_node_uint32_t(self.uint32_constant(0)),
            )),
            if_done,
            if_runtime,
            BranchHint::None,
        );
        self.bind(if_done);
        TNode::from_t_node_js_receiver(target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
    pub this_: Ptr<SetOrCopyDataPropertiesAssembler>,
    pub context: TNode<Context>,
    pub target: TNode<JSReceiver>,
    pub target_is_simple_receiver: TNode<BoolT>,
}

impl SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
    #[inline]
    pub unsafe fn call(&self, key: TNode<Name>, value: Ptr<function_3<TNode<Object>>>) {
        KeyedStoreGenericGenerator::set_property_js_receiver(
            self.this_.state(),
            self.context,
            self.target,
            self.target_is_simple_receiver,
            key,
            value.call(),
            LanguageMode::Strict,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
    pub this_: Ptr<SetOrCopyDataPropertiesAssembler>,
    pub excluded_property_count: optional_3<TNode<IntPtrT>>,
    pub excluded_property_base: optional_3<TNode<IntPtrT>>,
    pub context: TNode<Context>,
    pub target: TNode<JSReceiver>,
}

impl SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
    #[inline]
    pub unsafe fn call(&self, mut key: TNode<Name>, value: Ptr<function_3<TNode<Object>>>) {
        rt::object!(
            skip =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        if self.excluded_property_count.base.base.base.base.base.has_value() {
            self.this_.build_fast_loop(
                self.this_.int_ptr_constant(0),
                *self.excluded_property_count.value(),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<IntPtrT>>>(rt::function!({
                        let key = key.p();
                        move |index: *mut TNode<IntPtrT>| {
                            let index = *index;
                            let offset = self.this_.signed_word_t(TNode::from_t_node_int_ptr_t(
                                self.this_.times_system_pointer_size(index),
                            ));
                            let location = self.this_.signed_word_t(TNode::from_t_node_int_ptr_t(
                                self.this_.int_ptr_sub(*self.excluded_property_base.value(), offset),
                            ));
                            let property = self.this_.load_full_tagged(location.to_node_ptr());
                            rt::object!(
                                continue_label = CodeAssemblerLabel::construct(
                                    self.this_.base_code_assembler.p(),
                                    CodeAssemblerLabelType::NonDeferred
                                )
                            );
                            self.this_.branch_if_same_value(
                                TNode::from_t_node_name(*key),
                                property,
                                skip,
                                continue_label,
                                SameValueMode::Full,
                            );
                            self.this_.bind(continue_label);
                        }
                    }))
                    .0,
                ),
                1,
                CodeStubAssembler::NO_LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
        self.this_.call_builtin_with_3_args::<Object, JSReceiver, Name, Object>(
            builtin::CreateDataProperty,
            TNode::from_t_node_context(self.context),
            self.target,
            key,
            value.call(),
        );
        self.this_.goto(skip);
        self.this_.bind(skip);
    }
}

impl Generate {
    pub unsafe fn CopyDataPropertiesWithExcludedPropertiesOnStack(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::construct(state));
        state.set_initial_debug_information(
            c"CopyDataPropertiesWithExcludedPropertiesOnStack".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1248,
        );
        assembler.emit_builtin_prolog(builtin::CopyDataPropertiesWithExcludedPropertiesOnStack);
        assembler.generate_copy_data_properties_with_excluded_properties_on_stack_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

rt::derives!(CopyDataPropertiesWithExcludedPropertiesOnStackAssembler, base: SetOrCopyDataPropertiesAssembler);

impl CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    pub unsafe fn generate_copy_data_properties_with_excluded_properties_on_stack_impl(&self) {
        let source = self.unchecked_parameter::<Object>(
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::Source,
        );
        let excluded_property_count = self.unchecked_parameter::<IntPtrT>(
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::ExcludedPropertyCount,
        );
        let excluded_properties = self.unchecked_parameter::<IntPtrT>(
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::ExcludedPropertyBase,
        );
        let context = self.parameter(
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_593_VALUE.p() }),
        );
        // first check undefine or null
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if(TNode::from_t_node(self.is_null_or_undefined(source)), if_runtime, GotoHint::None);
        let target = TNode::<JSReceiver>::from_t_node_js_object(self.allocate_js_object_target(context));
        self.return_(self.set_or_copy_data_properties(
            context,
            target,
            source,
            if_runtime,
            optional_3::from_value_2(excluded_property_count),
            optional_3::from_value_2(excluded_properties),
            false,
        ));
        self.bind(if_runtime);
        // The excluded_property_base is passed as a raw stack pointer, but is
        // bitcasted to a Smi . This is safe because the stack pointer is aligned, so
        // it looks like a Smi to the GC.
        self.tail_call_runtime_t_node_object::<Smi, Smi>(
            FunctionId::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode::from_t_node_context(context),
            source,
            self.smi_tag(excluded_property_count),
            self.bitcast_word_to_tagged_signed(TNode::from_t_node_int_ptr_t(excluded_properties)),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetOrCopyDataPropertiesAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SetOrCopyDataPropertiesAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesWithExcludedPropertiesOnStackAssembler) {
        CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CopyDataPropertiesWithExcludedProperties(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CopyDataPropertiesWithExcludedPropertiesAssembler::construct(state));
        state.set_initial_debug_information(
            c"CopyDataPropertiesWithExcludedProperties".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1278,
        );
        assembler.emit_builtin_prolog(builtin::CopyDataPropertiesWithExcludedProperties);
        assembler.generate_copy_data_properties_with_excluded_properties_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesWithExcludedPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

rt::derives!(CopyDataPropertiesWithExcludedPropertiesAssembler, base: SetOrCopyDataPropertiesAssembler);

impl CopyDataPropertiesWithExcludedPropertiesAssembler {
    pub unsafe fn generate_copy_data_properties_with_excluded_properties_impl(&self) {
        let source = self
            .unchecked_parameter::<Object>(CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices::Source);
        let excluded_property_count_smi = self.unchecked_parameter::<Smi>(
            CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices::ExcludedPropertyCount,
        );
        let context = self.parameter(
            CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2086_VALUE.p() }),
        );
        let excluded_property_count = self.smi_to_int_ptr(excluded_property_count_smi);
        rt::local!(arguments = CodeStubArguments::construct(self.base.base.p(), excluded_property_count));
        let excluded_properties = self.reinterpret_cast::<IntPtrT>(
            arguments.at_index_ptr(self.int_ptr_sub(excluded_property_count, self.int_ptr_constant(2))).to_node_ptr(),
        );
        arguments.pop_and_return(self.call_builtin_with_3_args::<JSAny, Object, IntPtrT, IntPtrT>(
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode::from_t_node_context(context),
            source,
            excluded_property_count,
            excluded_properties,
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetOrCopyDataPropertiesAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SetOrCopyDataPropertiesAssembler::construct(self, state);
    }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter::<Context>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        &self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(self, index as i32)
    }
}

impl rt::Destroy for CopyDataPropertiesWithExcludedPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesWithExcludedPropertiesAssembler) {
        CopyDataPropertiesWithExcludedPropertiesAssembler::destroy(&*this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-copydataproperties
    pub unsafe fn CopyDataProperties(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-copydataproperties
        rt::object!(assembler = CopyDataPropertiesAssembler::construct(state));
        state.set_initial_debug_information(
            c"CopyDataProperties".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1298,
        );
        assembler.emit_builtin_prolog(builtin::CopyDataProperties);
        assembler.generate_copy_data_properties_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

rt::derives!(CopyDataPropertiesAssembler, base: SetOrCopyDataPropertiesAssembler);

impl CopyDataPropertiesAssembler {
    pub unsafe fn generate_copy_data_properties_impl(&self) {
        let target = self.parameter::<JSObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1357_VALUE.p() }),
        );
        let source = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_162_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_29::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1042_VALUE.p() }),
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.set_or_copy_data_properties(
            context,
            TNode::from_t_node_js_object(target),
            source,
            if_runtime,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            false,
        );
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(if_runtime);
        self.tail_call_runtime_function_id::<JSObject>(
            FunctionId::CopyDataProperties,
            TNode::from_t_node_context(context),
            target,
            source,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetOrCopyDataPropertiesAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SetOrCopyDataPropertiesAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-copydataproperties
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_29,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-copydataproperties
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CopyDataPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesAssembler) { CopyDataPropertiesAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn SetDataProperties(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SetDataPropertiesAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetDataProperties".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1314,
        );
        assembler.emit_builtin_prolog(builtin::SetDataProperties);
        assembler.generate_set_data_properties_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

rt::derives!(SetDataPropertiesAssembler, base: SetOrCopyDataPropertiesAssembler);

impl SetDataPropertiesAssembler {
    pub unsafe fn generate_set_data_properties_impl(&self) {
        let target = self.parameter::<JSReceiver>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_49::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_487_VALUE.p() }),
        );
        let source = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_49::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1752_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_49::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1084_VALUE.p() }),
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.goto_if_force_slow_path(if_runtime);
        self.set_or_copy_data_properties(
            context,
            target,
            source,
            if_runtime,
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
            true,
        );
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(if_runtime);
        self.tail_call_runtime_function_id::<JSReceiver>(
            FunctionId::SetDataProperties,
            TNode::from_t_node_context(context),
            target,
            source,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SetOrCopyDataPropertiesAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_49,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SetOrCopyDataPropertiesAssembler::construct(self, state);
    }
}

impl rt::Destroy for SetDataPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetDataPropertiesAssembler) { SetDataPropertiesAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ForInEnumerate(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForInEnumerateAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForInEnumerate".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1329,
        );
        assembler.emit_builtin_prolog(builtin::ForInEnumerate);
        assembler.generate_for_in_enumerate_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ForInEnumerateAssembler, base: CodeStubAssembler);

impl ForInEnumerateAssembler {
    pub unsafe fn generate_for_in_enumerate_impl(&self) {
        let receiver = self.parameter::<JSReceiver>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_60::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_534_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_60::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_626_VALUE.p() }),
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let receiver_map = self.check_enum_cache(receiver, if_empty, if_runtime);
        self.return_(TNode::from_t_node_map(receiver_map));
        self.bind(if_empty);
        self.return_(TNode::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()));
        self.bind(if_runtime);
        self.tail_call_runtime_with_arg_2::<JSReceiver>(
            FunctionId::ForInEnumerate,
            TNode::from_t_node_context(context),
            receiver,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_60,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForInEnumerateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInEnumerateAssembler) { ForInEnumerateAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ForInPrepare(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForInPrepareAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForInPrepare".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1344,
        );
        assembler.emit_builtin_prolog(builtin::ForInPrepare);
        assembler.generate_for_in_prepare_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInPrepareAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ForInPrepareAssembler, base: CodeStubAssembler);

impl ForInPrepareAssembler {
    pub unsafe fn generate_for_in_prepare_impl(&self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator = self.parameter::<HeapObject>(
            ForInPrepareDescriptorParameterIndices::Enumerator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1044_VALUE.p() }),
        );
        let index = self.parameter::<TaggedIndex>(
            ForInPrepareDescriptorParameterIndices::VectorIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2105_VALUE.p() }),
        );
        let feedback_vector = self.parameter::<FeedbackVector>(
            ForInPrepareDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_992_VALUE.p() }),
        );
        let vector_index = self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.tagged_index_to_int_ptr(index)));
        let mut cache_array = TNode::<Union<FixedArray, ForInEnumeratorHolder>>::new();
        let mut cache_length = TNode::<Smi>::new();
        self.for_in_prepare(
            enumerator,
            vector_index,
            TNode::from_t_node_feedback_vector(feedback_vector),
            cache_array.p(),
            cache_length.p(),
            UpdateFeedbackMode::GuaranteedFeedback,
        );
        self.return_with_value2(
            TNode::<Object>::from_t_node_fixed_array_union_object(cache_array),
            TNode::from_t_node_smi(cache_length),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ForInPrepareDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForInPrepareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInPrepareAssembler) { ForInPrepareAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn ForInFilter(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ForInFilterAssembler::construct(state));
        state.set_initial_debug_information(
            c"ForInFilter".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1358,
        );
        assembler.emit_builtin_prolog(builtin::ForInFilter);
        assembler.generate_for_in_filter_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInFilterAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(ForInFilterAssembler, base: CodeStubAssembler);

impl ForInFilterAssembler {
    pub unsafe fn generate_for_in_filter_impl(&self) {
        let key = self.parameter::<String>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_40::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1618_VALUE.p() }),
        );
        let object = self.parameter::<JSAnyNotSmi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_40::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1034_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_40::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1655_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result = TNode::<Oddball>::from_t_node_boolean(self.has_property(
            context,
            TNode::from_t_node_js_any_not_smi(object),
            TNode::from_t_node_string(key),
            HasPropertyLookupMode::ForInHasProperty,
        ));
        self.branch_integral_t(
            TNode::from_t_node(self.is_true(
                TNode::<Object>::from_t_node_oddball(result),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_998_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        self.bind(if_true);
        self.return_(TNode::from_t_node_string(key));
        self.bind(if_false);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_40,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for ForInFilterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInFilterAssembler) { ForInFilterAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn SameValue(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SameValueAssembler::construct(state));
        state.set_initial_debug_information(c"SameValue".p(), c"../../src/builtins/builtins-internal-gen.cc".p(), 1374);
        assembler.emit_builtin_prolog(builtin::SameValue);
        assembler.generate_same_value_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SameValueAssembler, base: CodeStubAssembler);

impl SameValueAssembler {
    pub unsafe fn generate_same_value_impl(&self) {
        let lhs = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_32_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_525_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_same_value(lhs, rhs, if_true, if_false, SameValueMode::Full);
        self.bind(if_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for SameValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SameValueAssembler) { SameValueAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn SameValueNumbersOnly(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = SameValueNumbersOnlyAssembler::construct(state));
        state.set_initial_debug_information(
            c"SameValueNumbersOnly".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1388,
        );
        assembler.emit_builtin_prolog(builtin::SameValueNumbersOnly);
        assembler.generate_same_value_numbers_only_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnlyAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SameValueNumbersOnlyAssembler, base: CodeStubAssembler);

impl SameValueNumbersOnlyAssembler {
    pub unsafe fn generate_same_value_numbers_only_impl(&self) {
        let lhs = self.parameter(
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_746_VALUE.p() }),
        );
        let rhs = self.parameter(
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1643_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_if_same_value(lhs, rhs, if_true, if_false, SameValueMode::NumbersOnly);
        self.bind(if_true);
        self.return_(TNode::from_t_node_true_read_only(self.true_constant()));
        self.bind(if_false);
        self.return_(TNode::from_t_node_false_read_only(self.false_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter::<Object>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for SameValueNumbersOnlyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SameValueNumbersOnlyAssembler) { SameValueNumbersOnlyAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppBuiltinsAdaptorAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(CppBuiltinsAdaptorAssembler, base: CodeStubAssembler);

impl CppBuiltinsAdaptorAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    pub unsafe fn generate_adaptor(&self, formal_parameter_count: i32) {
        let context = self.parameter::<Context>(
            CppBuiltinAdaptorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1996_VALUE.p() }),
        );
        let target = self.parameter::<JSFunction>(
            CppBuiltinAdaptorDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1451_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            CppBuiltinAdaptorDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1314_VALUE.p() }),
        );
        let c_function =
            self.unchecked_parameter::<WordT>(CppBuiltinAdaptorDescriptorParameterIndices::CFunction as i32);
        let actual_argc = self
            .unchecked_parameter::<Int32T>(CppBuiltinAdaptorDescriptorParameterIndices::ActualArgumentsCount as i32);
        // The logic contained here is mirrored for TurboFan inlining in
        // JSTypedLowering::reduce_js_call{Function,Construct}. Keep these in sync.

        // Make sure we operate in the context of the called function.
        const { assert!(kDontAdaptArgumentsSentinel as i32 == 0) };
        // The code below relies on |actual_argc| to include receiver.
        const { assert!(0 + kJSArgcReceiverSlots == 1) };
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            pushed_argc = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(actual_argc, self.base_code_assembler.p())
        );
        // It's guaranteed that the receiver is pushed to the stack, thus both
        // kDontAdaptArgumentsSentinel and JSParameterCount(0) cases don't require
        // arguments adaptation. Just use the latter version for consistency.
        rt::dcheck!(kDontAdaptArgumentsSentinel as i32 != formal_parameter_count);
        if formal_parameter_count > js_parameter_count(0) {
            let formal_count = self.int32_constant(formal_parameter_count);
            // The number of arguments pushed is the maximum of actual arguments count
            // and formal parameters count.
            rt::object!(
                done_argc =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.int32_greater_than_or_equal(
                    TNode::from_t_node_int32_t(pushed_argc.value()),
                    TNode::from_t_node_int32_t(formal_count),
                )),
                done_argc,
                GotoHint::None,
            );
            // Update pushed args.
            pushed_argc.assign(formal_count);
            self.goto(done_argc);
            self.bind(done_argc);
        }
        // Update arguments count for c_entry to contain the number of arguments
        // including the receiver and the extra arguments.
        // Use unique_int32_constant instead of Int32Constant here in order to ensure
        // that the graph structure does not depend on the actual NUM_EXTRA_ARGS value
        // (Int32Constant uses cached nodes).
        let argc =
            self.int32_add(pushed_argc.value(), self.unique_int32_constant(BuiltinExitFrameConstants::NUM_EXTRA_ARGS));
        let builtin_exit_frame = true;
        let switch_to_central_stack = false;
        let centry = Builtins::CEntry(1, ArgvMode::Stack, builtin_exit_frame, switch_to_central_stack);
        const { assert!(BuiltinArguments::NEW_TARGET_INDEX == 0) };
        const { assert!(BuiltinArguments::TARGET_INDEX == 1) };
        // Code generator will take care of pushing padding on arm64.
        // Unconditionally push argc, target and new target as extra stack arguments.
        // They will be used by stack frame iterators when constructing stack trace.
        // additional stack arguments
        self.tail_call_builtin_with_5_args::<Int32T, WordT, Object, JSFunction, Smi>(
            centry,
            TNode::from_t_node_context(/* standard arguments for TailCallBuiltin */ context),
            argc,
            /* register arguments */ c_function,
            /* sp[0] */ new_target,
            /* sp[1] */ target,
            self.smi_from_int32(argc),
        ); // sp[2]
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame0Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

rt::derives!(AdaptorWithBuiltinExitFrame0Assembler, base: CppBuiltinsAdaptorAssembler);

impl AdaptorWithBuiltinExitFrame0Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame0_impl(&self) {
        self.generate_adaptor(js_parameter_count(0));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppBuiltinsAdaptorAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame0(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AdaptorWithBuiltinExitFrame0Assembler::construct(state));
        state.set_initial_debug_information(
            c"AdaptorWithBuiltinExitFrame0".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1479,
        );
        assembler.emit_builtin_prolog(builtin::AdaptorWithBuiltinExitFrame0);
        assembler.generate_adaptor_with_builtin_exit_frame0_impl();
    }
}

impl AdaptorWithBuiltinExitFrame0Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CppBuiltinsAdaptorAssembler::construct(self, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame0Assembler) {
        AdaptorWithBuiltinExitFrame0Assembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame1Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

rt::derives!(AdaptorWithBuiltinExitFrame1Assembler, base: CppBuiltinsAdaptorAssembler);

impl AdaptorWithBuiltinExitFrame1Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame1_impl(&self) {
        self.generate_adaptor(js_parameter_count(1));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppBuiltinsAdaptorAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame1(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AdaptorWithBuiltinExitFrame1Assembler::construct(state));
        state.set_initial_debug_information(
            c"AdaptorWithBuiltinExitFrame1".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1483,
        );
        assembler.emit_builtin_prolog(builtin::AdaptorWithBuiltinExitFrame1);
        assembler.generate_adaptor_with_builtin_exit_frame1_impl();
    }
}

impl AdaptorWithBuiltinExitFrame1Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CppBuiltinsAdaptorAssembler::construct(self, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame1Assembler) {
        AdaptorWithBuiltinExitFrame1Assembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame2Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

rt::derives!(AdaptorWithBuiltinExitFrame2Assembler, base: CppBuiltinsAdaptorAssembler);

impl AdaptorWithBuiltinExitFrame2Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame2_impl(&self) {
        self.generate_adaptor(js_parameter_count(2));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppBuiltinsAdaptorAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame2(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AdaptorWithBuiltinExitFrame2Assembler::construct(state));
        state.set_initial_debug_information(
            c"AdaptorWithBuiltinExitFrame2".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1487,
        );
        assembler.emit_builtin_prolog(builtin::AdaptorWithBuiltinExitFrame2);
        assembler.generate_adaptor_with_builtin_exit_frame2_impl();
    }
}

impl AdaptorWithBuiltinExitFrame2Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CppBuiltinsAdaptorAssembler::construct(self, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame2Assembler) {
        AdaptorWithBuiltinExitFrame2Assembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame3Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

rt::derives!(AdaptorWithBuiltinExitFrame3Assembler, base: CppBuiltinsAdaptorAssembler);

impl AdaptorWithBuiltinExitFrame3Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame3_impl(&self) {
        self.generate_adaptor(js_parameter_count(3));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppBuiltinsAdaptorAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame3(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AdaptorWithBuiltinExitFrame3Assembler::construct(state));
        state.set_initial_debug_information(
            c"AdaptorWithBuiltinExitFrame3".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1491,
        );
        assembler.emit_builtin_prolog(builtin::AdaptorWithBuiltinExitFrame3);
        assembler.generate_adaptor_with_builtin_exit_frame3_impl();
    }
}

impl AdaptorWithBuiltinExitFrame3Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CppBuiltinsAdaptorAssembler::construct(self, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame3Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame3Assembler) {
        AdaptorWithBuiltinExitFrame3Assembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame4Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

rt::derives!(AdaptorWithBuiltinExitFrame4Assembler, base: CppBuiltinsAdaptorAssembler);

impl AdaptorWithBuiltinExitFrame4Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame4_impl(&self) {
        self.generate_adaptor(js_parameter_count(4));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppBuiltinsAdaptorAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame4(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AdaptorWithBuiltinExitFrame4Assembler::construct(state));
        state.set_initial_debug_information(
            c"AdaptorWithBuiltinExitFrame4".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1495,
        );
        assembler.emit_builtin_prolog(builtin::AdaptorWithBuiltinExitFrame4);
        assembler.generate_adaptor_with_builtin_exit_frame4_impl();
    }
}

impl AdaptorWithBuiltinExitFrame4Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CppBuiltinsAdaptorAssembler::construct(self, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame4Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame4Assembler) {
        AdaptorWithBuiltinExitFrame4Assembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame5Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

rt::derives!(AdaptorWithBuiltinExitFrame5Assembler, base: CppBuiltinsAdaptorAssembler);

impl AdaptorWithBuiltinExitFrame5Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame5_impl(&self) {
        self.generate_adaptor(js_parameter_count(5));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CppBuiltinsAdaptorAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame5(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AdaptorWithBuiltinExitFrame5Assembler::construct(state));
        state.set_initial_debug_information(
            c"AdaptorWithBuiltinExitFrame5".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1499,
        );
        assembler.emit_builtin_prolog(builtin::AdaptorWithBuiltinExitFrame5);
        assembler.generate_adaptor_with_builtin_exit_frame5_impl();
    }
}

impl AdaptorWithBuiltinExitFrame5Assembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CppBuiltinsAdaptorAssembler::construct(self, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame5Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame5Assembler) {
        AdaptorWithBuiltinExitFrame5Assembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn NewHeapNumber(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = NewHeapNumberAssembler::construct(state));
        state.set_initial_debug_information(
            c"NewHeapNumber".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1503,
        );
        assembler.emit_builtin_prolog(builtin::NewHeapNumber);
        assembler.generate_new_heap_number_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewHeapNumberAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(NewHeapNumberAssembler, base: CodeStubAssembler);

impl NewHeapNumberAssembler {
    pub unsafe fn generate_new_heap_number_impl(&self) {
        let val = self.unchecked_parameter(NewHeapNumberDescriptorParameterIndices::Value);
        self.return_(TNode::from_t_node_number(self.change_float64_to_tagged(val)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: NewHeapNumberDescriptorParameterIndices) -> TNode<Float64T> {
        CodeAssembler::unchecked_parameter::<Float64T>(self, index as i32)
    }
}

impl rt::Destroy for NewHeapNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NewHeapNumberAssembler) { NewHeapNumberAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInYoungGenerationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AllocateInYoungGenerationAssembler, base: CodeStubAssembler);

impl AllocateInYoungGenerationAssembler {
    pub unsafe fn generate_allocate_in_young_generation_impl(&self) {
        let requested_size = self.unchecked_parameter(AllocateDescriptorParameterIndices::RequestedSize);
        self.fast_check(self.is_valid_positive_smi(requested_size));
        let allocation_flags = self.smi_constant_smi(Smi::from_int(AllocationAlignment::TaggedAligned as i32));
        self.tail_call_runtime_with_2_args_2::<Smi, Smi>(
            FunctionId::AllocateInYoungGeneration,
            TNode::from_t_node_smi(self.no_context_constant()),
            self.smi_from_int_ptr(requested_size),
            allocation_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AllocateInYoungGeneration(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AllocateInYoungGenerationAssembler::construct(state));
        state.set_initial_debug_information(
            c"AllocateInYoungGeneration".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1508,
        );
        assembler.emit_builtin_prolog(builtin::AllocateInYoungGeneration);
        assembler.generate_allocate_in_young_generation_impl();
    }
}

impl AllocateInYoungGenerationAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AllocateInYoungGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocateInYoungGenerationAssembler) {
        AllocateInYoungGenerationAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInOldGenerationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AllocateInOldGenerationAssembler, base: CodeStubAssembler);

impl AllocateInOldGenerationAssembler {
    pub unsafe fn generate_allocate_in_old_generation_impl(&self) {
        let requested_size = self.unchecked_parameter(AllocateDescriptorParameterIndices::RequestedSize);
        self.fast_check(self.is_valid_positive_smi(requested_size));
        let runtime_flags = self.smi_constant_smi(Smi::from_int(AllocationAlignment::TaggedAligned as i32));
        self.tail_call_runtime_with_2_args_2::<Smi, Smi>(
            FunctionId::AllocateInOldGeneration,
            TNode::from_t_node_smi(self.no_context_constant()),
            self.smi_from_int_ptr(requested_size),
            runtime_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AllocateInOldGeneration(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AllocateInOldGenerationAssembler::construct(state));
        state.set_initial_debug_information(
            c"AllocateInOldGeneration".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1517,
        );
        assembler.emit_builtin_prolog(builtin::AllocateInOldGeneration);
        assembler.generate_allocate_in_old_generation_impl();
    }
}

impl AllocateInOldGenerationAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }
}

impl rt::Destroy for AllocateInOldGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocateInOldGenerationAssembler) { AllocateInOldGenerationAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn WasmAllocateInYoungGeneration(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmAllocateInYoungGenerationAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmAllocateInYoungGeneration".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1527,
        );
        assembler.emit_builtin_prolog(builtin::WasmAllocateInYoungGeneration);
        assembler.generate_wasm_allocate_in_young_generation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInYoungGenerationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(WasmAllocateInYoungGenerationAssembler, base: CodeStubAssembler);

impl WasmAllocateInYoungGenerationAssembler {
    pub unsafe fn generate_wasm_allocate_in_young_generation_impl(&self) {
        let requested_size = self.unchecked_parameter(AllocateDescriptorParameterIndices::RequestedSize);
        self.fast_check(self.is_valid_positive_smi(requested_size));
        let allocation_flags = self.smi_constant_smi(Smi::from_int(AllocationAlignment::TaggedAligned as i32));
        self.tail_call_runtime_with_2_args_2::<Smi, Smi>(
            FunctionId::AllocateInYoungGeneration,
            TNode::from_t_node_smi(self.no_context_constant()),
            self.smi_from_int_ptr(requested_size),
            allocation_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for WasmAllocateInYoungGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInYoungGenerationAssembler) {
        WasmAllocateInYoungGenerationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn WasmAllocateInOldGeneration(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmAllocateInOldGenerationAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmAllocateInOldGeneration".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1536,
        );
        assembler.emit_builtin_prolog(builtin::WasmAllocateInOldGeneration);
        assembler.generate_wasm_allocate_in_old_generation_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInOldGenerationAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(WasmAllocateInOldGenerationAssembler, base: CodeStubAssembler);

impl WasmAllocateInOldGenerationAssembler {
    pub unsafe fn generate_wasm_allocate_in_old_generation_impl(&self) {
        let requested_size = self.unchecked_parameter(AllocateDescriptorParameterIndices::RequestedSize);
        self.fast_check(self.is_valid_positive_smi(requested_size));
        let runtime_flags = self.smi_constant_smi(Smi::from_int(AllocationAlignment::TaggedAligned as i32));
        self.tail_call_runtime_with_2_args_2::<Smi, Smi>(
            FunctionId::AllocateInOldGeneration,
            TNode::from_t_node_smi(self.no_context_constant()),
            self.smi_from_int_ptr(requested_size),
            runtime_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for WasmAllocateInOldGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInOldGenerationAssembler) {
        WasmAllocateInOldGenerationAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn WasmAllocateInSharedHeap(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = WasmAllocateInSharedHeapAssembler::construct(state));
        state.set_initial_debug_information(
            c"WasmAllocateInSharedHeap".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1545,
        );
        assembler.emit_builtin_prolog(builtin::WasmAllocateInSharedHeap);
        assembler.generate_wasm_allocate_in_shared_heap_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInSharedHeapAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(WasmAllocateInSharedHeapAssembler, base: CodeStubAssembler);

impl WasmAllocateInSharedHeapAssembler {
    pub unsafe fn generate_wasm_allocate_in_shared_heap_impl(&self) {
        let requested_size = self.unchecked_parameter(WasmAllocateSharedDescriptorParameterIndices::RequestedSize);
        let alignment = self.parameter(
            WasmAllocateSharedDescriptorParameterIndices::Alignment,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_824_VALUE.p() }),
        );
        self.fast_check(self.is_valid_positive_smi(requested_size));
        self.tail_call_runtime_with_2_args_2::<Smi, Smi>(
            FunctionId::AllocateInSharedHeap,
            TNode::from_t_node_smi(self.no_context_constant()),
            self.smi_from_int_ptr(requested_size),
            alignment,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: WasmAllocateSharedDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::parameter_2::<Smi>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(&self, index: WasmAllocateSharedDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(self, index as i32)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for WasmAllocateInSharedHeapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInSharedHeapAssembler) {
        WasmAllocateInSharedHeapAssembler::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AbortAssembler, base: CodeStubAssembler);

impl AbortAssembler {
    pub unsafe fn generate_abort_impl(&self) {
        let message_id = self.parameter(
            AbortDescriptorParameterIndices::MessageOrMessageId,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1786_VALUE.p() }),
        );
        self.tail_call_runtime_with_arg_2::<Smi>(
            FunctionId::Abort,
            TNode::from_t_node_smi(self.no_context_constant()),
            message_id,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn Abort(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AbortAssembler::construct(state));
        state.set_initial_debug_information(c"Abort".p(), c"../../src/builtins/builtins-internal-gen.cc".p(), 1554);
        assembler.emit_builtin_prolog(builtin::Abort);
        assembler.generate_abort_impl();
    }
}

impl AbortAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(&self, index: AbortDescriptorParameterIndices, loc: SourceLocation) -> TNode<Smi> {
        CodeAssembler::parameter_2::<Smi>(self, index as i32, loc)
    }
}

impl rt::Destroy for AbortAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortAssembler) { AbortAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortCSADcheckAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(AbortCSADcheckAssembler, base: CodeStubAssembler);

impl AbortCSADcheckAssembler {
    pub unsafe fn generate_abort_csa_dcheck_impl(&self) {
        let message = self.parameter(
            AbortDescriptorParameterIndices::MessageOrMessageId,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1479_VALUE.p() }),
        );
        self.tail_call_runtime_with_arg_2::<String>(
            FunctionId::AbortCSADcheck,
            TNode::from_t_node_smi(self.no_context_constant()),
            message,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AbortCSADcheck(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = AbortCSADcheckAssembler::construct(state));
        state.set_initial_debug_information(
            c"AbortCSADcheck".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1559,
        );
        assembler.emit_builtin_prolog(builtin::AbortCSADcheck);
        assembler.generate_abort_csa_dcheck_impl();
    }
}

impl AbortCSADcheckAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(&self, index: AbortDescriptorParameterIndices, loc: SourceLocation) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl rt::Destroy for AbortCSADcheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortCSADcheckAssembler) { AbortCSADcheckAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn CEntry_Return1_ArgvOnStack_NoBuiltinExit(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CEntry(masm.raw(), 1, ArgvMode::Stack, false, false);
    }

    pub unsafe fn CEntry_Return1_ArgvOnStack_BuiltinExit(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CEntry(masm.raw(), 1, ArgvMode::Stack, true, false);
    }

    pub unsafe fn CEntry_Return1_ArgvInRegister_NoBuiltinExit(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CEntry(masm.raw(), 1, ArgvMode::Register, false, false);
    }

    pub unsafe fn CEntry_Return2_ArgvOnStack_NoBuiltinExit(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CEntry(masm.raw(), 2, ArgvMode::Stack, false, false);
    }

    pub unsafe fn CEntry_Return2_ArgvInRegister_NoBuiltinExit(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CEntry(masm.raw(), 2, ArgvMode::Register, false, false);
    }

    pub unsafe fn WasmCEntry(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::CEntry(masm.raw(), 1, ArgvMode::Stack, false, true);
    }

    pub unsafe fn BaselineLeaveFrame(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        emit_return_baseline(masm);
    }

    pub unsafe fn MaglevOptimizeCodeOrTailCallOptimizedCodeSlot(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        masm.trap();
    }

    pub unsafe fn MaglevFunctionEntryStackCheck_WithoutNewTarget(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::MaglevFunctionEntryStackCheck(masm.raw(), false);
    }

    pub unsafe fn MaglevFunctionEntryStackCheck_WithNewTarget(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        Self::MaglevFunctionEntryStackCheck(masm.raw(), true);
    }

    /// ES6 [[Get]] operation.
    pub unsafe fn GetProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 [[Get]] operation.
        rt::object!(assembler = GetPropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"GetProperty".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1625,
        );
        assembler.emit_builtin_prolog(builtin::GetProperty);
        assembler.generate_get_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GetPropertyAssembler, base: CodeStubAssembler);

impl GetPropertyAssembler {
    pub unsafe fn generate_get_property_impl(&self) {
        let object = self.parameter::<JSAny>(
            GetPropertyDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1605_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            GetPropertyDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1213_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            GetPropertyDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1394_VALUE.p() }),
        );
        // TODO(duongn): consider tailcalling to GetPropertyWithReceiver(object,
        // object, key, OnNonExistent::ReturnUndefined).
        rt::object!(
            if_notfound =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            function_10<Name>,
            lookup_property_in_holder =
                function_10::<Name>::construct::<GetPropertyAssemblerGenerateGetPropertyImplClosure>(
                    GetPropertyAssemblerGenerateGetPropertyImplClosure { this_: self.p(), context }
                )
        );
        rt::object!(
            function_10<IntPtrT>,
            lookup_element_in_holder =
                function_10::<IntPtrT>::construct::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>(
                    GetPropertyAssemblerGenerateGetPropertyImplClosure_2 { this_: self.p() }
                )
        );
        self.try_prototype_chain_lookup(
            object,
            object,
            key,
            lookup_property_in_holder,
            lookup_element_in_holder,
            if_notfound,
            if_slow,
            if_proxy,
            false,
        );
        self.bind(if_notfound);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(if_slow);
        self.tail_call_runtime_function_id::<JSAny>(
            FunctionId::GetProperty,
            TNode::from_t_node_context(context),
            object,
            key,
        );
        self.bind(if_proxy);
        // Convert the {key} to a Name first.
        let name =
            self.call_builtin_with_arg::<Object, Object>(builtin::ToName, TNode::from_t_node_context(context), key);
        // The {object} is a JSProxy instance, look up the {name} on it, passing
        // {object} both as receiver and holder. If {name} is absent we can safely
        // return undefined from here.
        self.tail_call_builtin_with_4_args::<JSAny, Object, JSAny, Smi>(
            builtin::ProxyGetProperty,
            TNode::from_t_node_context(context),
            object,
            name,
            object,
            self.smi_constant_on_non_existent(OnNonExistent::ReturnUndefined),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssemblerGenerateGetPropertyImplClosure {
    pub this_: Ptr<GetPropertyAssembler>,
    pub context: TNode<Context>,
}

impl GetPropertyAssemblerGenerateGetPropertyImplClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        receiver: TNode<JSAnyNotSmi>,
        holder: TNode<JSAnyNotSmi>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        unique_name: TNode<Name>,
        next_holder: Ptr<CodeAssemblerLabel>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            if_found =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // If we get here then it's guaranteed that |object| (and thus the
        // |receiver|) is a JSReceiver.
        self.this_.try_get_own_property(
            self.context,
            TNode::from_t_node_js_any_not_smi(receiver),
            cast_2!(self, holder, JSAnyNotSmi, JSReceiver),
            holder_map,
            holder_instance_type,
            unique_name,
            if_found,
            var_value,
            next_holder,
            if_bailout,
            ExpectedReceiverMode::ExpectingJSReceiver,
        );
        self.this_.bind(if_found);
        self.this_.return_(var_value.value());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssemblerGenerateGetPropertyImplClosure_2 {
    pub this_: Ptr<GetPropertyAssembler>,
}

impl GetPropertyAssemblerGenerateGetPropertyImplClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        receiver: TNode<JSAnyNotSmi>,
        holder: TNode<JSAnyNotSmi>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        next_holder: Ptr<CodeAssemblerLabel>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            if_found =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.try_get_own_element(
            TNode::from_t_node_js_any_not_smi(holder),
            holder_map,
            holder_instance_type,
            index,
            if_found,
            var_value,
            next_holder,
            if_bailout,
        );
        self.this_.bind(if_found);
        self.this_.return_(var_value.value());
    }
}

impl GetPropertyAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 [[Get]] operation.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: GetPropertyDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // ES6 [[Get]] operation.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for GetPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertyAssembler) { GetPropertyAssembler::destroy(&*this) }
}

impl Generate {
    /// ES6 [[Get]] operation with Receiver.
    pub unsafe fn GetPropertyWithReceiver(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 [[Get]] operation with Receiver.
        rt::object!(assembler = GetPropertyWithReceiverAssembler::construct(state));
        state.set_initial_debug_information(
            c"GetPropertyWithReceiver".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1687,
        );
        assembler.emit_builtin_prolog(builtin::GetPropertyWithReceiver);
        assembler.generate_get_property_with_receiver_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GetPropertyWithReceiverAssembler, base: CodeStubAssembler);

impl GetPropertyWithReceiverAssembler {
    pub unsafe fn generate_get_property_with_receiver_impl(&self) {
        let object = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1043_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1488_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_614_VALUE.p() }),
        );
        let receiver = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1431_VALUE.p() }),
        );
        let on_non_existent = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::OnNonExistent,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_350_VALUE.p() }),
        );
        rt::object!(
            if_notfound =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            function_10<Name>,
            lookup_property_in_holder = function_10::<Name>::construct::<
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
            >(
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure { this_: self.p(), context }
            )
        );
        rt::object!(
            function_10<IntPtrT>,
            lookup_element_in_holder = function_10::<IntPtrT>::construct::<
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
            >(
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 { this_: self.p() }
            )
        );
        self.try_prototype_chain_lookup(
            receiver,
            object,
            key,
            lookup_property_in_holder,
            lookup_element_in_holder,
            if_notfound,
            if_slow,
            if_proxy,
            false,
        );
        self.bind(if_notfound);
        rt::object!(
            throw_reference_error =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_object(on_non_existent),
                TNode::from_t_node_smi(self.smi_constant_on_non_existent(OnNonExistent::ThrowReferenceError)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1845_VALUE.p() }),
            )),
            throw_reference_error,
            GotoHint::None,
        );
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
        self.bind(throw_reference_error);
        self.return_(self.call_runtime_with_arg::<Object>(
            FunctionId::ThrowReferenceError,
            TNode::from_t_node_context(context),
            key,
        ));
        self.bind(if_slow);
        self.tail_call_runtime_js_any_js_any(
            FunctionId::GetPropertyWithReceiver,
            TNode::from_t_node_context(context),
            object,
            key,
            receiver,
            on_non_existent,
        );
        self.bind(if_proxy);
        // Convert the {key} to a Name first.
        let name = cast!(
            self,
            self.call_builtin_with_arg::<Object, Object>(builtin::ToName, TNode::from_t_node_context(context), key),
            Object,
            Name
        );
        // Proxy cannot handle private symbol so bailout.
        self.goto_if(
            TNode::from_t_node(
                self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(TNode::from_t_node_name(name)),
            ),
            if_slow,
            GotoHint::None,
        );
        // The {object} is a JSProxy instance, look up the {name} on it, passing
        // {object} both as receiver and holder. If {name} is absent we can safely
        // return undefined from here.
        self.tail_call_builtin_with_4_args::<JSAny, Name, JSAny, Object>(
            builtin::ProxyGetProperty,
            TNode::from_t_node_context(context),
            object,
            name,
            receiver,
            on_non_existent,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure {
    pub this_: Ptr<GetPropertyWithReceiverAssembler>,
    pub context: TNode<Context>,
}

impl GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        receiver: TNode<JSAnyNotSmi>,
        holder: TNode<JSAnyNotSmi>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        unique_name: TNode<Name>,
        next_holder: Ptr<CodeAssemblerLabel>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            if_found =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.try_get_own_property(
            self.context,
            TNode::from_t_node_js_any_not_smi(receiver),
            cast_2!(self, holder, JSAnyNotSmi, JSReceiver),
            holder_map,
            holder_instance_type,
            unique_name,
            if_found,
            var_value,
            next_holder,
            if_bailout,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        self.this_.bind(if_found);
        self.this_.return_(var_value.value());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 {
    pub this_: Ptr<GetPropertyWithReceiverAssembler>,
}

impl GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        receiver: TNode<JSAnyNotSmi>,
        holder: TNode<JSAnyNotSmi>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        next_holder: Ptr<CodeAssemblerLabel>,
        if_bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            if_found =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.try_get_own_element(
            TNode::from_t_node_js_any_not_smi(holder),
            holder_map,
            holder_instance_type,
            index,
            if_found,
            var_value,
            next_holder,
            if_bailout,
        );
        self.this_.bind(if_found);
        self.this_.return_(var_value.value());
    }
}

impl GetPropertyWithReceiverAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 [[Get]] operation with Receiver.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_8,
        loc: SourceLocation,
    ) -> TNode<T> {
        // ES6 [[Get]] operation with Receiver.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for GetPropertyWithReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertyWithReceiverAssembler) { GetPropertyWithReceiverAssembler::destroy(&*this) }
}

impl Generate {
    /// ES6 [[Set]] operation.
    pub unsafe fn SetProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 [[Set]] operation.
        rt::object!(assembler = SetPropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"SetProperty".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1760,
        );
        assembler.emit_builtin_prolog(builtin::SetProperty);
        assembler.generate_set_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPropertyAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SetPropertyAssembler, base: CodeStubAssembler);

impl SetPropertyAssembler {
    pub unsafe fn generate_set_property_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1177_VALUE.p() }),
        );
        let receiver = self.parameter::<JSAny>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1381_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_21::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_661_VALUE.p() }),
        );
        KeyedStoreGenericGenerator::set_property(self.state(), context, receiver, key, value, LanguageMode::Strict);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_21,
        loc: SourceLocation,
    ) -> TNode<T> {
        // ES6 [[Set]] operation.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 [[Set]] operation.
    }
}

impl rt::Destroy for SetPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPropertyAssembler) { SetPropertyAssembler::destroy(&*this) }
}

impl Generate {
    /// ES6 CreateDataProperty(), specialized for the case where objects are still
    /// being initialized, and have not yet been made accessible to the user. Thus,
    /// any operation here should be unobservable until after the object has been
    /// returned.
    pub unsafe fn CreateDataProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // ES6 CreateDataProperty(), specialized for the case where objects are still
        // being initialized, and have not yet been made accessible to the user. Thus,
        // any operation here should be unobservable until after the object has been
        // returned.
        rt::object!(assembler = CreateDataPropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"CreateDataProperty".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1774,
        );
        assembler.emit_builtin_prolog(builtin::CreateDataProperty);
        assembler.generate_create_data_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateDataPropertyAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(CreateDataPropertyAssembler, base: CodeStubAssembler);

impl CreateDataPropertyAssembler {
    pub unsafe fn generate_create_data_property_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1824_VALUE.p() }),
        );
        let receiver = self.parameter::<JSObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1272_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1763_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_850_VALUE.p() }),
        );
        KeyedStoreGenericGenerator::create_data_property(self.state(), context, receiver, key, value);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // ES6 CreateDataProperty(), specialized for the case where objects are still
        // being initialized, and have not yet been made accessible to the user. Thus,
        // any operation here should be unobservable until after the object has been
        // returned.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_17,
        loc: SourceLocation,
    ) -> TNode<T> {
        // ES6 CreateDataProperty(), specialized for the case where objects are still
        // being initialized, and have not yet been made accessible to the user. Thus,
        // any operation here should be unobservable until after the object has been
        // returned.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for CreateDataPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateDataPropertyAssembler) { CreateDataPropertyAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn FindNonDefaultConstructorOrConstruct(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = FindNonDefaultConstructorOrConstructAssembler::construct(state));
        state.set_initial_debug_information(
            c"FindNonDefaultConstructorOrConstruct".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1784,
        );
        assembler.emit_builtin_prolog(builtin::FindNonDefaultConstructorOrConstruct);
        assembler.generate_find_non_default_constructor_or_construct_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(FindNonDefaultConstructorOrConstructAssembler, base: CodeStubAssembler);

impl FindNonDefaultConstructorOrConstructAssembler {
    pub unsafe fn generate_find_non_default_constructor_or_construct_impl(&self) {
        let this_function = self.parameter::<JSFunction>(
            FindNonDefaultConstructorOrConstructDescriptorParameterIndices::ThisFunction,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1049_VALUE.p() }),
        );
        let new_target = self.parameter::<Object>(
            FindNonDefaultConstructorOrConstructDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1771_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            FindNonDefaultConstructorOrConstructDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1270_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            constructor = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            found_default_base_ctor = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                constructor.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            found_something_else = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                constructor.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.find_non_default_constructor(this_function, constructor, found_default_base_ctor, found_something_else);
        self.bind(found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let instance = self.call_builtin_with_2_args::<Object, Object, Object>(
            builtin::FastNewObject,
            TNode::from_t_node_context(context),
            constructor.value(),
            new_target,
        );
        self.return_with_value2(TNode::from_t_node_true_read_only(self.true_constant()), instance);
        self.bind(found_something_else);
        // Not a base ctor (or bailed out).
        self.return_with_value2(TNode::from_t_node_false_read_only(self.false_constant()), constructor.value());
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: FindNonDefaultConstructorOrConstructDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for FindNonDefaultConstructorOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindNonDefaultConstructorOrConstructAssembler) {
        FindNonDefaultConstructorOrConstructAssembler::destroy(&*this)
    }
}

impl Generate {
    /// Dispatcher for different implementations of the [[GetOwnProperty]] internal
    /// method, returning a PropertyDescriptorObject (a Struct representation of the
    /// spec PropertyDescriptor concept)
    pub unsafe fn GetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Dispatcher for different implementations of the [[GetOwnProperty]] internal
        // method, returning a PropertyDescriptorObject (a Struct representation of the
        // spec PropertyDescriptor concept)
        rt::object!(assembler = GetOwnPropertyDescriptorAssembler::construct(state));
        state.set_initial_debug_information(
            c"GetOwnPropertyDescriptor".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1814,
        );
        assembler.emit_builtin_prolog(builtin::GetOwnPropertyDescriptor);
        assembler.generate_get_own_property_descriptor_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetOwnPropertyDescriptorAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(GetOwnPropertyDescriptorAssembler, base: CodeStubAssembler);

impl GetOwnPropertyDescriptorAssembler {
    pub unsafe fn generate_get_own_property_descriptor_impl(&self) {
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_41::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1942_VALUE.p() }),
        );
        let receiver = self.parameter::<JSReceiver>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_41::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_523_VALUE.p() }),
        );
        let key = self.parameter::<Name>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_41::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1821_VALUE.p() }),
        );
        rt::object!(
            call_runtime =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let map = self.load_map(TNode::from_t_node_js_receiver(receiver));
        let instance_type = self.load_map_instance_type(map);
        self.goto_if(
            TNode::from_t_node(self.is_special_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            call_runtime,
            GotoHint::None,
        );
        self.tail_call_builtin_with_2_args::<JSReceiver, Name>(
            builtin::OrdinaryGetOwnPropertyDescriptor,
            TNode::from_t_node_context(context),
            receiver,
            key,
        );
        self.bind(call_runtime);
        self.tail_call_runtime_with_2_args_2::<JSReceiver, Name>(
            FunctionId::GetOwnPropertyDescriptorObject,
            TNode::from_t_node_context(context),
            receiver,
            key,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // Dispatcher for different implementations of the [[GetOwnProperty]] internal
        // method, returning a PropertyDescriptorObject (a Struct representation of the
        // spec PropertyDescriptor concept)
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_41,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Dispatcher for different implementations of the [[GetOwnProperty]] internal
        // method, returning a PropertyDescriptorObject (a Struct representation of the
        // spec PropertyDescriptor concept)
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for GetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetOwnPropertyDescriptorAssembler) {
        GetOwnPropertyDescriptorAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn CheckMaglevType(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = CheckMaglevTypeAssembler::construct(state));
        state.set_initial_debug_information(
            c"CheckMaglevType".p(),
            c"../../src/builtins/builtins-internal-gen.cc".p(),
            1833,
        );
        assembler.emit_builtin_prolog(builtin::CheckMaglevType);
        assembler.generate_check_maglev_type_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMaglevTypeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(CheckMaglevTypeAssembler, base: CodeStubAssembler);

impl CheckMaglevTypeAssembler {
    pub unsafe fn generate_check_maglev_type_impl(&self) {
        let mut object = self.parameter::<Object>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_178_VALUE.p() }),
        );
        let mut expected_type_smi = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_39::Type,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_853_VALUE.p() }),
        );
        let mut expected_type = self.smi_to_int32(expected_type_smi);
        rt::object!(
            is_smi = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_heap_number =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_string =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_symbol =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_big_int =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_oddball =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_context =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_js_receiver =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            is_other_heap_object =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))), is_smi, GotoHint::None);
        let heap_object = cast!(self, object, Object, HeapObject);
        let map = self.load_map(heap_object);
        let instance_type = self.load_map_instance_type(map);
        let bit_field = self.load_map_bit_field(map);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint16_t(instance_type),
                TNode::from_t_node_int32_t(self.int32_constant(instance_types::HEAP_NUMBER_TYPE as i32)),
            )),
            is_heap_number,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.int32_less_than(
                TNode::from_t_node_uint16_t(instance_type),
                TNode::from_t_node_int32_t(self.int32_constant(instance_types::FIRST_NONSTRING_TYPE as i32)),
            )),
            is_string,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint16_t(instance_type),
                TNode::from_t_node_int32_t(self.int32_constant(instance_types::SYMBOL_TYPE as i32)),
            )),
            is_symbol,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint16_t(instance_type),
                TNode::from_t_node_int32_t(self.int32_constant(instance_types::BIGINT_TYPE as i32)),
            )),
            is_big_int,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint16_t(instance_type),
                TNode::from_t_node_int32_t(self.int32_constant(instance_types::ODDBALL_TYPE as i32)),
            )),
            is_oddball,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_in_range_instance_type(
                TNode::from_t_node_uint16_t(instance_type),
                instance_types::FIRST_CONTEXT_TYPE,
                instance_types::LAST_CONTEXT_TYPE,
            )),
            is_context,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_js_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            is_js_receiver,
            GotoHint::None,
        );
        self.goto(is_other_heap_object);
        let check_type = {
            let expected_type = expected_type.p();
            let object = object.p();
            let expected_type_smi = expected_type_smi.p();
            move |actual_type: NodeType| {
                // The actual type is accurate (only 1 bit set) unless it's a string (see
                // TODO below).
                // DCHECK_IMPLIES(actual_type != maglev::NodeType::kString, std::popcount(static_cast<unsigned>(actual_type))
                //     == 1);
                let actual_type_int32 = TNode::<Word32T>::from_t_node_int32_t(self.int32_constant(actual_type as i32));
                self.goto_if(
                    TNode::from_t_node(self.word32_not_equal(
                        self.word32_and_2_word32_ts(TNode::from_t_node_int32_t(*expected_type), actual_type_int32),
                        TNode::from_t_node_int32_t(self.int32_constant(0)),
                    )),
                    done,
                    GotoHint::None,
                );
                self.print_str(c"CheckMaglevType failed".p());
                self.print(TNode::from_t_node_object(*object));
                self.print_str_with_tagged_value(c"Expected type: ".p(), TNode::from_t_node_smi(*expected_type_smi));
                self.print_str_with_tagged_value(
                    c"Actual type: ".p(),
                    TNode::from_t_node_smi(self.smi_constant_smi(Smi::from_enum_node_type(actual_type))),
                );
                self.unreachable();
            }
        };
        self.bind(is_smi);
        check_type(node_type::SMI);
        self.bind(is_heap_number);
        check_type(node_type::HEAP_NUMBER);
        self.bind(is_string);
        // TODO(477184397): Check String subtypes
        check_type(node_type::STRING);
        self.bind(is_symbol);
        check_type(node_type::SYMBOL);
        self.bind(is_big_int);
        check_type(node_type::BIGINT);
        self.bind(is_oddball);
        {
            rt::object!(
                is_null =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_undefined =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(object),
                    TNode::from_t_node_null_read_only(self.null_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1906_VALUE.p() }),
                )),
                is_null,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(object),
                    TNode::from_t_node_undefined_read_only(self.undefined_constant()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_275_VALUE.p() }),
                )),
                is_undefined,
                GotoHint::None,
            );
            check_type(node_type::BOOLEAN);
            self.bind(is_null);
            check_type(node_type::NULL);
            self.bind(is_undefined);
            check_type(node_type::UNDEFINED);
        }
        self.bind(is_context);
        check_type(node_type::CONTEXT);
        self.bind(is_js_receiver);
        {
            rt::object!(
                is_js_array =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_js_data_view =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_primitive_wrapper =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_js_function =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_string_wrapper =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_other_callable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_js_generator_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint16_t(instance_type),
                    TNode::from_t_node_int32_t(self.int32_constant(instance_types::JS_ARRAY_TYPE as i32)),
                )),
                is_js_array,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint16_t(instance_type),
                    TNode::from_t_node_int32_t(self.int32_constant(instance_types::JS_DATA_VIEW_TYPE as i32)),
                )),
                is_js_data_view,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint16_t(instance_type),
                    TNode::from_t_node_int32_t(self.int32_constant(instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32)),
                )),
                is_primitive_wrapper,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_uint16_t(instance_type),
                    TNode::from_t_node_int32_t(self.int32_constant(instance_types::JS_GENERATOR_OBJECT_TYPE as i32)),
                )),
                is_js_generator_object,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_in_range_instance_type(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::FIRST_JS_FUNCTION_TYPE,
                    instance_types::LAST_JS_FUNCTION_TYPE,
                )),
                is_js_function,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_set_word32_with_mask(
                    TNode::from_t_node_int32_t(bit_field),
                    BitField::<bool, 0, 1, u8>::MASK_BOOL as u32,
                )),
                is_other_callable,
                GotoHint::None,
            );
            check_type(node_type::OTHER_JS_RECEIVER);
            self.bind(is_js_array);
            check_type(node_type::JS_ARRAY);
            self.bind(is_js_data_view);
            check_type(node_type::JS_DATA_VIEW);
            self.bind(is_primitive_wrapper);
            {
                let kind = self.load_map_elements_kind(map);
                rt::object!(
                    check_wrapper = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_int32_t(kind),
                        TNode::from_t_node_int32_t(
                            self.int32_constant(ElementsKind::FAST_STRING_WRAPPER_ELEMENTS as i32),
                        ),
                    )),
                    is_string_wrapper,
                    GotoHint::None,
                );
                self.goto_if(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_int32_t(kind),
                        TNode::from_t_node_int32_t(
                            self.int32_constant(ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS as i32),
                        ),
                    )),
                    is_string_wrapper,
                    GotoHint::None,
                );
                self.goto(check_wrapper);
                self.bind(check_wrapper);
                check_type(node_type::OTHER_JS_RECEIVER);
            }
            self.bind(is_js_function);
            check_type(node_type::JS_FUNCTION);
            self.bind(is_string_wrapper);
            check_type(node_type::STRING_WRAPPER);
            self.bind(is_js_generator_object);
            check_type(node_type::JS_GENERATOR_OBJECT);
            self.bind(is_other_callable);
            check_type(node_type::OTHER_CALLABLE);
        }
        self.bind(is_other_heap_object);
        check_type(node_type::OTHER_HEAP_OBJECT);
        self.bind(done);
        self.return_(object);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_39,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for CheckMaglevTypeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckMaglevTypeAssembler) { CheckMaglevTypeAssembler::destroy(&*this) }
}
