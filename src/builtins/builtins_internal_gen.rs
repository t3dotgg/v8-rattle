// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-internal-gen.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_10, function_2, function_91, function_92};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::utility::make_pair;
use crate::src::base::bit_field::BitFieldBool0U8;
use crate::src::base::flags::{Flags, FlagsPropertyHandlerFlags};
use crate::src::baseline::baseline::emit_return_baseline;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::{Builtins, Generate};
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21,
};
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1025_VALUE, SOURCE_LOCATION_IMPL_1029_VALUE, SOURCE_LOCATION_IMPL_1055_VALUE,
    SOURCE_LOCATION_IMPL_1060_VALUE, SOURCE_LOCATION_IMPL_1102_VALUE, SOURCE_LOCATION_IMPL_1106_VALUE,
    SOURCE_LOCATION_IMPL_114_VALUE, SOURCE_LOCATION_IMPL_1174_VALUE, SOURCE_LOCATION_IMPL_1190_VALUE,
    SOURCE_LOCATION_IMPL_1215_VALUE, SOURCE_LOCATION_IMPL_1219_VALUE, SOURCE_LOCATION_IMPL_1249_VALUE,
    SOURCE_LOCATION_IMPL_1264_VALUE, SOURCE_LOCATION_IMPL_1277_VALUE, SOURCE_LOCATION_IMPL_1310_VALUE,
    SOURCE_LOCATION_IMPL_1311_VALUE, SOURCE_LOCATION_IMPL_1320_VALUE, SOURCE_LOCATION_IMPL_1364_VALUE,
    SOURCE_LOCATION_IMPL_1369_VALUE, SOURCE_LOCATION_IMPL_1377_VALUE, SOURCE_LOCATION_IMPL_1427_VALUE,
    SOURCE_LOCATION_IMPL_144_VALUE, SOURCE_LOCATION_IMPL_1460_VALUE, SOURCE_LOCATION_IMPL_1490_VALUE,
    SOURCE_LOCATION_IMPL_1535_VALUE, SOURCE_LOCATION_IMPL_1537_VALUE, SOURCE_LOCATION_IMPL_1550_VALUE,
    SOURCE_LOCATION_IMPL_1610_VALUE, SOURCE_LOCATION_IMPL_1612_VALUE, SOURCE_LOCATION_IMPL_1613_VALUE,
    SOURCE_LOCATION_IMPL_1638_VALUE, SOURCE_LOCATION_IMPL_1671_VALUE, SOURCE_LOCATION_IMPL_1701_VALUE,
    SOURCE_LOCATION_IMPL_1764_VALUE, SOURCE_LOCATION_IMPL_1855_VALUE, SOURCE_LOCATION_IMPL_1941_VALUE,
    SOURCE_LOCATION_IMPL_1960_VALUE, SOURCE_LOCATION_IMPL_1987_VALUE, SOURCE_LOCATION_IMPL_1999_VALUE,
    SOURCE_LOCATION_IMPL_2003_VALUE, SOURCE_LOCATION_IMPL_243_VALUE, SOURCE_LOCATION_IMPL_251_VALUE,
    SOURCE_LOCATION_IMPL_28_VALUE, SOURCE_LOCATION_IMPL_299_VALUE, SOURCE_LOCATION_IMPL_379_VALUE,
    SOURCE_LOCATION_IMPL_39_VALUE, SOURCE_LOCATION_IMPL_434_VALUE, SOURCE_LOCATION_IMPL_472_VALUE,
    SOURCE_LOCATION_IMPL_482_VALUE, SOURCE_LOCATION_IMPL_521_VALUE, SOURCE_LOCATION_IMPL_527_VALUE,
    SOURCE_LOCATION_IMPL_53_VALUE, SOURCE_LOCATION_IMPL_552_VALUE, SOURCE_LOCATION_IMPL_556_VALUE,
    SOURCE_LOCATION_IMPL_584_VALUE, SOURCE_LOCATION_IMPL_612_VALUE, SOURCE_LOCATION_IMPL_638_VALUE,
    SOURCE_LOCATION_IMPL_63_VALUE, SOURCE_LOCATION_IMPL_664_VALUE, SOURCE_LOCATION_IMPL_698_VALUE,
    SOURCE_LOCATION_IMPL_6_VALUE, SOURCE_LOCATION_IMPL_718_VALUE, SOURCE_LOCATION_IMPL_784_VALUE,
    SOURCE_LOCATION_IMPL_785_VALUE, SOURCE_LOCATION_IMPL_828_VALUE, SOURCE_LOCATION_IMPL_846_VALUE,
    SOURCE_LOCATION_IMPL_919_VALUE, SOURCE_LOCATION_IMPL_927_VALUE, SOURCE_LOCATION_IMPL_936_VALUE,
    SOURCE_LOCATION_IMPL_993_VALUE, SOURCE_LOCATION_IMPL_999_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_NAME,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubArguments, CodeStubAssembler, ExpectedReceiverMode, HasPropertyLookupMode,
    IndexAdvanceMode, LookupMode, SameValueMode, SlackTrackingMode, extract_fixed_array_flag,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2, bind_3, bind_4};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    AbortDescriptorParameterIndices, AllocateDescriptorParameterIndices,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices, ArrayIncludesHoleyDoublesDescriptorParameterIndices_17,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_19, ArrayIncludesHoleyDoublesDescriptorParameterIndices_27,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_36, ArrayIncludesHoleyDoublesDescriptorParameterIndices_37,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_38, ArrayIncludesHoleyDoublesDescriptorParameterIndices_46,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_57, ArrayIncludesHoleyDoublesDescriptorParameterIndices_66,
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
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, JSDispatchHandleT, MachineTypeOfExternalReference, MachineTypeOf_2,
    PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, TNodeFixedArrayForInEnumeratorHolder,
    Uint32T, Word32T, WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    AllocationAlignment, ArgvMode, BranchHint, GotoHint, IsolateMarkingFlag, LANGUAGE_MODE_SIZE, LanguageMode,
    PropertiesEnumerationMode, SYSTEM_POINTER_SIZE_LOG2, SaveFPRegsMode, TAGGED_SIZE_LOG2, js_parameter_count,
    kDontAdaptArgumentsSentinel,
};
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, CodeAssemblerVariable, MessageWithSourceLocation, Parameter, TypedCodeAssemblerVariable,
    cast_2,
};
use crate::src::copies::base::flags::bitor;
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::base::basic_slot_set::{
    BITS_PER_CELL, BITS_PER_CELL_LOG2, BasicSlotSet, CELLS_PER_BUCKET, NUM_BUCKETS_SIZE,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::ic::accessor_assembler::AccessorAssembler;
use crate::src::ic::keyed_store_generic::KeyedStoreGenericGenerator;
use crate::src::logging::counters::Counters;
use crate::src::maglev::maglev_node_type::{NodeType, node_type};
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackVector, UpdateFeedbackMode};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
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
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::union::{
    UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionMapTheHole, UnionObject,
    UnionPropertyArrayFixedArrayBase,
};
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;

impl Generate {
    // -----------------------------------------------------------------------------
    // TurboFan support builtins.

    pub unsafe fn CopyFastSmiOrObjectElements(state: *mut CodeAssemblerState) {
        // -----------------------------------------------------------------------------
        // TurboFan support builtins.

        rt::object!(assembler = CopyFastSmiOrObjectElementsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CopyFastSmiOrObjectElements".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            37,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::CopyFastSmiOrObjectElements,
        );
        CopyFastSmiOrObjectElementsAssembler::generate_copy_fast_smi_or_object_elements_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyFastSmiOrObjectElementsAssembler {
    pub base: CodeStubAssembler,
}

impl CopyFastSmiOrObjectElementsAssembler {
    pub unsafe fn generate_copy_fast_smi_or_object_elements_impl(this: *mut Self) {
        let js_object = Self::parameter(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_66::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1999_VALUE.p() }),
        );
        // Load the {object}s elements.
        let source =
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_base_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_object(js_object),
                    offset_of!(JSObject, elements) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let target = CodeStubAssembler::clone_fixed_array(
            this as *mut CodeStubAssembler,
            source,
            FlagsPropertyHandlerFlags::from_flag(extract_fixed_array_flag::FIXED_ARRAYS),
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(js_object),
            offset_of!(JSObject, elements) as i32,
            TNode::<Object>::from_t_node_fixed_array_base(target),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array_base(target),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // -----------------------------------------------------------------------------
        // TurboFan support builtins.
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_66,
        loc: SourceLocation,
    ) -> TNode<JSObject> {
        // -----------------------------------------------------------------------------
        // TurboFan support builtins.

        CodeAssembler::parameter_js_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CopyFastSmiOrObjectElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyFastSmiOrObjectElementsAssembler) {
        CopyFastSmiOrObjectElementsAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn GrowFastDoubleElements(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GrowFastDoubleElementsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GrowFastDoubleElements".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            49,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GrowFastDoubleElements);
        GrowFastDoubleElementsAssembler::generate_grow_fast_double_elements_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastDoubleElementsAssembler {
    pub base: CodeStubAssembler,
}

impl GrowFastDoubleElementsAssembler {
    pub unsafe fn generate_grow_fast_double_elements_impl(this: *mut Self) {
        let object = Self::parameter::<JSObject>(
            this,
            GrowArrayElementsDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_552_VALUE.p() }),
        );
        let key = Self::parameter::<Smi>(
            this,
            GrowArrayElementsDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1364_VALUE.p() }),
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let mut elements = CodeStubAssembler::load_elements(this as *mut CodeStubAssembler, object);
        elements = CodeStubAssembler::try_grow_elements_capacity(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(object),
            elements,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, key),
            runtime,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array_base(elements),
        );
        bind!(this, runtime);
        CodeAssembler::tail_call_runtime::<JSObject, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GrowArrayElements,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            object,
            key,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: GrowArrayElementsDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GrowFastDoubleElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowFastDoubleElementsAssembler) { GrowFastDoubleElementsAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn GrowFastSmiOrObjectElements(state: *mut CodeAssemblerState) {
        rt::object!(assembler = GrowFastSmiOrObjectElementsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GrowFastSmiOrObjectElements".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            64,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::GrowFastSmiOrObjectElements,
        );
        GrowFastSmiOrObjectElementsAssembler::generate_grow_fast_smi_or_object_elements_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowFastSmiOrObjectElementsAssembler {
    pub base: CodeStubAssembler,
}

impl GrowFastSmiOrObjectElementsAssembler {
    pub unsafe fn generate_grow_fast_smi_or_object_elements_impl(this: *mut Self) {
        let object = Self::parameter::<JSObject>(
            this,
            GrowArrayElementsDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1377_VALUE.p() }),
        );
        let key = Self::parameter::<Smi>(
            this,
            GrowArrayElementsDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_556_VALUE.p() }),
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let mut elements = CodeStubAssembler::load_elements(this as *mut CodeStubAssembler, object);
        elements = CodeStubAssembler::try_grow_elements_capacity(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_object(object),
            elements,
            ElementsKind::PACKED_ELEMENTS,
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, key),
            runtime,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array_base(elements),
        );
        bind!(this, runtime);
        CodeAssembler::tail_call_runtime::<JSObject, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GrowArrayElements,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            object,
            key,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: GrowArrayElementsDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GrowFastSmiOrObjectElementsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GrowFastSmiOrObjectElementsAssembler) {
        GrowFastSmiOrObjectElementsAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ReturnReceiver(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ReturnReceiverAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ReturnReceiver".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            79,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ReturnReceiver);
        ReturnReceiverAssembler::generate_return_receiver_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnReceiverAssembler {
    pub base: CodeStubAssembler,
}

impl ReturnReceiverAssembler {
    pub unsafe fn generate_return_receiver_impl(this: *mut Self) {
        let receiver = Self::parameter(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_53_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(receiver),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_126,
        loc: SourceLocation,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeAssembler::parameter_js_any(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for ReturnReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnReceiverAssembler) { ReturnReceiverAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn DebugBreakTrampoline(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DebugBreakTrampolineAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DebugBreakTrampoline".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            84,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::DebugBreakTrampoline);
        DebugBreakTrampolineAssembler::generate_debug_break_trampoline_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssembler {
    pub base: CodeStubAssembler,
}

impl DebugBreakTrampolineAssembler {
    pub unsafe fn generate_debug_break_trampoline_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1960_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_846_VALUE.p() }),
        );
        let arg_count = Self::unchecked_parameter::<Int32T>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSActualArgumentsCount,
        );
        let dispatch_handle = Self::unchecked_parameter::<JSDispatchHandleT>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSDispatchHandle,
        );
        let expected_parameter_count =
            CodeAssembler::dynamic_js_parameter_count(&raw mut (*this).base.base_code_assembler);
        let function = Self::parameter::<JSFunction>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21::JSTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1610_VALUE.p() }),
        );
        // Check break-at-entry flag on the debug info.
        let f = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::debug_break_at_entry_function(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let shared = <CodeAssemblerCheckedNode<Object, true>>::to_shared_function_info_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_function(function),
                    offset_of!(JSFunction, shared_function_info) as i32,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let result = <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_node::<ExternalReference, SharedFunctionInfo>(
                &raw mut (*this).base.base_code_assembler,
                f.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::AnyTagged()),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
                make_pair::<MachineType, TNode<SharedFunctionInfo>>(MachineType::TaggedPointer(), shared),
            ),
            rt::EMPTY.as_ptr(),
        ));
        let code: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_object(result),
                ),
                {
                    function_2::<TNode<Object>>::construct::<
                        DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure,
                    >(
                        t.p(),
                        DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure {
                            this_: this,
                            context,
                            function,
                        },
                    );
                    t.live()
                },
                {
                    function_2::<TNode<Object>>::construct::<
                        DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2,
                    >(
                        t_2.p(), DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2 { result }
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        CodeStubAssembler::tail_call_js_code_code(
            this as *mut CodeStubAssembler,
            CodeAssembler::trusted_cast::<Object>(
                &raw mut (*this).base.base_code_assembler,
                code,
                c"used in a call which will be checked via dispatch table".as_ptr(),
                rt::EMPTY.as_ptr(),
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
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure {
    pub this_: *mut DebugBreakTrampolineAssembler,
    pub context: TNode<Context>,
    pub function: TNode<JSFunction>,
}

impl DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> {
        CodeAssembler::call_runtime_object_function_id::<JSFunction, Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            FunctionId::DebugBreakAtEntry,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).function,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2 {
    pub result: TNode<Object>,
}

impl DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { (*this).result }
}

impl DebugBreakTrampolineAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_21,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for DebugBreakTrampolineAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DebugBreakTrampolineAssembler) { DebugBreakTrampolineAssembler::destroy(this) }
}

impl selftest_selection::Call<TNode<Object>, 0>
    for DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure::call(this)
    }
}

impl selftest_selection::Call<TNode<Object>, 0>
    for DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Object> {
        DebugBreakTrampolineAssemblerGenerateDebugBreakTrampolineImplClosure_2::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteBarrierCodeStubAssembler {
    pub base: CodeStubAssembler,
}

impl WriteBarrierCodeStubAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn is_marking(this: *mut Self) -> TNode<BoolT> {
        let is_marking_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::heap_is_marking_flag_address(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )),
        );
        CodeAssembler::word32_not_equal(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint8_t(CodeAssembler::load_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                is_marking_addr.to_node_ptr(),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                0,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_minor_marking(this: *mut Self) -> TNode<BoolT> {
        let is_marking_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::heap_is_marking_flag_address(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )),
        );
        CodeAssembler::word32_not_equal(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Int32T>::from_t_node_uint8_t(CodeAssembler::load_uint8_t(
                    &raw mut (*this).base.base_code_assembler,
                    is_marking_addr.to_node_ptr(),
                )),
                CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    IsolateMarkingFlag::LocalMinorMarking as i32,
                ),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                0,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_shared_space_isolate(this: *mut Self) -> TNode<BoolT> {
        let is_shared_space_isolate_addr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::is_shared_space_isolate_flag_address(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )),
        );
        CodeAssembler::word32_not_equal(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint8_t(CodeAssembler::load_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                is_shared_space_isolate_addr.to_node_ptr(),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                0,
            )),
        )
    }

    #[inline]
    pub unsafe fn uses_shared_heap(this: *mut Self) -> TNode<BoolT> {
        let uses_shared_heap_addr =
            CodeAssembler::isolate_field(&raw mut (*this).base.base_code_assembler, IsolateFieldId::UsesSharedHeapFlag);
        CodeAssembler::word32_not_equal(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint8_t(CodeAssembler::load_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                uses_shared_heap_addr.to_node_ptr(),
            )),
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                &raw mut (*this).base.base_code_assembler,
                0,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_unmarked(this: *mut Self, object: TNode<IntPtrT>) -> TNode<BoolT> {
        let mut cell = TNode::<IntPtrT>::new();
        let mut mask = TNode::<IntPtrT>::new();
        CodeStubAssembler::get_mark_bit(this as *mut CodeStubAssembler, object, &raw mut cell, &raw mut mask);
        // Marked only requires checking a single bit here.
        CodeAssembler::word_equal(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::word_and(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_int_ptr_t(&raw mut (*this).base.base_code_assembler, cell.to_node_ptr()),
                mask,
            )),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                0,
            )),
        )
    }

    #[inline]
    pub unsafe fn insert_into_remembered_set(
        this: *mut Self,
        object: TNode<IntPtrT>,
        slot: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
    ) {
        rt::object!(
            slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let chunk = CodeStubAssembler::memory_chunk_from_address(this as *mut CodeStubAssembler, object);
        let page = CodeStubAssembler::base_page_from_memory_chunk(this as *mut CodeStubAssembler, chunk);
        // Load address of SlotSet
        let slot_set = Self::load_slot_set(this, page, slow_path);
        let slot_offset = CodeAssembler::int_ptr_sub(&raw mut (*this).base.base_code_assembler, slot, chunk);
        let num_buckets_address = CodeAssembler::int_ptr_sub(
            &raw mut (*this).base.base_code_assembler,
            slot_set,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, NUM_BUCKETS_SIZE as isize),
        );
        let num_buckets = CodeAssembler::unchecked_cast::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::Pointer(),
                num_buckets_address.to_node_ptr(),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0).to_node_ptr(),
            ),
        );
        // Load bucket
        let bucket = Self::load_bucket(
            this,
            slot_set,
            TNode::<WordT>::from_t_node_int_ptr_t(slot_offset),
            num_buckets,
            slow_path,
        );
        // Update cell
        Self::set_bit_in_cell(this, bucket, TNode::<WordT>::from_t_node_int_ptr_t(slot_offset));
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        bind!(this, slow_path);
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::insert_remembered_set_function(),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type_node(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, page),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, slot_offset),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        bind!(this, next);
    }

    #[inline]
    pub unsafe fn load_slot_set(
        this: *mut Self,
        page: TNode<IntPtrT>,
        slow_path: *mut CodeAssemblerLabel,
    ) -> TNode<IntPtrT> {
        let slot_set = CodeAssembler::unchecked_cast::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::Pointer(),
                page.to_node_ptr(),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    MutablePage::slot_set_offset(RememberedSetType::OLD_TO_NEW),
                )
                .to_node_ptr(),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(slot_set),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            slow_path,
            GotoHint::None,
        );
        slot_set
    }

    #[inline]
    pub unsafe fn load_bucket(
        this: *mut Self,
        slot_set: TNode<IntPtrT>,
        slot_offset: TNode<WordT>,
        num_buckets: TNode<IntPtrT>,
        slow_path: *mut CodeAssemblerLabel,
    ) -> TNode<IntPtrT> {
        let bucket_index = CodeAssembler::word_shr_word_t_i32(
            &raw mut (*this).base.base_code_assembler,
            slot_offset,
            BasicSlotSet::<4>::BITS_PER_BUCKET_LOG2 + TAGGED_SIZE_LOG2,
        );
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeAssembler::int_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                bucket_index,
                TNode::<WordT>::from_t_node_int_ptr_t(num_buckets),
            ),
        );
        let bucket = CodeAssembler::unchecked_cast::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*this).base.base_code_assembler,
                MachineType::Pointer(),
                slot_set.to_node_ptr(),
                CodeAssembler::word_shl_word_t_i32(
                    &raw mut (*this).base.base_code_assembler,
                    bucket_index,
                    SYSTEM_POINTER_SIZE_LOG2,
                )
                .to_node_ptr(),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(bucket),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            slow_path,
            GotoHint::None,
        );
        bucket
    }

    #[inline]
    pub unsafe fn set_bit_in_cell(this: *mut Self, bucket: TNode<IntPtrT>, slot_offset: TNode<WordT>) {
        // Load cell value
        let cell_offset = CodeAssembler::word_and_word_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word_shr_word_t_i32(
                &raw mut (*this).base.base_code_assembler,
                slot_offset,
                BITS_PER_CELL_LOG2 + TAGGED_SIZE_LOG2 - BasicSlotSet::<4>::CELL_SIZE_BYTES_LOG2,
            ),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                ((CELLS_PER_BUCKET - 1) << BasicSlotSet::<4>::CELL_SIZE_BYTES_LOG2) as isize,
            )),
        );
        let cell_address = CodeAssembler::unchecked_cast_t_node::<WordT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::int_ptr_add_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(bucket),
                cell_offset,
            ),
        );
        let old_cell_value = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::load_int32_t(
                &raw mut (*this).base.base_code_assembler,
                cell_address.to_node_ptr(),
            )),
        );
        // Calculate new cell value
        let bit_index = CodeAssembler::word_and_word_t(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word_shr_word_t_i32(
                &raw mut (*this).base.base_code_assembler,
                slot_offset,
                TAGGED_SIZE_LOG2,
            ),
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                (BITS_PER_CELL - 1) as isize,
            )),
        );
        let new_cell_value = CodeAssembler::unchecked_cast_t_node::<IntPtrT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word_or(
                &raw mut (*this).base.base_code_assembler,
                old_cell_value,
                CodeAssembler::word_shl(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                    TNode::<IntegralT>::from_t_node_word_t(bit_index),
                ),
            ),
        );
        // Update cell value
        CodeAssembler::store_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            MachineRepresentation::Word32,
            cell_address.to_node_ptr(),
            CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, new_cell_value).to_node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn write_barrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        rt::object!(
            marking_is_on = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            marking_is_off = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let slot = CodeAssembler::unchecked_parameter::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            WriteBarrierDescriptorParameterIndices::SlotAddress as i32,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::is_marking(this)),
            marking_is_on,
            marking_is_off,
            BranchHint::None,
        );
        bind!(this, marking_is_off);
        Self::generational_or_shared_barrier_slow(this, slot, next, fp_mode);
        bind!(this, marking_is_on);
        Self::write_barrier_during_marking(this, slot, next, fp_mode);
        bind!(this, next);
    }

    #[inline]
    pub unsafe fn trusted_pointer_write_barrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        // For this barrier, the slot contains an index into a pointer table and not
        // directly a pointer to a HeapObject. Further, the slot address is tagged
        // with the indirect pointer tag of the slot, so it cannot directly be
        // dereferenced but needs to be decoded first.
        let slot = CodeAssembler::unchecked_parameter::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            TrustedPointerWriteBarrierDescriptorParameterIndices::SlotAddress as i32,
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TrustedPointerWriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        let tag = CodeAssembler::unchecked_parameter::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            TrustedPointerWriteBarrierDescriptorParameterIndices::TrustedPointerTag as i32,
        );
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::write_barrier_trusted_pointer_marking_from_code_function(),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type::<IntPtrT, IntPtrT, IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, object),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, slot),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, tag),
        );
    }

    #[inline]
    pub unsafe fn generational_or_shared_barrier_slow(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        // When incremental marking is not on, the fast and out-of-line fast path of
        // the write barrier already checked whether we need to run the generational
        // or shared barrier slow path.
        rt::object!(
            generational_barrier = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            shared_barrier = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let value = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(CodeAssembler::load_heap_object(
                &raw mut (*this).base.base_code_assembler,
                slot.to_node_ptr(),
            )),
        );
        Self::in_young_generation(this, value, generational_barrier, shared_barrier);
        bind!(this, generational_barrier);
        if !FlagValues::STICKY_MARK_BITS.to_bool() {}
        Self::generational_barrier_slow(this, slot, next, fp_mode);
        // TODO(333906585): With sticky-mark bits and without the shared barrier
        // support, we actually never jump here. Don't put it under the flag though,
        // since the assert below has been useful.
        bind!(this, shared_barrier);
        Self::shared_barrier_slow(this, slot, next, fp_mode);
    }

    #[inline]
    pub unsafe fn generational_barrier_slow(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        Self::insert_into_remembered_set(this, object, slot, fp_mode);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
    }

    #[inline]
    pub unsafe fn shared_barrier_slow(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::shared_barrier_from_code_function(),
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type_node(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, object),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, slot),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
    }

    #[inline]
    pub unsafe fn write_barrier_during_marking(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        // When incremental marking is on, we need to perform generational, shared
        // and incremental marking write barrier.
        rt::object!(
            incremental_barrier = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::generational_or_shared_barrier_during_marking(this, slot, incremental_barrier, fp_mode);
        bind!(this, incremental_barrier);
        Self::incremental_write_barrier(this, slot, fp_mode);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
    }

    #[inline]
    pub unsafe fn generational_or_shared_barrier_during_marking(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        next: *mut CodeAssemblerLabel,
        fp_mode: SaveFPRegsMode,
    ) {
        rt::object!(
            generational_barrier_check = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            shared_barrier_check = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            shared_barrier_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            generational_barrier_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // During incremental marking we always reach this slow path, so we need to
        // check whether this is an old-to-new or old-to-shared reference.
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        if !FlagValues::STICKY_MARK_BITS.to_bool() {
            // With sticky markbits we know everything will be old after the GC so no
            // need to check the age.
            Self::in_young_generation_or_shared_heap(this, object, next, generational_barrier_check);
        } else {
            Self::in_shared_heap(this, object, next, generational_barrier_check);
        }
        bind!(this, generational_barrier_check);
        let value = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(CodeAssembler::load_heap_object(
                &raw mut (*this).base.base_code_assembler,
                slot.to_node_ptr(),
            )),
        );
        if !FlagValues::STICKY_MARK_BITS.to_bool() {
            // With sticky markbits we know everything will be old after the GC so no
            // need to track old-to-new references.
            Self::in_young_generation(this, value, generational_barrier_slow, shared_barrier_check);
            bind!(this, generational_barrier_slow);
            Self::generational_barrier_slow(this, slot, next, fp_mode);
            bind!(this, shared_barrier_check);
        }
        Self::in_shared_heap(this, value, shared_barrier_slow, next);
        bind!(this, shared_barrier_slow);
        Self::shared_barrier_slow(this, slot, next, fp_mode);
    }

    #[inline]
    pub unsafe fn in_young_generation(
        this: *mut Self,
        object: TNode<IntPtrT>,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let object_is_young = CodeStubAssembler::is_page_flag_set(
            this as *mut CodeStubAssembler,
            object,
            MemoryChunk::IS_IN_YOUNG_GENERATION_MASK.to_usize() as i32,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(object_is_young),
            true_label,
            false_label,
            BranchHint::None,
        );
    }

    #[inline]
    pub unsafe fn in_young_generation_or_shared_heap(
        this: *mut Self,
        object: TNode<IntPtrT>,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let object_is_young_or_shared = CodeStubAssembler::is_page_flag_set(
            this as *mut CodeStubAssembler,
            object,
            bitor(MemoryChunk::IS_IN_YOUNG_GENERATION_MASK, MemoryChunk::IN_SHARED_HEAP).to_usize() as i32,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(object_is_young_or_shared),
            true_label,
            false_label,
            BranchHint::None,
        );
    }

    #[inline]
    pub unsafe fn in_shared_heap(
        this: *mut Self,
        object: TNode<IntPtrT>,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        let object_is_shared = CodeStubAssembler::is_page_flag_set(
            this as *mut CodeStubAssembler,
            object,
            MemoryChunk::IN_SHARED_HEAP.to_usize() as i32,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(object_is_shared),
            true_label,
            false_label,
            BranchHint::None,
        );
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_minor(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            check_is_unmarked = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        if !FlagValues::STICKY_MARK_BITS.to_bool() {
            // With sticky markbits, in_young_generation and is_unmarked below are
            // equivalent.
            Self::in_young_generation(this, value, check_is_unmarked, next);
            bind!(this, check_is_unmarked);
        }
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::is_unmarked(this, value)),
            next,
            GotoHint::None,
        );
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::write_barrier_marking_from_code_function(),
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type_node(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, object),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, slot),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_major(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            marking_cpp_slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::is_value_unmarked_or_record_slot(this, value, marking_cpp_slow_path, next);
        bind!(this, marking_cpp_slow_path);
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::write_barrier_marking_from_code_function(),
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type_node(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, object),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, slot),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
    }

    #[inline]
    pub unsafe fn is_value_unmarked_or_record_slot(
        this: *mut Self,
        value: TNode<IntPtrT>,
        true_label: *mut CodeAssemblerLabel,
        false_label: *mut CodeAssemblerLabel,
    ) {
        // This code implements the following condition:
        // is_unmarked(value) ||
        //   OnEvacuationCandidate(value) &&
        //   !SkipEvacuationCandidateRecording(value)

        // 1) is_unmarked(value) || ....
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::is_unmarked(this, value)),
            true_label,
            GotoHint::None,
        );
        // 2) OnEvacuationCandidate(value) &&
        //    !SkipEvacuationCandidateRecording(value)
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_page_flag_set(
                this as *mut CodeStubAssembler,
                value,
                MemoryChunk::EVACUATION_CANDIDATE_MASK.to_usize() as i32,
            )),
            false_label,
            GotoHint::None,
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_page_flag_set(
                this as *mut CodeStubAssembler,
                object,
                MemoryChunk::SKIP_EVACUATION_SLOTS_RECORDING_MASK.to_usize() as i32,
            )),
            false_label,
            true_label,
            BranchHint::None,
        );
    }

    #[inline]
    pub unsafe fn incremental_write_barrier(this: *mut Self, slot: TNode<IntPtrT>, fp_mode: SaveFPRegsMode) {
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            write_into_shared_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            write_into_local_object = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            local_object_and_value = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        let value = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_heap_object(CodeAssembler::load_heap_object(
                &raw mut (*this).base.base_code_assembler,
                slot.to_node_ptr(),
            )),
        );
        // Without a shared heap, all objects are local. This is the fast path
        // always used when no shared heap exists.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::uses_shared_heap(this)),
            local_object_and_value,
            GotoHint::None,
        );
        // From the point-of-view of the shared space isolate (= the main isolate)
        // shared heap objects are just local objects.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::is_shared_space_isolate(this)),
            local_object_and_value,
            GotoHint::None,
        );
        // These checks here are now only reached by client isolates (= worker
        // isolates). Now first check whether incremental marking is activated for
        // that particular object's space. Incrementally marking might only be
        // enabled for either local or shared objects on client isolates.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_page_flag_set(
                this as *mut CodeStubAssembler,
                object,
                MemoryChunk::INCREMENTAL_MARKING.to_usize() as i32,
            )),
            next,
            GotoHint::None,
        );
        // We now know that incremental marking is enabled for the given object.
        // Decide whether to run the shared or local incremental marking barrier.
        Self::in_shared_heap(this, object, write_into_shared_object, write_into_local_object);
        bind!(this, write_into_shared_object);
        // Run the shared incremental marking barrier.
        Self::incremental_write_barrier_shared(this, object, slot, value, fp_mode, next);
        bind!(this, write_into_local_object);
        // When writing into a local object we can ignore stores of shared object
        // values since for those no slot recording or marking is required.
        Self::in_shared_heap(this, value, next, local_object_and_value);
        // Both object and value are now guaranteed to be local objects, run the
        // local incremental marking barrier.
        bind!(this, local_object_and_value);
        Self::incremental_write_barrier_local(this, slot, value, fp_mode, next);
        bind!(this, next);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_shared(
        this: *mut Self,
        object: TNode<IntPtrT>,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            shared_marking_cpp_slow_path = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        Self::is_value_unmarked_or_record_slot(this, value, shared_marking_cpp_slow_path, next);
        bind!(this, shared_marking_cpp_slow_path);
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::write_barrier_shared_marking_from_code_function(),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type_node(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, object),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, slot),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
    }

    #[inline]
    pub unsafe fn incremental_write_barrier_local(
        this: *mut Self,
        slot: TNode<IntPtrT>,
        value: TNode<IntPtrT>,
        fp_mode: SaveFPRegsMode,
        next: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            is_minor = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_major = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(Self::is_minor_marking(this)),
            is_minor,
            is_major,
            BranchHint::None,
        );
        bind!(this, is_minor);
        Self::incremental_write_barrier_minor(this, slot, value, fp_mode, next);
        bind!(this, is_major);
        Self::incremental_write_barrier_major(this, slot, value, fp_mode, next);
    }

    #[inline]
    pub unsafe fn generate_record_write(this: *mut Self, fp_mode: SaveFPRegsMode) {
        Self::write_barrier(this, fp_mode);
        CodeStubAssembler::increment_counter(
            this as *mut CodeStubAssembler,
            Counters::write_barriers(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            ))),
            1,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn generate_trusted_pointer_barrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        if !true {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            return;
        }
        Self::trusted_pointer_write_barrier(this, fp_mode);
        CodeStubAssembler::increment_counter(
            this as *mut CodeStubAssembler,
            Counters::write_barriers(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            ))),
            1,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn generate_ephemeron_key_barrier(this: *mut Self, fp_mode: SaveFPRegsMode) {
        let function = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::ephemeron_key_write_barrier_function(),
        );
        let isolate_constant = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        // In this method we limit the allocatable registers so we have to use
        // unchecked_parameter. Parameter does not work because the checked cast
        // needs more registers.
        let address = CodeAssembler::unchecked_parameter::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            WriteBarrierDescriptorParameterIndices::SlotAddress as i32,
        );
        let object = CodeAssembler::bitcast_tagged_to_word(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::unchecked_parameter::<Object>(
                &raw mut (*this).base.base_code_assembler,
                WriteBarrierDescriptorParameterIndices::Object as i32,
            ),
        );
        CodeAssembler::call_c_function_with_caller_saved_registers_machine_type::<IntPtrT, IntPtrT, ExternalReference>(
            &raw mut (*this).base.base_code_assembler,
            function.to_node_ptr(),
            MachineTypeOf_2::<Int32T>::VALUE,
            fp_mode,
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, object),
            make_pair::<MachineType, TNode<IntPtrT>>(MachineTypeOf_2::<IntPtrT>::VALUE, address),
            make_pair::<MachineType, TNode<ExternalReference>>(MachineTypeOfExternalReference::VALUE, isolate_constant),
        );
        CodeStubAssembler::increment_counter(
            this as *mut CodeStubAssembler,
            Counters::write_barriers(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            ))),
            1,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }
}

impl Generate {
    pub unsafe fn RecordWriteSaveFP(state: *mut CodeAssemblerState) {
        rt::object!(assembler = RecordWriteSaveFPAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"RecordWriteSaveFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            634,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::RecordWriteSaveFP);
        RecordWriteSaveFPAssembler::generate_record_write_save_fp_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl RecordWriteSaveFPAssembler {
    pub unsafe fn generate_record_write_save_fp_impl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::generate_record_write(
            this as *mut WriteBarrierCodeStubAssembler,
            SaveFPRegsMode::Save,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WriteBarrierCodeStubAssembler::destroy(this as *mut WriteBarrierCodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::construct(this as *mut WriteBarrierCodeStubAssembler, state);
    }
}

impl rt::Destroy for RecordWriteSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordWriteSaveFPAssembler) { RecordWriteSaveFPAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn RecordWriteIgnoreFP(state: *mut CodeAssemblerState) {
        rt::object!(assembler = RecordWriteIgnoreFPAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"RecordWriteIgnoreFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            638,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::RecordWriteIgnoreFP);
        RecordWriteIgnoreFPAssembler::generate_record_write_ignore_fp_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecordWriteIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl RecordWriteIgnoreFPAssembler {
    pub unsafe fn generate_record_write_ignore_fp_impl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::generate_record_write(
            this as *mut WriteBarrierCodeStubAssembler,
            SaveFPRegsMode::Ignore,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WriteBarrierCodeStubAssembler::destroy(this as *mut WriteBarrierCodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::construct(this as *mut WriteBarrierCodeStubAssembler, state);
    }
}

impl rt::Destroy for RecordWriteIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecordWriteIgnoreFPAssembler) { RecordWriteIgnoreFPAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn TrustedPointerBarrierSaveFP(state: *mut CodeAssemblerState) {
        rt::object!(assembler = TrustedPointerBarrierSaveFPAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TrustedPointerBarrierSaveFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            642,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TrustedPointerBarrierSaveFP);
        TrustedPointerBarrierSaveFPAssembler::generate_trusted_pointer_barrier_save_fp_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerBarrierSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl TrustedPointerBarrierSaveFPAssembler {
    pub unsafe fn generate_trusted_pointer_barrier_save_fp_impl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::generate_trusted_pointer_barrier(
            this as *mut WriteBarrierCodeStubAssembler,
            SaveFPRegsMode::Save,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WriteBarrierCodeStubAssembler::destroy(this as *mut WriteBarrierCodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::construct(this as *mut WriteBarrierCodeStubAssembler, state);
    }
}

impl rt::Destroy for TrustedPointerBarrierSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerBarrierSaveFPAssembler) {
        TrustedPointerBarrierSaveFPAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn TrustedPointerBarrierIgnoreFP(state: *mut CodeAssemblerState) {
        rt::object!(assembler = TrustedPointerBarrierIgnoreFPAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"TrustedPointerBarrierIgnoreFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            646,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::TrustedPointerBarrierIgnoreFP);
        TrustedPointerBarrierIgnoreFPAssembler::generate_trusted_pointer_barrier_ignore_fp_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerBarrierIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl TrustedPointerBarrierIgnoreFPAssembler {
    pub unsafe fn generate_trusted_pointer_barrier_ignore_fp_impl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::generate_trusted_pointer_barrier(
            this as *mut WriteBarrierCodeStubAssembler,
            SaveFPRegsMode::Ignore,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WriteBarrierCodeStubAssembler::destroy(this as *mut WriteBarrierCodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::construct(this as *mut WriteBarrierCodeStubAssembler, state);
    }
}

impl rt::Destroy for TrustedPointerBarrierIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TrustedPointerBarrierIgnoreFPAssembler) {
        TrustedPointerBarrierIgnoreFPAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn EphemeronKeyBarrierSaveFP(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EphemeronKeyBarrierSaveFPAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"EphemeronKeyBarrierSaveFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            650,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::EphemeronKeyBarrierSaveFP);
        EphemeronKeyBarrierSaveFPAssembler::generate_ephemeron_key_barrier_save_fp_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKeyBarrierSaveFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl EphemeronKeyBarrierSaveFPAssembler {
    pub unsafe fn generate_ephemeron_key_barrier_save_fp_impl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::generate_ephemeron_key_barrier(
            this as *mut WriteBarrierCodeStubAssembler,
            SaveFPRegsMode::Save,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WriteBarrierCodeStubAssembler::destroy(this as *mut WriteBarrierCodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::construct(this as *mut WriteBarrierCodeStubAssembler, state);
    }
}

impl rt::Destroy for EphemeronKeyBarrierSaveFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EphemeronKeyBarrierSaveFPAssembler) {
        EphemeronKeyBarrierSaveFPAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn EphemeronKeyBarrierIgnoreFP(state: *mut CodeAssemblerState) {
        rt::object!(assembler = EphemeronKeyBarrierIgnoreFPAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"EphemeronKeyBarrierIgnoreFP".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            654,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::EphemeronKeyBarrierIgnoreFP);
        EphemeronKeyBarrierIgnoreFPAssembler::generate_ephemeron_key_barrier_ignore_fp_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronKeyBarrierIgnoreFPAssembler {
    pub base: WriteBarrierCodeStubAssembler,
}

impl EphemeronKeyBarrierIgnoreFPAssembler {
    pub unsafe fn generate_ephemeron_key_barrier_ignore_fp_impl(this: *mut Self) {
        WriteBarrierCodeStubAssembler::generate_ephemeron_key_barrier(
            this as *mut WriteBarrierCodeStubAssembler,
            SaveFPRegsMode::Ignore,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WriteBarrierCodeStubAssembler::destroy(this as *mut WriteBarrierCodeStubAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        WriteBarrierCodeStubAssembler::construct(this as *mut WriteBarrierCodeStubAssembler, state);
    }
}

impl rt::Destroy for EphemeronKeyBarrierIgnoreFPAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut EphemeronKeyBarrierIgnoreFPAssembler) {
        EphemeronKeyBarrierIgnoreFPAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyBaseAssembler {
    pub base: AccessorAssembler,
}

impl DeletePropertyBaseAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessorAssembler::destroy(this as *mut AccessorAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        AccessorAssembler::construct(this as *mut AccessorAssembler, state);
    }

    #[inline]
    pub unsafe fn dictionary_specific_delete(
        this: *mut Self,
        receiver: TNode<JSReceiver>,
        properties: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        context: TNode<Context>,
    ) {
        // Overwrite the entry itself (see NameDictionary::set_entry).
        let filler = TNode::<Hole>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
            &raw mut (*this).base.base,
        ));
        CodeStubAssembler::store_fixed_array_element_t_node_object::<IntPtrT>(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::from_t_node_name_dictionary(properties),
            key_index,
            TNode::<Object>::from_t_node_hole(filler),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            0,
            CheckBounds::Always,
        );
        CodeStubAssembler::store_value_by_key_index(
            &raw mut (*this).base.base,
            properties,
            key_index,
            TNode::<Object>::from_t_node_hole(filler),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        CodeStubAssembler::store_details_by_key_index(
            &raw mut (*this).base.base,
            properties,
            key_index,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        // Update bookkeeping information (see NameDictionary::element_removed).
        let nof = CodeStubAssembler::get_number_of_elements::<NameDictionary>(&raw mut (*this).base.base, properties);
        let new_nof = CodeStubAssembler::smi_sub(
            &raw mut (*this).base.base,
            nof,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::set_number_of_elements(&raw mut (*this).base.base, properties, new_nof);
        let num_deleted = CodeStubAssembler::get_number_of_deleted_elements(&raw mut (*this).base.base, properties);
        let new_deleted = CodeStubAssembler::smi_add(
            &raw mut (*this).base.base,
            num_deleted,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 1),
        );
        CodeStubAssembler::set_number_of_deleted_elements(&raw mut (*this).base.base, properties, new_deleted);
        // Shrink the dictionary if necessary (see NameDictionary::Shrink).
        rt::object!(
            shrinking_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let capacity = CodeStubAssembler::get_capacity::<NameDictionary>(&raw mut (*this).base.base, properties);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_greater_than(
                &raw mut (*this).base.base,
                new_nof,
                CodeStubAssembler::smi_shr(&raw mut (*this).base.base, capacity, 2),
            )),
            shrinking_done,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_less_than(
                &raw mut (*this).base.base,
                new_nof,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 16),
            )),
            shrinking_done,
            GotoHint::None,
        );
        let new_properties =
            <CodeAssemblerCheckedNode<Object, true>>::to_name_dictionary_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_runtime_object_function_id::<NameDictionary, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ShrinkNameDictionary,
                    TNode::<Object>::from_t_node_context(context),
                    properties,
                ),
                rt::EMPTY.as_ptr(),
            ));
        TorqueGeneratedExportedMacrosAssembler::StoreJSReceiverPropertiesOrHash(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            receiver,
            TNode::<UnionPropertyArrayFixedArrayBase>::from_t_node_name_dictionary(new_properties),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, shrinking_done);
        bind_2!(this, shrinking_done);
    }

    #[inline]
    pub unsafe fn delete_dictionary_property(
        this: *mut Self,
        receiver: TNode<JSReceiver>,
        properties: TNode<NameDictionary>,
        name: TNode<Name>,
        context: TNode<Context>,
        dont_delete: *mut CodeAssemblerLabel,
        notfound: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::name_dictionary_lookup::<
            NameDictionary,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
        >(
            &raw mut (*this).base.base,
            properties,
            name,
            dictionary_found,
            var_name_index,
            notfound,
            LookupMode::FindExisting,
        );
        bind_2!(this, dictionary_found);
        let key_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index);
        let details = CodeStubAssembler::load_details_by_key_index_container::<
            NameDictionary,
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(&raw mut (*this).base.base, properties, key_index);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(details),
                PropertyDetails::ATTRIBUTES_DONT_DELETE_MASK as u32,
            )),
            dont_delete,
            GotoHint::None,
        );
        Self::dictionary_specific_delete(this, receiver, properties, key_index, context);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(&raw mut (*this).base.base)),
        );
    }
}

impl Generate {
    pub unsafe fn DeleteProperty(state: *mut CodeAssemblerState) {
        rt::object!(assembler = DeletePropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"DeleteProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            991,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base.base, builtin::DeleteProperty);
        DeletePropertyAssembler::generate_delete_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeletePropertyAssembler {
    pub base: DeletePropertyBaseAssembler,
}

impl DeletePropertyAssembler {
    pub unsafe fn generate_delete_property_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1612_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1215_VALUE.p() }),
        );
        let language_mode = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::LanguageMode,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_718_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_39_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_unique = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                &raw mut (*this).base.base.base.base_code_assembler
            )
        );
        rt::object!(
            if_index = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base.base_code_assembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unique_name = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notunique = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_notfound = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base.base,
                TNode::<UnionHeapObject>::from_t_node_object(receiver),
            )),
            slow,
            GotoHint::None,
        );
        let receiver_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_heap_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base.base, receiver_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::instance_type_equal(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                instance_types::JS_PROXY_TYPE as i32,
            )),
            if_proxy,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            slow,
            GotoHint::None,
        );
        CodeStubAssembler::try_to_name(
            &raw mut (*this).base.base.base,
            key,
            if_index,
            var_index,
            if_unique_name,
            var_unique,
            slow,
            if_notunique,
        );
        bind_3!(this, if_index);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_434_VALUE.p() }),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, slow); // TODO(jkummerow): Implement more smarts here.
        bind_3!(this, if_unique_name);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"key is unique name".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_698_VALUE.p() }),
                ),
            );
            CodeStubAssembler::check_for_associated_protector(
                &raw mut (*this).base.base.base,
                TypedCodeAssemblerVariable::<Name>::value(var_unique),
                slow,
            );
            rt::object!(
                dictionary = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                dont_delete = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_dictionary_map(
                    &raw mut (*this).base.base.base,
                    receiver_map,
                )),
                dictionary,
                GotoHint::None,
            );
            // Fast properties need to clear recorded slots and mark the deleted
            // property as mutable, which can only be done in C++.
            CodeAssembler::goto(&raw mut (*this).base.base.base.base_code_assembler, slow);
            bind_3!(this, dictionary);
            AccessorAssembler::invalidate_validity_cell_if_prototype(
                &raw mut (*this).base.base,
                receiver_map,
                optional::<TNode<Uint32T>>::from_nullopt_t(NULLOPT),
            );
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    CodeStubAssembler::load_slow_properties(
                        &raw mut (*this).base.base.base,
                        <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(
                            &mut CodeAssembler::cast_t_node::<Object>(
                                &raw mut (*this).base.base.base.base_code_assembler,
                                receiver,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            DeletePropertyBaseAssembler::delete_dictionary_property(
                this as *mut DeletePropertyBaseAssembler,
                <CodeAssemblerCheckedNode<Object, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                    Object,
                >(
                    &raw mut (*this).base.base.base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
                properties,
                TypedCodeAssemblerVariable::<Name>::value(var_unique),
                context,
                dont_delete,
                if_notfound,
            );
            bind_3!(this, dont_delete);
            const { assert!(LANGUAGE_MODE_SIZE == 2) };
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_not_equal(
                    &raw mut (*this).base.base.base,
                    language_mode,
                    CodeAssembler::smi_constant_language_mode(
                        &raw mut (*this).base.base.base.base_code_assembler,
                        LanguageMode::Sloppy,
                    ),
                )),
                slow,
                GotoHint::None,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base.base.base_code_assembler,
                TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                    &raw mut (*this).base.base.base,
                )),
            );
        }
        bind_3!(this, if_notunique);
        // If the string was not found in the string table, then no object can
        // have a property with that name.
        CodeStubAssembler::try_internalize_string(
            &raw mut (*this).base.base.base,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_index,
            var_index,
            if_unique_name,
            var_unique,
            if_notfound,
            slow,
        );
        bind_3!(this, if_notfound);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                &raw mut (*this).base.base.base,
            )),
        );
        bind_3!(this, if_proxy);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base.base_code_assembler,
            CodeAssembler::call_builtin_object::<Object>(
                &raw mut (*this).base.base.base.base_code_assembler,
                builtin::ToName,
                TNode::<Object>::from_t_node_context(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base.base.base_torque_generated_exported_macros_assembler,
                TNode::<HeapObject>::from_t_node_name(name),
            )),
            slow,
            GotoHint::None,
        );
        CodeAssembler::tail_call_builtin_t_node_t_node::<Object, Name, Smi>(
            &raw mut (*this).base.base.base.base_code_assembler,
            builtin::ProxyDeleteProperty,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            language_mode,
        );
        bind_3!(this, slow);
        CodeAssembler::tail_call_runtime_smi(
            &raw mut (*this).base.base.base.base_code_assembler,
            FunctionId::DeleteProperty,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            language_mode,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeletePropertyBaseAssembler::destroy(this as *mut DeletePropertyBaseAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        DeletePropertyBaseAssembler::construct(this as *mut DeletePropertyBaseAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(
            &raw mut (*this).base.base.base.base_code_assembler,
            index as i32,
            loc,
        )
    }
}

impl rt::Destroy for DeletePropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeletePropertyAssembler) { DeletePropertyAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssembler {
    pub base: CodeStubAssembler,
}

impl SetOrCopyDataPropertiesAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn allocate_js_object_target(this: *mut Self, context: TNode<Context>) -> TNode<JSObject> {
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let object_function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::OBJECT_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let map = <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
            UnionMapTheHole,
        >(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::load_js_function_prototype_or_initial_map(
                this as *mut CodeStubAssembler,
                object_function,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let target = CodeStubAssembler::allocate_js_object_from_map(
            this as *mut CodeStubAssembler,
            map,
            optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
            optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            SlackTrackingMode::NoSlackTracking,
        );
        target
    }

    #[inline]
    pub unsafe fn set_or_copy_data_properties(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        source: TNode<Object>,
        if_runtime: *mut CodeAssemblerLabel,
        excluded_property_count: optional<TNode<IntPtrT>>,
        excluded_property_base: optional<TNode<IntPtrT>>,
        use_set: bool,
    ) -> TNode<Object> {
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_noelements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_sourcenotjsobject = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // JSPrimitiveWrapper wrappers for numbers don't have any enumerable own
        // properties, so we can immediately skip the whole operation if {source} is
        // a Smi.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(source),
            )),
            if_done,
            GotoHint::None,
        );
        // Otherwise check if {source} is a proper JSObject, and if not, defer
        // to testing for non-empty strings below.
        let source_map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, source));
        let source_instance_type =
            CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, source_map);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_object_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(source_instance_type),
            )),
            if_sourcenotjsobject,
            GotoHint::None,
        );
        let source_elements = CodeStubAssembler::load_elements(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_fixed_array(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_fixed_array_base(source_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_527_VALUE.p() }),
            )),
            if_noelements,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_empty_slow_element_dictionary(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_fixed_array_base(source_elements),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() }),
            )),
            if_noelements,
            if_runtime,
            BranchHint::None,
        );
        bind!(this, if_noelements);
        // If the target is deprecated, the object will be updated on first
        // store. If the source for that store equals the target, this will
        // invalidate the cached representation of the source. Handle this case
        // in runtime.
        let target_map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(target),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_deprecated_map(
                this as *mut CodeStubAssembler,
                target_map,
            )),
            if_runtime,
            GotoHint::None,
        );
        if use_set {
            let target_is_simple_receiver = TorqueGeneratedExportedMacrosAssembler::IsSimpleObjectMap(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                target_map,
            );
            {
                rt::temp!(t, function_92);
                CodeStubAssembler::for_each_enumerable_own_property(
                    this as *mut CodeStubAssembler,
                    context,
                    source_map,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                    PropertiesEnumerationMode::EnumerationOrder,
                    {
                        function_92::construct::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure>(
                            t.p(),
                            SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
                                this_: this,
                                context,
                                target,
                                target_is_simple_receiver,
                            },
                        );
                        t.live()
                    },
                    if_runtime,
                );
            }
        } else {
            {
                rt::temp!(t, function_92);
                CodeStubAssembler::for_each_enumerable_own_property(
                    this as *mut CodeStubAssembler,
                    context,
                    source_map,
                    <CodeAssemblerCheckedNode<Object, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                        Object,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        source,
                        rt::EMPTY.as_ptr(),
                    )),
                    PropertiesEnumerationMode::EnumerationOrder,
                    {
                        function_92::construct::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2>(
                            t.p(),
                            SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
                                this_: this,
                                excluded_property_count,
                                excluded_property_base,
                                context,
                                target,
                            },
                        );
                        t.live()
                    },
                    if_runtime,
                );
            }
        }
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_done);
        bind!(this, if_sourcenotjsobject);
        // Handle other JSReceivers in the runtime.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(source_instance_type),
            )),
            if_runtime,
            GotoHint::None,
        );
        // Non-empty strings are the only non-JSReceivers that need to be
        // handled explicitly by Object.assign() and copy_data_properties.
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(source_instance_type),
            )),
            if_done,
            GotoHint::None,
        );
        let source_length = CodeStubAssembler::load_string_length_as_word32(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                source,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(source_length),
                TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::uint32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_done,
            if_runtime,
            BranchHint::None,
        );
        bind!(this, if_done);
        TNode::from_t_node_js_receiver(target)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
    pub this_: *mut SetOrCopyDataPropertiesAssembler,
    pub context: TNode<Context>,
    pub target: TNode<JSReceiver>,
    pub target_is_simple_receiver: TNode<BoolT>,
}

impl SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>) {
        KeyedStoreGenericGenerator::set_property_js_receiver(
            CodeAssembler::state(&raw mut (*(*this).this_).base.base_code_assembler),
            (*this).context,
            (*this).target,
            (*this).target_is_simple_receiver,
            key,
            function_2::<TNode<Object>>::call(value),
            LanguageMode::Strict,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
    pub this_: *mut SetOrCopyDataPropertiesAssembler,
    pub excluded_property_count: optional<TNode<IntPtrT>>,
    pub excluded_property_base: optional<TNode<IntPtrT>>,
    pub context: TNode<Context>,
    pub target: TNode<JSReceiver>,
}

impl SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut key: TNode<Name>, value: *mut function_2<TNode<Object>>) {
        rt::object!(
            skip = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        if (*this).excluded_property_count.base.base.base.base.base.has_value() {
            {
                rt::temp!(t, function_91);
                CodeStubAssembler::build_fast_loop(
                    (*this).this_ as *mut CodeStubAssembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base_code_assembler, 0),
                    *optional::<TNode<IntPtrT>>::value(&raw const (*this).excluded_property_count),
                    {
                        function_91::construct::<SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3>(
                            t.p(),
                            SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3 {
                                this_: (*this).this_,
                                excluded_property_base: &raw const (*this).excluded_property_base,
                                key: &raw mut key,
                                skip,
                            },
                        );
                        t.live()
                    },
                    1,
                    CodeStubAssembler::NO_LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
        }
        CodeAssembler::call_builtin_t_node_object::<JSReceiver, Name, Object, Object>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            builtin::CreateDataProperty,
            TNode::<Object>::from_t_node_context((*this).context),
            (*this).target,
            key,
            function_2::<TNode<Object>>::call(value),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, skip);
        CodeStubAssembler::bind((*this).this_ as *mut CodeStubAssembler, skip);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3 {
    pub this_: *mut SetOrCopyDataPropertiesAssembler,
    pub excluded_property_base: *const optional<TNode<IntPtrT>>,
    pub key: *mut TNode<Name>,
    pub skip: *mut CodeAssemblerLabel,
}

impl SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let offset = CodeAssembler::signed_word_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::times_system_pointer_size(
                (*this).this_ as *mut CodeStubAssembler,
                index,
            )),
        );
        let location = CodeAssembler::signed_word_t(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_sub(
                &raw mut (*(*this).this_).base.base_code_assembler,
                *optional::<TNode<IntPtrT>>::value((*this).excluded_property_base),
                offset,
            )),
        );
        let property =
            CodeAssembler::load_full_tagged(&raw mut (*(*this).this_).base.base_code_assembler, location.to_node_ptr());
        rt::object!(
            continue_label = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_same_value(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<Object>::from_t_node_name(*(*this).key),
            property,
            (*this).skip,
            continue_label,
            SameValueMode::Full,
        );
        CodeStubAssembler::bind((*this).this_ as *mut CodeStubAssembler, continue_label);
    }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>);
}

impl Call_2 for SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>) {
        SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure::call(this, key, value)
    }
}

impl Call_2 for SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, key: TNode<Name>, value: *mut function_2<TNode<Object>>) {
        SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_2::call(this, key, value)
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        SetOrCopyDataPropertiesAssemblerSetOrCopyDataPropertiesClosure_3::call(this, index)
    }
}

impl Generate {
    pub unsafe fn CopyDataPropertiesWithExcludedPropertiesOnStack(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CopyDataPropertiesWithExcludedPropertiesOnStack".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1186,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
        );
        CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::generate_copy_data_properties_with_excluded_properties_on_stack_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    pub unsafe fn generate_copy_data_properties_with_excluded_properties_on_stack_impl(this: *mut Self) {
        let source = Self::unchecked_parameter::<Object>(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::Source,
        );
        let excluded_property_count = Self::unchecked_parameter::<IntPtrT>(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::ExcludedPropertyCount,
        );
        let excluded_properties = Self::unchecked_parameter::<IntPtrT>(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::ExcludedPropertyBase,
        );
        let context = Self::parameter(
            this,
            CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1219_VALUE.p() }),
        );
        // first check undefine or null
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null_or_undefined(
                &raw mut (*this).base.base,
                source,
            )),
            if_runtime,
            GotoHint::None,
        );
        let target =
            TNode::<JSReceiver>::from_t_node_js_object(SetOrCopyDataPropertiesAssembler::allocate_js_object_target(
                this as *mut SetOrCopyDataPropertiesAssembler,
                context,
            ));
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            SetOrCopyDataPropertiesAssembler::set_or_copy_data_properties(
                this as *mut SetOrCopyDataPropertiesAssembler,
                context,
                target,
                source,
                if_runtime,
                optional::<TNode<IntPtrT>>::from_v_ref(excluded_property_count),
                optional::<TNode<IntPtrT>>::from_v_ref(excluded_properties),
                false,
            ),
        );
        bind_2!(this, if_runtime);
        // The excluded_property_base is passed as a raw stack pointer, but is
        // bitcasted to a Smi . This is safe because the stack pointer is aligned, so
        // it looks like a Smi to the GC.
        CodeAssembler::tail_call_runtime_t_node_object::<Smi, Smi>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::CopyDataPropertiesWithExcludedPropertiesOnStack,
            TNode::<Object>::from_t_node_context(context),
            source,
            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, excluded_property_count),
            CodeAssembler::bitcast_word_to_tagged_signed(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(excluded_properties),
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::destroy(this as *mut SetOrCopyDataPropertiesAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::construct(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesOnStackDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CopyDataPropertiesWithExcludedPropertiesOnStackAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesWithExcludedPropertiesOnStackAssembler) {
        CopyDataPropertiesWithExcludedPropertiesOnStackAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn CopyDataPropertiesWithExcludedProperties(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CopyDataPropertiesWithExcludedPropertiesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CopyDataPropertiesWithExcludedProperties".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1216,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::CopyDataPropertiesWithExcludedProperties,
        );
        CopyDataPropertiesWithExcludedPropertiesAssembler::generate_copy_data_properties_with_excluded_properties_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesWithExcludedPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl CopyDataPropertiesWithExcludedPropertiesAssembler {
    pub unsafe fn generate_copy_data_properties_with_excluded_properties_impl(this: *mut Self) {
        let source = Self::unchecked_parameter::<Object>(
            this,
            CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices::Source,
        );
        let excluded_property_count_smi = Self::unchecked_parameter::<Smi>(
            this,
            CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices::ExcludedPropertyCount,
        );
        let context = Self::parameter(
            this,
            CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1106_VALUE.p() }),
        );
        let excluded_property_count =
            CodeStubAssembler::smi_to_int_ptr(&raw mut (*this).base.base, excluded_property_count_smi);
        rt::local!(arguments = CodeStubArguments::construct(&raw mut (*this).base.base, excluded_property_count));
        let excluded_properties = CodeAssembler::reinterpret_cast::<IntPtrT>(
            &raw mut (*this).base.base.base_code_assembler,
            CodeStubArguments::at_index_ptr(
                arguments,
                CodeAssembler::int_ptr_sub(
                    &raw mut (*this).base.base.base_code_assembler,
                    excluded_property_count,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 2),
                ),
            )
            .to_node_ptr(),
        );
        CodeStubArguments::pop_and_return(
            arguments,
            CodeAssembler::call_builtin_t_node_object::<Object, IntPtrT, IntPtrT, UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                builtin::CopyDataPropertiesWithExcludedPropertiesOnStack,
                TNode::<Object>::from_t_node_context(context),
                source,
                excluded_property_count,
                excluded_properties,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::destroy(this as *mut SetOrCopyDataPropertiesAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::construct(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter<T: Copy>(
        this: *mut Self,
        index: CopyDataPropertiesWithExcludedPropertiesDescriptorParameterIndices,
    ) -> TNode<T> {
        CodeAssembler::unchecked_parameter::<T>(&raw mut (*this).base.base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for CopyDataPropertiesWithExcludedPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesWithExcludedPropertiesAssembler) {
        CopyDataPropertiesWithExcludedPropertiesAssembler::destroy(this)
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-copydataproperties
    pub unsafe fn CopyDataProperties(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-copydataproperties
        rt::object!(assembler = CopyDataPropertiesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CopyDataProperties".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1236,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::CopyDataProperties);
        CopyDataPropertiesAssembler::generate_copy_data_properties_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyDataPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl CopyDataPropertiesAssembler {
    pub unsafe fn generate_copy_data_properties_impl(this: *mut Self) {
        let target = Self::parameter::<JSObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_27::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1701_VALUE.p() }),
        );
        let source = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_27::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1550_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_27::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1264_VALUE.p() }),
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        SetOrCopyDataPropertiesAssembler::set_or_copy_data_properties(
            this as *mut SetOrCopyDataPropertiesAssembler,
            context,
            TNode::<JSReceiver>::from_t_node_js_object(target),
            source,
            if_runtime,
            optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            false,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
        bind_2!(this, if_runtime);
        CodeAssembler::tail_call_runtime_function_id_t_node::<JSObject>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::CopyDataProperties,
            TNode::<Object>::from_t_node_context(context),
            target,
            source,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::destroy(this as *mut SetOrCopyDataPropertiesAssembler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::construct(this as *mut SetOrCopyDataPropertiesAssembler, state);
        // https://tc39.es/ecma262/#sec-copydataproperties
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_27,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-copydataproperties
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CopyDataPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CopyDataPropertiesAssembler) { CopyDataPropertiesAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn SetDataProperties(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SetDataPropertiesAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetDataProperties".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1252,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::SetDataProperties);
        SetDataPropertiesAssembler::generate_set_data_properties_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetDataPropertiesAssembler {
    pub base: SetOrCopyDataPropertiesAssembler,
}

impl SetDataPropertiesAssembler {
    pub unsafe fn generate_set_data_properties_impl(this: *mut Self) {
        let target = Self::parameter::<JSReceiver>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_46::Target,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1055_VALUE.p() }),
        );
        let source = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_46::Source,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1060_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_46::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_6_VALUE.p() }),
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeStubAssembler::goto_if_force_slow_path(&raw mut (*this).base.base, if_runtime);
        SetOrCopyDataPropertiesAssembler::set_or_copy_data_properties(
            this as *mut SetOrCopyDataPropertiesAssembler,
            context,
            target,
            source,
            if_runtime,
            optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            optional::<TNode<IntPtrT>>::from_nullopt_t(NULLOPT),
            true,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
        );
        bind_2!(this, if_runtime);
        CodeAssembler::tail_call_runtime_function_id_t_node::<JSReceiver>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::SetDataProperties,
            TNode::<Object>::from_t_node_context(context),
            target,
            source,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SetOrCopyDataPropertiesAssembler::destroy(this as *mut SetOrCopyDataPropertiesAssembler);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_46,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SetOrCopyDataPropertiesAssembler::construct(this as *mut SetOrCopyDataPropertiesAssembler, state);
    }
}

impl rt::Destroy for SetDataPropertiesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetDataPropertiesAssembler) { SetDataPropertiesAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ForInEnumerate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForInEnumerateAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInEnumerate".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1267,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ForInEnumerate);
        ForInEnumerateAssembler::generate_for_in_enumerate_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateAssembler {
    pub base: CodeStubAssembler,
}

impl ForInEnumerateAssembler {
    pub unsafe fn generate_for_in_enumerate_impl(this: *mut Self) {
        let receiver = Self::parameter::<JSReceiver>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_57::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1490_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_57::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_999_VALUE.p() }),
        );
        rt::object!(
            if_empty = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        let receiver_map =
            CodeStubAssembler::check_enum_cache(this as *mut CodeStubAssembler, receiver, if_empty, if_runtime);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_map(receiver_map),
        );
        bind!(this, if_empty);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, if_runtime);
        CodeAssembler::tail_call_runtime_object_function_id::<JSReceiver>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ForInEnumerate,
            TNode::<Object>::from_t_node_context(context),
            receiver,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_57,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForInEnumerateAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInEnumerateAssembler) { ForInEnumerateAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ForInPrepare(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForInPrepareAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInPrepare".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1282,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ForInPrepare);
        ForInPrepareAssembler::generate_for_in_prepare_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInPrepareAssembler {
    pub base: CodeStubAssembler,
}

impl ForInPrepareAssembler {
    pub unsafe fn generate_for_in_prepare_impl(this: *mut Self) {
        // The {enumerator} is either a Map, a FixedArray, or a ForInEnumeratorHolder.
        let enumerator = Self::parameter::<HeapObject>(
            this,
            ForInPrepareDescriptorParameterIndices::Enumerator,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1310_VALUE.p() }),
        );
        let index = Self::parameter::<TaggedIndex>(
            this,
            ForInPrepareDescriptorParameterIndices::VectorIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_664_VALUE.p() }),
        );
        let feedback_vector = Self::parameter::<FeedbackVector>(
            this,
            ForInPrepareDescriptorParameterIndices::FeedbackVector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1249_VALUE.p() }),
        );
        let vector_index = CodeAssembler::unsigned_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::tagged_index_to_int_ptr(
                this as *mut CodeStubAssembler,
                index,
            )),
        );
        let mut cache_array = TNodeFixedArrayForInEnumeratorHolder::new();
        let mut cache_length = TNode::<Smi>::new();
        CodeStubAssembler::for_in_prepare(
            this as *mut CodeStubAssembler,
            enumerator,
            vector_index,
            TNode::<HeapObject>::from_t_node_feedback_vector(feedback_vector),
            &raw mut cache_array,
            &raw mut cache_length,
            UpdateFeedbackMode::GuaranteedFeedback,
        );
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_fixed_array_union_object(cache_array),
            TNode::<Object>::from_t_node_smi(cache_length),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ForInPrepareDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForInPrepareAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInPrepareAssembler) { ForInPrepareAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn ForInFilter(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ForInFilterAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ForInFilter".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1296,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::ForInFilter);
        ForInFilterAssembler::generate_for_in_filter_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInFilterAssembler {
    pub base: CodeStubAssembler,
}

impl ForInFilterAssembler {
    pub unsafe fn generate_for_in_filter_impl(this: *mut Self) {
        let key = Self::parameter::<String>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_37::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_584_VALUE.p() }),
        );
        let object = Self::parameter::<UnionBigInt_2>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_37::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1460_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_37::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1320_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result = TNode::<Oddball>::from_t_node_boolean(CodeStubAssembler::has_property(
            this as *mut CodeStubAssembler,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(object),
            TNode::<Object>::from_t_node_string(key),
            HasPropertyLookupMode::ForInHasProperty,
        ));
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_true(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_oddball(result),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1102_VALUE.p() }),
            )),
            if_true,
            if_false,
            BranchHint::None,
        );
        bind!(this, if_true);
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_string(key));
        bind!(this, if_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_37,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for ForInFilterAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInFilterAssembler) { ForInFilterAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn SameValue(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SameValueAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SameValue".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1312,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::SameValue);
        SameValueAssembler::generate_same_value_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueAssembler {
    pub base: CodeStubAssembler,
}

impl SameValueAssembler {
    pub unsafe fn generate_same_value_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1987_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_299_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_same_value(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            if_true,
            if_false,
            SameValueMode::Full,
        );
        bind!(this, if_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, if_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for SameValueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SameValueAssembler) { SameValueAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn SameValueNumbersOnly(state: *mut CodeAssemblerState) {
        rt::object!(assembler = SameValueNumbersOnlyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SameValueNumbersOnly".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1326,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::SameValueNumbersOnly);
        SameValueNumbersOnlyAssembler::generate_same_value_numbers_only_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameValueNumbersOnlyAssembler {
    pub base: CodeStubAssembler,
}

impl SameValueNumbersOnlyAssembler {
    pub unsafe fn generate_same_value_numbers_only_impl(this: *mut Self) {
        let lhs = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Left,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_993_VALUE.p() }),
        );
        let rhs = Self::parameter(
            this,
            CompareNoContextDescriptorParameterIndices::Right,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1537_VALUE.p() }),
        );
        rt::object!(
            if_true = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_false = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::branch_if_same_value(
            this as *mut CodeStubAssembler,
            lhs,
            rhs,
            if_true,
            if_false,
            SameValueMode::NumbersOnly,
        );
        bind!(this, if_true);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, if_false);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: CompareNoContextDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::parameter_object(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for SameValueNumbersOnlyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SameValueNumbersOnlyAssembler) { SameValueNumbersOnlyAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppBuiltinsAdaptorAssembler {
    pub base: CodeStubAssembler,
}

impl CppBuiltinsAdaptorAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    pub unsafe fn generate_adaptor(this: *mut Self, formal_parameter_count: i32) {
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            CppBuiltinAdaptorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_482_VALUE.p() }),
        );
        let target = CodeAssembler::parameter_js_function(
            &raw mut (*this).base.base_code_assembler,
            CppBuiltinAdaptorDescriptorParameterIndices::Target as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1427_VALUE.p() }),
        );
        let new_target = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            CppBuiltinAdaptorDescriptorParameterIndices::NewTarget as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_638_VALUE.p() }),
        );
        let c_function = CodeAssembler::unchecked_parameter::<WordT>(
            &raw mut (*this).base.base_code_assembler,
            CppBuiltinAdaptorDescriptorParameterIndices::CFunction as i32,
        );
        let actual_argc = CodeAssembler::unchecked_parameter::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            CppBuiltinAdaptorDescriptorParameterIndices::ActualArgumentsCount as i32,
        );
        // The logic contained here is mirrored for TurboFan inlining in
        // JSTypedLowering::reduce_js_call{Function,Construct}. Keep these in sync.

        // Make sure we operate in the context of the called function.
        const { assert!(kDontAdaptArgumentsSentinel as i32 == 0) };
        // The code below relies on |actual_argc| to include receiver.
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            pushed_argc = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(actual_argc, &raw mut (*this).base.base_code_assembler)
        );
        // It's guaranteed that the receiver is pushed to the stack, thus both
        // kDontAdaptArgumentsSentinel and JSParameterCount(0) cases don't require
        // arguments adaptation. Just use the latter version for consistency.
        if formal_parameter_count > js_parameter_count(0) {
            let formal_count =
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, formal_parameter_count);
            // The number of arguments pushed is the maximum of actual arguments count
            // and formal parameters count.
            rt::object!(
                done_argc = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(pushed_argc)),
                    TNode::<Word32T>::from_t_node_int32_t(formal_count),
                )),
                done_argc,
                GotoHint::None,
            );
            // Update pushed args.
            TypedCodeAssemblerVariable::<Int32T>::assign(pushed_argc, formal_count);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_argc);
            bind!(this, done_argc);
        }
        // Update arguments count for c_entry to contain the number of arguments
        // including the receiver and the extra arguments.
        // Use unique_int32_constant instead of Int32Constant here in order to ensure
        // that the graph structure does not depend on the actual NUM_EXTRA_ARGS value
        // (Int32Constant uses cached nodes).
        let argc = CodeAssembler::int32_add(
            &raw mut (*this).base.base_code_assembler,
            TypedCodeAssemblerVariable::<Int32T>::value(pushed_argc),
            CodeAssembler::unique_int32_constant(
                &raw mut (*this).base.base_code_assembler,
                BuiltinExitFrameConstants::NUM_EXTRA_ARGS,
            ),
        );
        let builtin_exit_frame = true;
        let switch_to_central_stack = false;
        let centry = Builtins::CEntry(1, ArgvMode::Stack, builtin_exit_frame, switch_to_central_stack);
        const { assert!(BuiltinArguments::NEW_TARGET_INDEX == 0) };
        const { assert!(BuiltinArguments::TARGET_INDEX == 1) };
        // Code generator will take care of pushing padding on arm64.
        // Unconditionally push argc, target and new target as extra stack arguments.
        // They will be used by stack frame iterators when constructing stack trace.
        // additional stack arguments
        CodeAssembler::tail_call_builtin_t_node_object::<Int32T, WordT, Object, JSFunction, Smi>(
            &raw mut (*this).base.base_code_assembler,
            centry,
            TNode::<Object>::from_t_node_context(/* standard arguments for TailCallBuiltin */ context),
            argc,
            /* register arguments */ c_function,
            /* sp[0] */ new_target,
            /* sp[1] */ target,
            CodeStubAssembler::smi_from_int32(this as *mut CodeStubAssembler, argc),
        ); // sp[2]
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame0Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl AdaptorWithBuiltinExitFrame0Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame0_impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::generate_adaptor(this as *mut CppBuiltinsAdaptorAssembler, js_parameter_count(0));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::destroy(this as *mut CppBuiltinsAdaptorAssembler);
    }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame0(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AdaptorWithBuiltinExitFrame0Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AdaptorWithBuiltinExitFrame0".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1417,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AdaptorWithBuiltinExitFrame0);
        AdaptorWithBuiltinExitFrame0Assembler::generate_adaptor_with_builtin_exit_frame0_impl(assembler);
    }
}

impl AdaptorWithBuiltinExitFrame0Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::construct(this as *mut CppBuiltinsAdaptorAssembler, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame0Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame0Assembler) {
        AdaptorWithBuiltinExitFrame0Assembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame1Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl AdaptorWithBuiltinExitFrame1Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame1_impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::generate_adaptor(this as *mut CppBuiltinsAdaptorAssembler, js_parameter_count(1));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::destroy(this as *mut CppBuiltinsAdaptorAssembler);
    }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame1(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AdaptorWithBuiltinExitFrame1Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AdaptorWithBuiltinExitFrame1".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1421,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AdaptorWithBuiltinExitFrame1);
        AdaptorWithBuiltinExitFrame1Assembler::generate_adaptor_with_builtin_exit_frame1_impl(assembler);
    }
}

impl AdaptorWithBuiltinExitFrame1Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::construct(this as *mut CppBuiltinsAdaptorAssembler, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame1Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame1Assembler) {
        AdaptorWithBuiltinExitFrame1Assembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame2Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl AdaptorWithBuiltinExitFrame2Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame2_impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::generate_adaptor(this as *mut CppBuiltinsAdaptorAssembler, js_parameter_count(2));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::destroy(this as *mut CppBuiltinsAdaptorAssembler);
    }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame2(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AdaptorWithBuiltinExitFrame2Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AdaptorWithBuiltinExitFrame2".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1425,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AdaptorWithBuiltinExitFrame2);
        AdaptorWithBuiltinExitFrame2Assembler::generate_adaptor_with_builtin_exit_frame2_impl(assembler);
    }
}

impl AdaptorWithBuiltinExitFrame2Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::construct(this as *mut CppBuiltinsAdaptorAssembler, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame2Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame2Assembler) {
        AdaptorWithBuiltinExitFrame2Assembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame3Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl AdaptorWithBuiltinExitFrame3Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame3_impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::generate_adaptor(this as *mut CppBuiltinsAdaptorAssembler, js_parameter_count(3));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::destroy(this as *mut CppBuiltinsAdaptorAssembler);
    }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame3(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AdaptorWithBuiltinExitFrame3Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AdaptorWithBuiltinExitFrame3".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1429,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AdaptorWithBuiltinExitFrame3);
        AdaptorWithBuiltinExitFrame3Assembler::generate_adaptor_with_builtin_exit_frame3_impl(assembler);
    }
}

impl AdaptorWithBuiltinExitFrame3Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::construct(this as *mut CppBuiltinsAdaptorAssembler, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame3Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame3Assembler) {
        AdaptorWithBuiltinExitFrame3Assembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame4Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl AdaptorWithBuiltinExitFrame4Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame4_impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::generate_adaptor(this as *mut CppBuiltinsAdaptorAssembler, js_parameter_count(4));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::destroy(this as *mut CppBuiltinsAdaptorAssembler);
    }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame4(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AdaptorWithBuiltinExitFrame4Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AdaptorWithBuiltinExitFrame4".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1433,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AdaptorWithBuiltinExitFrame4);
        AdaptorWithBuiltinExitFrame4Assembler::generate_adaptor_with_builtin_exit_frame4_impl(assembler);
    }
}

impl AdaptorWithBuiltinExitFrame4Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::construct(this as *mut CppBuiltinsAdaptorAssembler, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame4Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame4Assembler) {
        AdaptorWithBuiltinExitFrame4Assembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdaptorWithBuiltinExitFrame5Assembler {
    pub base: CppBuiltinsAdaptorAssembler,
}

impl AdaptorWithBuiltinExitFrame5Assembler {
    pub unsafe fn generate_adaptor_with_builtin_exit_frame5_impl(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::generate_adaptor(this as *mut CppBuiltinsAdaptorAssembler, js_parameter_count(5));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CppBuiltinsAdaptorAssembler::destroy(this as *mut CppBuiltinsAdaptorAssembler);
    }
}

impl Generate {
    pub unsafe fn AdaptorWithBuiltinExitFrame5(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AdaptorWithBuiltinExitFrame5Assembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AdaptorWithBuiltinExitFrame5".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1437,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AdaptorWithBuiltinExitFrame5);
        AdaptorWithBuiltinExitFrame5Assembler::generate_adaptor_with_builtin_exit_frame5_impl(assembler);
    }
}

impl AdaptorWithBuiltinExitFrame5Assembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CppBuiltinsAdaptorAssembler::construct(this as *mut CppBuiltinsAdaptorAssembler, state);
    }
}

impl rt::Destroy for AdaptorWithBuiltinExitFrame5Assembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AdaptorWithBuiltinExitFrame5Assembler) {
        AdaptorWithBuiltinExitFrame5Assembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn NewHeapNumber(state: *mut CodeAssemblerState) {
        rt::object!(assembler = NewHeapNumberAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"NewHeapNumber".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1441,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::NewHeapNumber);
        NewHeapNumberAssembler::generate_new_heap_number_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewHeapNumberAssembler {
    pub base: CodeStubAssembler,
}

impl NewHeapNumberAssembler {
    pub unsafe fn generate_new_heap_number_impl(this: *mut Self) {
        let val = Self::unchecked_parameter(this, NewHeapNumberDescriptorParameterIndices::Value);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_float64_to_tagged(
                this as *mut CodeStubAssembler,
                val,
            )),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: NewHeapNumberDescriptorParameterIndices,
    ) -> TNode<Float64T> {
        CodeAssembler::unchecked_parameter::<Float64T>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for NewHeapNumberAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut NewHeapNumberAssembler) { NewHeapNumberAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInYoungGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl AllocateInYoungGenerationAssembler {
    pub unsafe fn generate_allocate_in_young_generation_impl(this: *mut Self) {
        let requested_size = Self::unchecked_parameter(this, AllocateDescriptorParameterIndices::RequestedSize);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_valid_positive_smi(this as *mut CodeStubAssembler, requested_size),
        );
        let allocation_flags = CodeAssembler::smi_constant_smi(
            &raw mut (*this).base.base_code_assembler,
            Smi::from_int(AllocationAlignment::TaggedAligned as i32),
        );
        CodeAssembler::tail_call_runtime::<Smi, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::AllocateInYoungGeneration,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::smi_from_int_ptr(this as *mut CodeStubAssembler, requested_size),
            allocation_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AllocateInYoungGeneration(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AllocateInYoungGenerationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AllocateInYoungGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1446,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::AllocateInYoungGeneration);
        AllocateInYoungGenerationAssembler::generate_allocate_in_young_generation_impl(assembler);
    }
}

impl AllocateInYoungGenerationAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AllocateInYoungGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocateInYoungGenerationAssembler) {
        AllocateInYoungGenerationAssembler::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocateInOldGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl AllocateInOldGenerationAssembler {
    pub unsafe fn generate_allocate_in_old_generation_impl(this: *mut Self) {
        let requested_size = Self::unchecked_parameter(this, AllocateDescriptorParameterIndices::RequestedSize);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_valid_positive_smi(this as *mut CodeStubAssembler, requested_size),
        );
        let runtime_flags = CodeAssembler::smi_constant_smi(
            &raw mut (*this).base.base_code_assembler,
            Smi::from_int(AllocationAlignment::TaggedAligned as i32),
        );
        CodeAssembler::tail_call_runtime::<Smi, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::AllocateInOldGeneration,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::smi_from_int_ptr(this as *mut CodeStubAssembler, requested_size),
            runtime_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AllocateInOldGeneration(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AllocateInOldGenerationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AllocateInOldGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1455,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::AllocateInOldGeneration);
        AllocateInOldGenerationAssembler::generate_allocate_in_old_generation_impl(assembler);
    }
}

impl AllocateInOldGenerationAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }
}

impl rt::Destroy for AllocateInOldGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocateInOldGenerationAssembler) { AllocateInOldGenerationAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn WasmAllocateInYoungGeneration(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmAllocateInYoungGenerationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmAllocateInYoungGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1465,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::WasmAllocateInYoungGeneration,
        );
        WasmAllocateInYoungGenerationAssembler::generate_wasm_allocate_in_young_generation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInYoungGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl WasmAllocateInYoungGenerationAssembler {
    pub unsafe fn generate_wasm_allocate_in_young_generation_impl(this: *mut Self) {
        let requested_size = Self::unchecked_parameter(this, AllocateDescriptorParameterIndices::RequestedSize);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_valid_positive_smi(this as *mut CodeStubAssembler, requested_size),
        );
        let allocation_flags = CodeAssembler::smi_constant_smi(
            &raw mut (*this).base.base_code_assembler,
            Smi::from_int(AllocationAlignment::TaggedAligned as i32),
        );
        CodeAssembler::tail_call_runtime::<Smi, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::AllocateInYoungGeneration,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::smi_from_int_ptr(this as *mut CodeStubAssembler, requested_size),
            allocation_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for WasmAllocateInYoungGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInYoungGenerationAssembler) {
        WasmAllocateInYoungGenerationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn WasmAllocateInOldGeneration(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmAllocateInOldGenerationAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmAllocateInOldGeneration".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1474,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::WasmAllocateInOldGeneration,
        );
        WasmAllocateInOldGenerationAssembler::generate_wasm_allocate_in_old_generation_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInOldGenerationAssembler {
    pub base: CodeStubAssembler,
}

impl WasmAllocateInOldGenerationAssembler {
    pub unsafe fn generate_wasm_allocate_in_old_generation_impl(this: *mut Self) {
        let requested_size = Self::unchecked_parameter(this, AllocateDescriptorParameterIndices::RequestedSize);
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_valid_positive_smi(this as *mut CodeStubAssembler, requested_size),
        );
        let runtime_flags = CodeAssembler::smi_constant_smi(
            &raw mut (*this).base.base_code_assembler,
            Smi::from_int(AllocationAlignment::TaggedAligned as i32),
        );
        CodeAssembler::tail_call_runtime::<Smi, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::AllocateInOldGeneration,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::smi_from_int_ptr(this as *mut CodeStubAssembler, requested_size),
            runtime_flags,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn unchecked_parameter(this: *mut Self, index: AllocateDescriptorParameterIndices) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for WasmAllocateInOldGenerationAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInOldGenerationAssembler) {
        WasmAllocateInOldGenerationAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn WasmAllocateInSharedHeap(state: *mut CodeAssemblerState) {
        rt::object!(assembler = WasmAllocateInSharedHeapAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"WasmAllocateInSharedHeap".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1483,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::WasmAllocateInSharedHeap);
        WasmAllocateInSharedHeapAssembler::generate_wasm_allocate_in_shared_heap_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmAllocateInSharedHeapAssembler {
    pub base: CodeStubAssembler,
}

impl WasmAllocateInSharedHeapAssembler {
    pub unsafe fn generate_wasm_allocate_in_shared_heap_impl(this: *mut Self) {
        let requested_size =
            Self::unchecked_parameter(this, WasmAllocateSharedDescriptorParameterIndices::RequestedSize);
        let alignment = Self::parameter(
            this,
            WasmAllocateSharedDescriptorParameterIndices::Alignment,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1174_VALUE.p() }),
        );
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::is_valid_positive_smi(this as *mut CodeStubAssembler, requested_size),
        );
        CodeAssembler::tail_call_runtime::<Smi, Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::AllocateInSharedHeap,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            CodeStubAssembler::smi_from_int_ptr(this as *mut CodeStubAssembler, requested_size),
            alignment,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: WasmAllocateSharedDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::parameter::<Smi>(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: WasmAllocateSharedDescriptorParameterIndices,
    ) -> TNode<IntPtrT> {
        CodeAssembler::unchecked_parameter::<IntPtrT>(&raw mut (*this).base.base_code_assembler, index as i32)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for WasmAllocateInSharedHeapAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmAllocateInSharedHeapAssembler) { WasmAllocateInSharedHeapAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortAssembler {
    pub base: CodeStubAssembler,
}

impl AbortAssembler {
    pub unsafe fn generate_abort_impl(this: *mut Self) {
        let message_id = Self::parameter(
            this,
            AbortDescriptorParameterIndices::MessageOrMessageId,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_612_VALUE.p() }),
        );
        CodeAssembler::tail_call_runtime_object_function_id::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::Abort,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            message_id,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn Abort(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AbortAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"Abort".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1492,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::Abort);
        AbortAssembler::generate_abort_impl(assembler);
    }
}

impl AbortAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: AbortDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::parameter::<Smi>(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AbortAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortAssembler) { AbortAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbortCSADcheckAssembler {
    pub base: CodeStubAssembler,
}

impl AbortCSADcheckAssembler {
    pub unsafe fn generate_abort_csa_dcheck_impl(this: *mut Self) {
        let message = Self::parameter(
            this,
            AbortDescriptorParameterIndices::MessageOrMessageId,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1369_VALUE.p() }),
        );
        CodeAssembler::tail_call_runtime_object_function_id::<String>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::AbortCSADcheck,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(this as *mut CodeStubAssembler)),
            message,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

impl Generate {
    pub unsafe fn AbortCSADcheck(state: *mut CodeAssemblerState) {
        rt::object!(assembler = AbortCSADcheckAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AbortCSADcheck".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1497,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::AbortCSADcheck);
        AbortCSADcheckAssembler::generate_abort_csa_dcheck_impl(assembler);
    }
}

impl AbortCSADcheckAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: AbortDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AbortCSADcheckAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbortCSADcheckAssembler) { AbortCSADcheckAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn CEntry_Return1_ArgvOnStack_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 1, ArgvMode::Stack, false, false);
    }

    pub unsafe fn CEntry_Return1_ArgvOnStack_BuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 1, ArgvMode::Stack, true, false);
    }

    pub unsafe fn CEntry_Return1_ArgvInRegister_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 1, ArgvMode::Register, false, false);
    }

    pub unsafe fn CEntry_Return2_ArgvOnStack_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 2, ArgvMode::Stack, false, false);
    }

    pub unsafe fn CEntry_Return2_ArgvInRegister_NoBuiltinExit(masm: *mut MacroAssembler) {
        Self::CEntry(masm, 2, ArgvMode::Register, false, false);
    }

    pub unsafe fn WasmCEntry(masm: *mut MacroAssembler) { Self::CEntry(masm, 1, ArgvMode::Stack, false, true); }

    pub unsafe fn BaselineLeaveFrame(masm: *mut MacroAssembler) { emit_return_baseline(masm); }

    pub unsafe fn MaglevOptimizeCodeOrTailCallOptimizedCodeSlot(masm: *mut MacroAssembler) {
        MacroAssembler::trap(masm);
    }

    pub unsafe fn MaglevFunctionEntryStackCheck_WithoutNewTarget(masm: *mut MacroAssembler) {
        Self::MaglevFunctionEntryStackCheck(masm, false);
    }

    pub unsafe fn MaglevFunctionEntryStackCheck_WithNewTarget(masm: *mut MacroAssembler) {
        Self::MaglevFunctionEntryStackCheck(masm, true);
    }

    /// ES6 [[Get]] operation.
    pub unsafe fn GetProperty(state: *mut CodeAssemblerState) {
        // ES6 [[Get]] operation.
        rt::object!(assembler = GetPropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1563,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GetProperty);
        GetPropertyAssembler::generate_get_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssembler {
    pub base: CodeStubAssembler,
}

impl GetPropertyAssembler {
    pub unsafe fn generate_get_property_impl(this: *mut Self) {
        let object = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            GetPropertyDescriptorParameterIndices::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_28_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            GetPropertyDescriptorParameterIndices::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2003_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            GetPropertyDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_472_VALUE.p() }),
        );
        // TODO(duongn): consider tailcalling to GetPropertyWithReceiver(object,
        // object, key, OnNonExistent::ReturnUndefined).
        rt::object!(
            if_notfound = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            function_10<Name>,
            lookup_property_in_holder =
                function_10::<Name>::construct::<GetPropertyAssemblerGenerateGetPropertyImplClosure>(
                    GetPropertyAssemblerGenerateGetPropertyImplClosure { this_: this, context }
                )
        );
        rt::object!(
            function_10<IntPtrT>,
            lookup_element_in_holder =
                function_10::<IntPtrT>::construct::<GetPropertyAssemblerGenerateGetPropertyImplClosure_2>(
                    GetPropertyAssemblerGenerateGetPropertyImplClosure_2 { this_: this }
                )
        );
        CodeStubAssembler::try_prototype_chain_lookup(
            this as *mut CodeStubAssembler,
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
        bind!(this, if_notfound);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, if_slow);
        CodeAssembler::tail_call_runtime_function_id_t_node::<UnionHeapNumberBigInt>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GetProperty,
            TNode::<Object>::from_t_node_context(context),
            object,
            key,
        );
        bind!(this, if_proxy);
        // Convert the {key} to a Name first.
        let name = CodeAssembler::call_builtin_object::<Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ToName,
            TNode::<Object>::from_t_node_context(context),
            key,
        );
        // The {object} is a JSProxy instance, look up the {name} on it, passing
        // {object} both as receiver and holder. If {name} is absent we can safely
        // return undefined from here.
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Object, UnionHeapNumberBigInt, Smi>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ProxyGetProperty,
            TNode::<Object>::from_t_node_context(context),
            object,
            name,
            object,
            CodeAssembler::smi_constant_on_non_existent(
                &raw mut (*this).base.base_code_assembler,
                OnNonExistent::ReturnUndefined,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssemblerGenerateGetPropertyImplClosure {
    pub this_: *mut GetPropertyAssembler,
    pub context: TNode<Context>,
}

impl GetPropertyAssemblerGenerateGetPropertyImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        unique_name: TNode<Name>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*(*this).this_).base.base_code_assembler
            )
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // If we get here then it's guaranteed that |object| (and thus the
        // |receiver|) is a JSReceiver.
        CodeStubAssembler::try_get_own_property(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(receiver),
            <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                UnionBigInt_2,
            >(
                &raw mut (*(*this).this_).base.base_code_assembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            holder_map,
            holder_instance_type,
            unique_name,
            if_found,
            var_value,
            next_holder,
            if_bailout,
            ExpectedReceiverMode::ExpectingJSReceiver,
        );
        bind_4!(this, if_found);
        CodeAssembler::return_(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyAssemblerGenerateGetPropertyImplClosure_2 {
    pub this_: *mut GetPropertyAssembler,
}

impl GetPropertyAssemblerGenerateGetPropertyImplClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        // Not supported yet.
        CodeStubAssembler::use_((*this).this_ as *mut CodeStubAssembler, next_holder);
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, if_bailout);
    }
}

impl GetPropertyAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 [[Get]] operation.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: GetPropertyDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ES6 [[Get]] operation.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GetPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertyAssembler) { GetPropertyAssembler::destroy(this) }
}

pub trait Call<T>: Sized {
    unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<T>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    );
}

impl Call<Name> for GetPropertyAssemblerGenerateGetPropertyImplClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        unique_name: TNode<Name>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        GetPropertyAssemblerGenerateGetPropertyImplClosure::call(
            this,
            receiver,
            holder,
            holder_map,
            holder_instance_type,
            unique_name,
            next_holder,
            if_bailout,
        )
    }
}

impl Call<IntPtrT> for GetPropertyAssemblerGenerateGetPropertyImplClosure_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        GetPropertyAssemblerGenerateGetPropertyImplClosure_2::call(
            this,
            receiver,
            holder,
            holder_map,
            holder_instance_type,
            index,
            next_holder,
            if_bailout,
        )
    }
}

impl Generate {
    /// ES6 [[Get]] operation with Receiver.
    pub unsafe fn GetPropertyWithReceiver(state: *mut CodeAssemblerState) {
        // ES6 [[Get]] operation with Receiver.
        rt::object!(assembler = GetPropertyWithReceiverAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetPropertyWithReceiver".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1622,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GetPropertyWithReceiver);
        GetPropertyWithReceiverAssembler::generate_get_property_with_receiver_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssembler {
    pub base: CodeStubAssembler,
}

impl GetPropertyWithReceiverAssembler {
    pub unsafe fn generate_get_property_with_receiver_impl(this: *mut Self) {
        let object = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_785_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1311_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1535_VALUE.p() }),
        );
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_828_VALUE.p() }),
        );
        let on_non_existent = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_8::OnNonExistent,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1613_VALUE.p() }),
        );
        rt::object!(
            if_notfound = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_proxy = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            if_slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            function_10<Name>,
            lookup_property_in_holder = function_10::<Name>::construct::<
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure,
            >(
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure { this_: this, context }
            )
        );
        rt::object!(
            function_10<IntPtrT>,
            lookup_element_in_holder = function_10::<IntPtrT>::construct::<
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2,
            >(
                GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 { this_: this }
            )
        );
        CodeStubAssembler::try_prototype_chain_lookup(
            this as *mut CodeStubAssembler,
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
        bind!(this, if_notfound);
        rt::object!(
            throw_reference_error = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(on_non_existent),
                TNode::<UnionObject>::from_t_node_smi(CodeAssembler::smi_constant_on_non_existent(
                    &raw mut (*this).base.base_code_assembler,
                    OnNonExistent::ThrowReferenceError,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_919_VALUE.p() }),
            )),
            throw_reference_error,
            GotoHint::None,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                this as *mut CodeStubAssembler,
            )),
        );
        bind!(this, throw_reference_error);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_runtime_object_function_id_2::<Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::ThrowReferenceError,
                TNode::<Object>::from_t_node_context(context),
                key,
            ),
        );
        bind!(this, if_slow);
        CodeAssembler::tail_call_runtime_object_js_any_object(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GetPropertyWithReceiver,
            TNode::<Object>::from_t_node_context(context),
            object,
            key,
            receiver,
            on_non_existent,
        );
        bind!(this, if_proxy);
        // Convert the {key} to a Name first.
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_builtin_object::<Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::ToName,
                TNode::<Object>::from_t_node_context(context),
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Proxy cannot handle private symbol so bailout.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<HeapObject>::from_t_node_name(name),
            )),
            if_slow,
            GotoHint::None,
        );
        // The {object} is a JSProxy instance, look up the {name} on it, passing
        // {object} both as receiver and holder. If {name} is absent we can safely
        // return undefined from here.
        CodeAssembler::tail_call_builtin::<UnionHeapNumberBigInt, Name, UnionHeapNumberBigInt, Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::ProxyGetProperty,
            TNode::<Object>::from_t_node_context(context),
            object,
            name,
            receiver,
            on_non_existent,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure {
    pub this_: *mut GetPropertyWithReceiverAssembler,
    pub context: TNode<Context>,
}

impl GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        unique_name: TNode<Name>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                &raw mut (*(*this).this_).base.base_code_assembler
            )
        );
        rt::object!(
            if_found = CodeAssemblerLabel::construct(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::try_get_own_property(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_any_not_smi(receiver),
            <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                UnionBigInt_2,
            >(
                &raw mut (*(*this).this_).base.base_code_assembler,
                holder,
                rt::EMPTY.as_ptr(),
            )),
            holder_map,
            holder_instance_type,
            unique_name,
            if_found,
            var_value,
            next_holder,
            if_bailout,
            ExpectedReceiverMode::ExpectingAnyReceiver,
        );
        bind_4!(this, if_found);
        CodeAssembler::return_(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 {
    pub this_: *mut GetPropertyWithReceiverAssembler,
}

impl GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        // Not supported yet.
        CodeStubAssembler::use_((*this).this_ as *mut CodeStubAssembler, next_holder);
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, if_bailout);
    }
}

impl GetPropertyWithReceiverAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 [[Get]] operation with Receiver.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_8,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ES6 [[Get]] operation with Receiver.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GetPropertyWithReceiverAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetPropertyWithReceiverAssembler) { GetPropertyWithReceiverAssembler::destroy(this) }
}

impl Call<Name> for GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        unique_name: TNode<Name>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure::call(
            this,
            receiver,
            holder,
            holder_map,
            holder_instance_type,
            unique_name,
            next_holder,
            if_bailout,
        )
    }
}

impl Call<IntPtrT> for GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        receiver: TNode<UnionBigInt_2>,
        holder: TNode<UnionBigInt_2>,
        holder_map: TNode<Map>,
        holder_instance_type: TNode<Int32T>,
        index: TNode<IntPtrT>,
        next_holder: *mut CodeAssemblerLabel,
        if_bailout: *mut CodeAssemblerLabel,
    ) {
        GetPropertyWithReceiverAssemblerGenerateGetPropertyWithReceiverImplClosure_2::call(
            this,
            receiver,
            holder,
            holder_map,
            holder_instance_type,
            index,
            next_holder,
            if_bailout,
        )
    }
}

impl Generate {
    /// ES6 [[Set]] operation.
    pub unsafe fn SetProperty(state: *mut CodeAssemblerState) {
        // ES6 [[Set]] operation.
        rt::object!(assembler = SetPropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"SetProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1692,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::SetProperty);
        SetPropertyAssembler::generate_set_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPropertyAssembler {
    pub base: CodeStubAssembler,
}

impl SetPropertyAssembler {
    pub unsafe fn generate_set_property_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1671_VALUE.p() }),
        );
        let receiver = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_63_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1638_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1025_VALUE.p() }),
        );
        KeyedStoreGenericGenerator::set_property(
            CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
            context,
            receiver,
            key,
            value,
            LanguageMode::Strict,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_19,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ES6 [[Set]] operation.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 [[Set]] operation.
    }
}

impl rt::Destroy for SetPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPropertyAssembler) { SetPropertyAssembler::destroy(this) }
}

impl Generate {
    /// ES6 CreateDataProperty(), specialized for the case where objects are still
    /// being initialized, and have not yet been made accessible to the user. Thus,
    /// any operation here should be unobservable until after the object has been
    /// returned.
    pub unsafe fn CreateDataProperty(state: *mut CodeAssemblerState) {
        // ES6 CreateDataProperty(), specialized for the case where objects are still
        // being initialized, and have not yet been made accessible to the user. Thus,
        // any operation here should be unobservable until after the object has been
        // returned.
        rt::object!(assembler = CreateDataPropertyAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CreateDataProperty".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1706,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::CreateDataProperty);
        CreateDataPropertyAssembler::generate_create_data_property_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateDataPropertyAssembler {
    pub base: CodeStubAssembler,
}

impl CreateDataPropertyAssembler {
    pub unsafe fn generate_create_data_property_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_521_VALUE.p() }),
        );
        let receiver = Self::parameter::<JSObject>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1277_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1941_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_17::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_379_VALUE.p() }),
        );
        KeyedStoreGenericGenerator::create_data_property(
            CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
            context,
            receiver,
            key,
            value,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // ES6 CreateDataProperty(), specialized for the case where objects are still
        // being initialized, and have not yet been made accessible to the user. Thus,
        // any operation here should be unobservable until after the object has been
        // returned.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_17,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // ES6 CreateDataProperty(), specialized for the case where objects are still
        // being initialized, and have not yet been made accessible to the user. Thus,
        // any operation here should be unobservable until after the object has been
        // returned.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CreateDataPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CreateDataPropertyAssembler) { CreateDataPropertyAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn FindNonDefaultConstructorOrConstruct(state: *mut CodeAssemblerState) {
        rt::object!(assembler = FindNonDefaultConstructorOrConstructAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"FindNonDefaultConstructorOrConstruct".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1716,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::FindNonDefaultConstructorOrConstruct,
        );
        FindNonDefaultConstructorOrConstructAssembler::generate_find_non_default_constructor_or_construct_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructAssembler {
    pub base: CodeStubAssembler,
}

impl FindNonDefaultConstructorOrConstructAssembler {
    pub unsafe fn generate_find_non_default_constructor_or_construct_impl(this: *mut Self) {
        let this_function = Self::parameter::<JSFunction>(
            this,
            FindNonDefaultConstructorOrConstructDescriptorParameterIndices::ThisFunction,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_784_VALUE.p() }),
        );
        let new_target = Self::parameter::<Object>(
            this,
            FindNonDefaultConstructorOrConstructDescriptorParameterIndices::NewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_114_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            FindNonDefaultConstructorOrConstructDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1190_VALUE.p() }),
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            constructor = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            found_default_base_ctor = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                constructor as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            found_something_else = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                constructor as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::find_non_default_constructor(
            this as *mut CodeStubAssembler,
            this_function,
            constructor,
            found_default_base_ctor,
            found_something_else,
        );
        bind!(this, found_default_base_ctor);
        // Create an object directly, without calling the default base ctor.
        let instance = CodeAssembler::call_builtin::<Object, Object, Object>(
            &raw mut (*this).base.base_code_assembler,
            builtin::FastNewObject,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(constructor),
            new_target,
        );
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_true_read_only(CodeStubAssembler::true_constant(
                this as *mut CodeStubAssembler,
            )),
            instance,
        );
        bind!(this, found_something_else);
        // Not a base ctor (or bailed out).
        CodeAssembler::return_with_value2(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_false_read_only(CodeStubAssembler::false_constant(
                this as *mut CodeStubAssembler,
            )),
            TypedCodeAssemblerVariable::<Object>::value(constructor),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: FindNonDefaultConstructorOrConstructDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for FindNonDefaultConstructorOrConstructAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindNonDefaultConstructorOrConstructAssembler) {
        FindNonDefaultConstructorOrConstructAssembler::destroy(this)
    }
}

impl Generate {
    /// Dispatcher for different implementations of the [[GetOwnProperty]] internal
    /// method, returning a PropertyDescriptorObject (a Struct representation of the
    /// spec PropertyDescriptor concept)
    pub unsafe fn GetOwnPropertyDescriptor(state: *mut CodeAssemblerState) {
        // Dispatcher for different implementations of the [[GetOwnProperty]] internal
        // method, returning a PropertyDescriptorObject (a Struct representation of the
        // spec PropertyDescriptor concept)
        rt::object!(assembler = GetOwnPropertyDescriptorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"GetOwnPropertyDescriptor".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1746,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::GetOwnPropertyDescriptor);
        GetOwnPropertyDescriptorAssembler::generate_get_own_property_descriptor_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetOwnPropertyDescriptorAssembler {
    pub base: CodeStubAssembler,
}

impl GetOwnPropertyDescriptorAssembler {
    pub unsafe fn generate_get_own_property_descriptor_impl(this: *mut Self) {
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_38::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1855_VALUE.p() }),
        );
        let receiver = Self::parameter::<JSReceiver>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_38::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_936_VALUE.p() }),
        );
        let key = Self::parameter::<Name>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_38::Key,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_927_VALUE.p() }),
        );
        rt::object!(
            call_runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let map = CodeStubAssembler::load_map(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_receiver(receiver),
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            call_runtime,
            GotoHint::None,
        );
        CodeAssembler::tail_call_builtin_builtin::<JSReceiver, Name>(
            &raw mut (*this).base.base_code_assembler,
            builtin::OrdinaryGetOwnPropertyDescriptor,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
        );
        bind!(this, call_runtime);
        CodeAssembler::tail_call_runtime::<JSReceiver, Name>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::GetOwnPropertyDescriptorObject,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
        // Dispatcher for different implementations of the [[GetOwnProperty]] internal
        // method, returning a PropertyDescriptorObject (a Struct representation of the
        // spec PropertyDescriptor concept)
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_38,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Dispatcher for different implementations of the [[GetOwnProperty]] internal
        // method, returning a PropertyDescriptorObject (a Struct representation of the
        // spec PropertyDescriptor concept)
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for GetOwnPropertyDescriptorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut GetOwnPropertyDescriptorAssembler) { GetOwnPropertyDescriptorAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn CheckMaglevType(state: *mut CodeAssemblerState) {
        rt::object!(assembler = CheckMaglevTypeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"CheckMaglevType".as_ptr(),
            c"../../src/builtins/builtins-internal-gen.cc".as_ptr(),
            1765,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::CheckMaglevType);
        CheckMaglevTypeAssembler::generate_check_maglev_type_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMaglevTypeAssembler {
    pub base: CodeStubAssembler,
}

impl CheckMaglevTypeAssembler {
    pub unsafe fn generate_check_maglev_type_impl(this: *mut Self) {
        let mut object = Self::parameter::<Object>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_36::Object,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_243_VALUE.p() }),
        );
        let mut expected_type_smi = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_36::Type,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1764_VALUE.p() }),
        );
        let mut expected_type = CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, expected_type_smi);
        rt::object!(
            is_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_heap_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_string = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_symbol = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_big_int = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_oddball = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_context = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_js_receiver = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            is_other_heap_object = CodeAssemblerLabel::construct(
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
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            is_smi,
            GotoHint::None,
        );
        let heap_object = cast_2!(this, object);
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, heap_object);
        let instance_type = CodeStubAssembler::load_map_instance_type(this as *mut CodeStubAssembler, map);
        let bit_field = CodeStubAssembler::load_map_bit_field(this as *mut CodeStubAssembler, map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    instance_types::HEAP_NUMBER_TYPE as i32,
                )),
            )),
            is_heap_number,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    instance_types::FIRST_NONSTRING_TYPE as i32,
                )),
            )),
            is_string,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    instance_types::SYMBOL_TYPE as i32,
                )),
            )),
            is_symbol,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    instance_types::BIGINT_TYPE as i32,
                )),
            )),
            is_big_int,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    instance_types::ODDBALL_TYPE as i32,
                )),
            )),
            is_oddball,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_in_range_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                instance_types::FIRST_CONTEXT_TYPE,
                instance_types::LAST_CONTEXT_TYPE,
            )),
            is_context,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_receiver_instance_type(
                this as *mut CodeStubAssembler,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            is_js_receiver,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, is_other_heap_object);
        let check_type = GenerateCheckMaglevTypeImplClosure {
            this_: this,
            expected_type: &raw mut expected_type,
            done,
            object: &raw mut object,
            expected_type_smi: &raw mut expected_type_smi,
        };
        bind!(this, is_smi);
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::SMI);
        bind!(this, is_heap_number);
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::HEAP_NUMBER);
        bind!(this, is_string);
        // TODO(477184397): Check String subtypes
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::STRING);
        bind!(this, is_symbol);
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::SYMBOL);
        bind!(this, is_big_int);
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::BIGINT);
        bind!(this, is_oddball);
        {
            rt::object!(
                is_null = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_undefined = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(object),
                    TNode::<UnionObject>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_144_VALUE.p() }),
                )),
                is_null,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_object(object),
                    TNode::<UnionObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                        this as *mut CodeStubAssembler,
                    )),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1029_VALUE.p() }),
                )),
                is_undefined,
                GotoHint::None,
            );
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::BOOLEAN);
            bind!(this, is_null);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::NULL);
            bind!(this, is_undefined);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::UNDEFINED);
        }
        bind!(this, is_context);
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::CONTEXT);
        bind!(this, is_js_receiver);
        {
            rt::object!(
                is_js_array = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_js_data_view = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_primitive_wrapper = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_js_function = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_string_wrapper = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_other_callable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                is_js_generator_object = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        instance_types::JS_ARRAY_TYPE as i32,
                    )),
                )),
                is_js_array,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        instance_types::JS_DATA_VIEW_TYPE as i32,
                    )),
                )),
                is_js_data_view,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
                    )),
                )),
                is_primitive_wrapper,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
                    )),
                )),
                is_js_generator_object,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_in_range_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_uint16_t(instance_type),
                    instance_types::FIRST_JS_FUNCTION_TYPE,
                    instance_types::LAST_JS_FUNCTION_TYPE,
                )),
                is_js_function,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    this as *mut CodeStubAssembler,
                    TNode::<Word32T>::from_t_node_int32_t(bit_field),
                    BitFieldBool0U8::MASK_BOOL as u32,
                )),
                is_other_callable,
                GotoHint::None,
            );
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::OTHER_JS_RECEIVER);
            bind!(this, is_js_array);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::JS_ARRAY);
            bind!(this, is_js_data_view);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::JS_DATA_VIEW);
            bind!(this, is_primitive_wrapper);
            {
                let kind = CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, map);
                rt::object!(
                    check_wrapper = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(kind),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            ElementsKind::FAST_STRING_WRAPPER_ELEMENTS as i32,
                        )),
                    )),
                    is_string_wrapper,
                    GotoHint::None,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_int32_t(kind),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS as i32,
                        )),
                    )),
                    is_string_wrapper,
                    GotoHint::None,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, check_wrapper);
                bind!(this, check_wrapper);
                GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::OTHER_JS_RECEIVER);
            }
            bind!(this, is_js_function);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::JS_FUNCTION);
            bind!(this, is_string_wrapper);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::STRING_WRAPPER);
            bind!(this, is_js_generator_object);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::JS_GENERATOR_OBJECT);
            bind!(this, is_other_callable);
            GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::OTHER_CALLABLE);
        }
        bind!(this, is_other_heap_object);
        GenerateCheckMaglevTypeImplClosure::call(&raw const check_type, node_type::OTHER_HEAP_OBJECT);
        bind!(this, done);
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, object);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateCheckMaglevTypeImplClosure {
    pub this_: *mut CheckMaglevTypeAssembler,
    pub expected_type: *mut TNode<Int32T>,
    pub done: *mut CodeAssemblerLabel,
    pub object: *mut TNode<Object>,
    pub expected_type_smi: *mut TNode<Smi>,
}

impl GenerateCheckMaglevTypeImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, actual_type: NodeType) {
        // The actual type is accurate (only 1 bit set) unless it's a string (see
        // TODO below).
        let actual_type_int32 = TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
            &raw mut (*(*this).this_).base.base_code_assembler,
            actual_type as i32,
        ));
        CodeAssembler::goto_if(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssembler::word32_and_word32_t_word32_t(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(*(*this).expected_type),
                    actual_type_int32,
                ),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    0,
                )),
            )),
            (*this).done,
            GotoHint::None,
        );
        CodeStubAssembler::print_str((*this).this_ as *mut CodeStubAssembler, c"CheckMaglevType failed".as_ptr());
        CodeStubAssembler::print(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<UnionHeapObject>::from_t_node_object(*(*this).object),
        );
        CodeStubAssembler::print_str_with_tagged_value(
            (*this).this_ as *mut CodeStubAssembler,
            c"Expected type: ".as_ptr(),
            TNode::<UnionHeapObject>::from_t_node_smi(*(*this).expected_type_smi),
        );
        CodeStubAssembler::print_str_with_tagged_value(
            (*this).this_ as *mut CodeStubAssembler,
            c"Actual type: ".as_ptr(),
            TNode::<UnionHeapObject>::from_t_node_smi(CodeAssembler::smi_constant_smi(
                &raw mut (*(*this).this_).base.base_code_assembler,
                Smi::from_enum_node_type(actual_type),
            )),
        );
        CodeAssembler::unreachable(&raw mut (*(*this).this_).base.base_code_assembler);
    }
}

impl CheckMaglevTypeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_36,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for CheckMaglevTypeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CheckMaglevTypeAssembler) { CheckMaglevTypeAssembler::destroy(this) }
}
