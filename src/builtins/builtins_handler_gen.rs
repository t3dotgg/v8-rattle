// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-handler-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_5};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1023_VALUE, SOURCE_LOCATION_IMPL_1048_VALUE, SOURCE_LOCATION_IMPL_1094_VALUE,
    SOURCE_LOCATION_IMPL_1118_VALUE, SOURCE_LOCATION_IMPL_113_VALUE, SOURCE_LOCATION_IMPL_1154_VALUE,
    SOURCE_LOCATION_IMPL_1156_VALUE, SOURCE_LOCATION_IMPL_1225_VALUE, SOURCE_LOCATION_IMPL_1239_VALUE,
    SOURCE_LOCATION_IMPL_1344_VALUE, SOURCE_LOCATION_IMPL_1365_VALUE, SOURCE_LOCATION_IMPL_1385_VALUE,
    SOURCE_LOCATION_IMPL_1430_VALUE, SOURCE_LOCATION_IMPL_1439_VALUE, SOURCE_LOCATION_IMPL_147_VALUE,
    SOURCE_LOCATION_IMPL_1485_VALUE, SOURCE_LOCATION_IMPL_1533_VALUE, SOURCE_LOCATION_IMPL_156_VALUE,
    SOURCE_LOCATION_IMPL_1620_VALUE, SOURCE_LOCATION_IMPL_1634_VALUE, SOURCE_LOCATION_IMPL_1661_VALUE,
    SOURCE_LOCATION_IMPL_1682_VALUE, SOURCE_LOCATION_IMPL_1690_VALUE, SOURCE_LOCATION_IMPL_1695_VALUE,
    SOURCE_LOCATION_IMPL_1783_VALUE, SOURCE_LOCATION_IMPL_1833_VALUE, SOURCE_LOCATION_IMPL_1842_VALUE,
    SOURCE_LOCATION_IMPL_1874_VALUE, SOURCE_LOCATION_IMPL_1908_VALUE, SOURCE_LOCATION_IMPL_1939_VALUE,
    SOURCE_LOCATION_IMPL_1943_VALUE, SOURCE_LOCATION_IMPL_1977_VALUE, SOURCE_LOCATION_IMPL_2000_VALUE,
    SOURCE_LOCATION_IMPL_2031_VALUE, SOURCE_LOCATION_IMPL_2056_VALUE, SOURCE_LOCATION_IMPL_208_VALUE,
    SOURCE_LOCATION_IMPL_218_VALUE, SOURCE_LOCATION_IMPL_248_VALUE, SOURCE_LOCATION_IMPL_269_VALUE,
    SOURCE_LOCATION_IMPL_308_VALUE, SOURCE_LOCATION_IMPL_410_VALUE, SOURCE_LOCATION_IMPL_425_VALUE,
    SOURCE_LOCATION_IMPL_440_VALUE, SOURCE_LOCATION_IMPL_505_VALUE, SOURCE_LOCATION_IMPL_521_VALUE,
    SOURCE_LOCATION_IMPL_547_VALUE, SOURCE_LOCATION_IMPL_576_VALUE, SOURCE_LOCATION_IMPL_578_VALUE,
    SOURCE_LOCATION_IMPL_599_VALUE, SOURCE_LOCATION_IMPL_647_VALUE, SOURCE_LOCATION_IMPL_64_VALUE,
    SOURCE_LOCATION_IMPL_69_VALUE, SOURCE_LOCATION_IMPL_761_VALUE, SOURCE_LOCATION_IMPL_76_VALUE,
    SOURCE_LOCATION_IMPL_772_VALUE, SOURCE_LOCATION_IMPL_776_VALUE, SOURCE_LOCATION_IMPL_799_VALUE,
    SOURCE_LOCATION_IMPL_865_VALUE, SOURCE_LOCATION_IMPL_919_VALUE, SOURCE_LOCATION_IMPL_92_VALUE,
    SOURCE_LOCATION_IMPL_946_VALUE, SOURCE_LOCATION_IMPL_97_VALUE, SOURCE_LOCATION_IMPL_985_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_19, LoadWithVectorDescriptorParameterIndices,
    StoreTransitionDescriptorParameterIndices, StoreWithVectorDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{Int32T, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint16T, Uint32T};
use crate::src::common::globals::{
    BITS_PER_BYTE, BranchHint, GotoHint, KeyedAccessStoreMode, store_mode_supports_type_array,
};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, MessageWithSourceLocation,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::flags::flags::FlagValues;
use crate::src::ic::keyed_store_generic::{
    DefineKeyedOwnGenericGenerator, DefineNamedOwnICNoFeedbackGenerator, KeyedStoreMegamorphicGenerator,
    StoreICNoFeedbackGenerator,
};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, is_typed_array_or_rab_gsab_typed_array_elements_kind};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::JSAny;
use crate::src::runtime::runtime::FunctionId;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(HandlerBuiltinsAssembler, base: CodeStubAssembler);

impl HandlerBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl Generate {
    pub unsafe fn LoadIC_StringLength(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LoadICStringLengthAssembler::construct(state));
        state.set_initial_debug_information(
            c"LoadIC_StringLength".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            46,
        );
        assembler.emit_builtin_prolog(builtin::LoadIC_StringLength);
        assembler.generate_load_ic_string_length_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICStringLengthAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LoadICStringLengthAssembler, base: CodeStubAssembler);

impl LoadICStringLengthAssembler {
    pub unsafe fn generate_load_ic_string_length_impl(&self) {
        let string = self.parameter(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_410_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_smi(self.load_string_length_as_smi(string)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter::<String>(self, index as i32, loc)
    }
}

impl rt::Destroy for LoadICStringLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICStringLengthAssembler) { LoadICStringLengthAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn LoadIC_StringWrapperLength(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LoadICStringWrapperLengthAssembler::construct(state));
        state.set_initial_debug_information(
            c"LoadIC_StringWrapperLength".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            51,
        );
        assembler.emit_builtin_prolog(builtin::LoadIC_StringWrapperLength);
        assembler.generate_load_ic_string_wrapper_length_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICStringWrapperLengthAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LoadICStringWrapperLengthAssembler, base: CodeStubAssembler);

impl LoadICStringWrapperLengthAssembler {
    pub unsafe fn generate_load_ic_string_wrapper_length_impl(&self) {
        let value = self.parameter(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1690_VALUE.p() }),
        );
        let string = cast!(self, self.load_js_primitive_wrapper_value(value), Object, String);
        self.return_(TNode::from_t_node_smi(self.load_string_length_as_smi(string)));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSPrimitiveWrapper> {
        CodeAssembler::parameter::<JSPrimitiveWrapper>(self, index as i32, loc)
    }
}

impl rt::Destroy for LoadICStringWrapperLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICStringWrapperLengthAssembler) {
        LoadICStringWrapperLengthAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        KeyedStoreMegamorphicGenerator::generate(state);
    }

    pub unsafe fn DefineKeyedOwnIC_Megamorphic(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        DefineKeyedOwnGenericGenerator::generate(state);
    }

    pub unsafe fn StoreIC_NoFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        StoreICNoFeedbackGenerator::generate(state);
    }

    /// For the "no feedback" case, we don't need to distinguish between "in literal"
    /// and "not in literal".
    pub unsafe fn DefineNamedOwnIC_NoFeedback(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        DefineNamedOwnICNoFeedbackGenerator::generate(state);
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn dispatch_for_elements_kind_transition(
        &self,
        from_kind: TNode<Int32T>,
        to_kind: TNode<Int32T>,
        case_function: Ptr<function_5<*const __policy_storage, u8, u8>>,
    ) {
        const { assert!(size_of::<ElementsKind>() == size_of::<u8>()) };
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_unknown_type =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut combined_elements_kinds: [i32; 12] = [
            ((ElementsKind::PACKED_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_SMI_ELEMENTS as i32,
            ((ElementsKind::PACKED_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::PACKED_DOUBLE_ELEMENTS as i32,
            ((ElementsKind::PACKED_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            ((ElementsKind::PACKED_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::PACKED_ELEMENTS as i32,
            ((ElementsKind::PACKED_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_ELEMENTS as i32,
            ((ElementsKind::HOLEY_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            ((ElementsKind::HOLEY_SMI_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_ELEMENTS as i32,
            ((ElementsKind::PACKED_DOUBLE_ELEMENTS as i32) << BITS_PER_BYTE)
                | ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            ((ElementsKind::PACKED_DOUBLE_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::PACKED_ELEMENTS as i32,
            ((ElementsKind::PACKED_DOUBLE_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_ELEMENTS as i32,
            ((ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_ELEMENTS as i32,
            ((ElementsKind::PACKED_ELEMENTS as i32) << BITS_PER_BYTE) | ElementsKind::HOLEY_ELEMENTS as i32,
        ];
        rt::object!(
            if_packed_smi_elements_holey_smi_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_smi_elements_packed_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_smi_elements_holey_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_smi_elements_packed_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_smi_elements_holey_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_smi_elements_holey_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_smi_elements_holey_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_double_elements_holey_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_double_elements_packed_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_double_elements_holey_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_double_elements_holey_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_elements_holey_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind_labels: [Ptr<CodeAssemblerLabel>; 12] = [
            if_packed_smi_elements_holey_smi_elements,
            if_packed_smi_elements_packed_double_elements,
            if_packed_smi_elements_holey_double_elements,
            if_packed_smi_elements_packed_elements,
            if_packed_smi_elements_holey_elements,
            if_holey_smi_elements_holey_double_elements,
            if_holey_smi_elements_holey_elements,
            if_packed_double_elements_holey_double_elements,
            if_packed_double_elements_packed_elements,
            if_packed_double_elements_holey_elements,
            if_holey_double_elements_holey_elements,
            if_packed_elements_holey_elements,
        ];
        let combined_elements_kind =
            self.word32_or(self.word32_shl(from_kind, self.int32_constant(BITS_PER_BYTE)), to_kind);
        self.switch_i32(
            combined_elements_kind.to_node_ptr(),
            if_unknown_type,
            combined_elements_kinds.p().cast(),
            elements_kind_labels.p().cast(),
            arraysize!(combined_elements_kinds),
        );
        self.bind(if_packed_smi_elements_holey_smi_elements);
        case_function.call(ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_SMI_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_smi_elements_packed_double_elements);
        case_function.call(ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::PACKED_DOUBLE_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_smi_elements_holey_double_elements);
        case_function.call(ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_smi_elements_packed_elements);
        case_function.call(ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::PACKED_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_smi_elements_holey_elements);
        case_function.call(ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        self.goto(next);
        self.bind(if_holey_smi_elements_holey_double_elements);
        case_function.call(ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        self.goto(next);
        self.bind(if_holey_smi_elements_holey_elements);
        case_function.call(ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_double_elements_holey_double_elements);
        case_function.call(ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_double_elements_packed_elements);
        case_function.call(ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::PACKED_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_double_elements_holey_elements);
        case_function.call(ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        self.goto(next);
        self.bind(if_holey_double_elements_holey_elements);
        case_function.call(ElementsKind::HOLEY_DOUBLE_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        self.goto(next);
        self.bind(if_packed_elements_holey_elements);
        case_function.call(ElementsKind::PACKED_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        self.goto(next);
        self.bind(if_unknown_type);
        self.unreachable();
        self.bind(next);
    }

    pub unsafe fn generate_elements_transition_and_store(&self, mut store_mode: KeyedAccessStoreMode) {
        let receiver = self.parameter::<JSObject>(
            StoreTransitionDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1154_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            StoreTransitionDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1048_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreTransitionDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_776_VALUE.p() }),
        );
        let map = self.parameter::<Map>(
            StoreTransitionDescriptorParameterIndices::Map as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1344_VALUE.p() }),
        );
        let slot = self.parameter_2::<Smi>(
            StoreTransitionDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1634_VALUE.p() }),
        );
        let vector = self.parameter::<FeedbackVector>(
            StoreTransitionDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_308_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreTransitionDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1023_VALUE.p() }),
        );
        self.comment_keyed_access_store_mode(
            MessageWithSourceLocation::new(
                c"ElementsTransitionAndStore: store_mode=".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_547_VALUE.p() }),
            ),
            store_mode.p(),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        if FlagValues::TRACE_ELEMENTS_TRANSITIONS.to_value() {
            // Tracing elements transitions is the job of the runtime.
            self.goto(miss);
        } else {
            // TODO(v8:8481): Pass from_kind and to_kind in feedback vector slots.
            self.dispatch_for_elements_kind_transition(
                self.load_elements_kind(TNode::from_t_node_js_object(receiver)),
                self.load_map_elements_kind(map),
                Ptr::to(
                    &mut rt::scoped::<function_5<*const __policy_storage, u8, u8>>(rt::function!(
                        move |from_kind: ElementsKind, to_kind: ElementsKind| {
                            self.transition_elements_kind(receiver, map, from_kind, to_kind, miss);
                            self.emit_element_store(
                                receiver,
                                key,
                                value,
                                to_kind,
                                store_mode,
                                miss,
                                context,
                                Ptr::null(),
                            );
                        }
                    ))
                    .0,
                ),
            );
            self.return_(value);
        }
        self.bind(miss);
        self.tail_call_runtime_object_map(
            FunctionId::ElementsTransitionAndStoreIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            key,
            value,
            map,
            slot,
            vector,
        );
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_InBounds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ElementsTransitionAndStoreInBoundsAssembler::construct(state));
        state.set_initial_debug_information(
            c"ElementsTransitionAndStore_InBounds".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            178,
        );
        assembler.emit_builtin_prolog(builtin::ElementsTransitionAndStore_InBounds);
        assembler.generate_elements_transition_and_store_in_bounds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreInBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(ElementsTransitionAndStoreInBoundsAssembler, base: HandlerBuiltinsAssembler);

impl ElementsTransitionAndStoreInBoundsAssembler {
    pub unsafe fn generate_elements_transition_and_store_in_bounds_impl(&self) {
        self.generate_elements_transition_and_store(KeyedAccessStoreMode::InBounds);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for ElementsTransitionAndStoreInBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreInBoundsAssembler) {
        ElementsTransitionAndStoreInBoundsAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler::construct(state));
        state.set_initial_debug_information(
            c"ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            183,
        );
        assembler.emit_builtin_prolog(builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW);
        assembler.generate_elements_transition_and_store_no_transition_grow_and_handle_cow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler, base: HandlerBuiltinsAssembler);

impl ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn generate_elements_transition_and_store_no_transition_grow_and_handle_cow_impl(&self) {
        self.generate_elements_transition_and_store(KeyedAccessStoreMode::GrowAndHandleCOW);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler) {
        ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler::construct(state));
        state.set_initial_debug_information(
            c"ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            188,
        );
        assembler.emit_builtin_prolog(builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB);
        assembler.generate_elements_transition_and_store_no_transition_ignore_typed_array_oob_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler, base: HandlerBuiltinsAssembler);

impl ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn generate_elements_transition_and_store_no_transition_ignore_typed_array_oob_impl(&self) {
        self.generate_elements_transition_and_store(KeyedAccessStoreMode::IgnoreTypedArrayOOB);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler) {
        ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = ElementsTransitionAndStoreNoTransitionHandleCOWAssembler::construct(state));
        state.set_initial_debug_information(
            c"ElementsTransitionAndStore_NoTransitionHandleCOW".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            194,
        );
        assembler.emit_builtin_prolog(builtin::ElementsTransitionAndStore_NoTransitionHandleCOW);
        assembler.generate_elements_transition_and_store_no_transition_handle_cow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreNoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(ElementsTransitionAndStoreNoTransitionHandleCOWAssembler, base: HandlerBuiltinsAssembler);

impl ElementsTransitionAndStoreNoTransitionHandleCOWAssembler {
    pub unsafe fn generate_elements_transition_and_store_no_transition_handle_cow_impl(&self) {
        self.generate_elements_transition_and_store(KeyedAccessStoreMode::HandleCOW);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for ElementsTransitionAndStoreNoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreNoTransitionHandleCOWAssembler) {
        ElementsTransitionAndStoreNoTransitionHandleCOWAssembler::destroy(&*this)
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn dispatch_by_elements_kind(
        &self,
        elements_kind: TNode<Int32T>,
        case_function: Ptr<function<*const __policy_storage, u8>>,
        handle_typed_elements_kind: bool,
    ) {
        rt::object!(
            next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_unknown_type =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let mut elements_kinds: [i32; 34] = [
            ElementsKind::PACKED_SMI_ELEMENTS as i32,
            ElementsKind::HOLEY_SMI_ELEMENTS as i32,
            ElementsKind::PACKED_ELEMENTS as i32,
            ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS as i32,
            ElementsKind::PACKED_SEALED_ELEMENTS as i32,
            ElementsKind::HOLEY_ELEMENTS as i32,
            ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS as i32,
            ElementsKind::HOLEY_SEALED_ELEMENTS as i32,
            ElementsKind::PACKED_DOUBLE_ELEMENTS as i32,
            ElementsKind::HOLEY_DOUBLE_ELEMENTS as i32,
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::FLOAT16_ELEMENTS as i32,
            ElementsKind::FLOAT32_ELEMENTS as i32,
            ElementsKind::FLOAT64_ELEMENTS as i32,
            ElementsKind::UINT8_CLAMPED_ELEMENTS as i32,
            ElementsKind::BIGUINT64_ELEMENTS as i32,
            ElementsKind::BIGINT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT8_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT8_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_INT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS as i32,
            ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS as i32,
        ];
        rt::object!(
            if_packed_smi_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_smi_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_nonextensible_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_sealed_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_nonextensible_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_sealed_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_packed_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_holey_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint8_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int8_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_int32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_float64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_uint8_clamped_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_biguint64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bigint64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint8_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_int8_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_int16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_int32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_float16_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_float32_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_float64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_uint8_clamped_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_biguint64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_rab_gsab_bigint64_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind_labels: [Ptr<CodeAssemblerLabel>; 34] = [
            if_packed_smi_elements,
            if_holey_smi_elements,
            if_packed_elements,
            if_packed_nonextensible_elements,
            if_packed_sealed_elements,
            if_holey_elements,
            if_holey_nonextensible_elements,
            if_holey_sealed_elements,
            if_packed_double_elements,
            if_holey_double_elements,
            if_uint8_elements,
            if_int8_elements,
            if_uint16_elements,
            if_int16_elements,
            if_uint32_elements,
            if_int32_elements,
            if_float16_elements,
            if_float32_elements,
            if_float64_elements,
            if_uint8_clamped_elements,
            if_biguint64_elements,
            if_bigint64_elements,
            if_rab_gsab_uint8_elements,
            if_rab_gsab_int8_elements,
            if_rab_gsab_uint16_elements,
            if_rab_gsab_int16_elements,
            if_rab_gsab_uint32_elements,
            if_rab_gsab_int32_elements,
            if_rab_gsab_float16_elements,
            if_rab_gsab_float32_elements,
            if_rab_gsab_float64_elements,
            if_rab_gsab_uint8_clamped_elements,
            if_rab_gsab_biguint64_elements,
            if_rab_gsab_bigint64_elements,
        ];
        // TODO(mythria): Do not emit cases for typed elements kind when
        // handle_typed_elements is false to decrease the size of the jump table.
        self.switch_i32(
            elements_kind.to_node_ptr(),
            if_unknown_type,
            elements_kinds.p().cast(),
            elements_kind_labels.p().cast(),
            arraysize!(elements_kinds),
        );
        self.bind(if_packed_smi_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_SMI_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::PACKED_SMI_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_holey_smi_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_SMI_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::HOLEY_SMI_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_packed_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::PACKED_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_packed_nonextensible_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_packed_sealed_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_SEALED_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::PACKED_SEALED_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_holey_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::HOLEY_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_holey_nonextensible_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_holey_sealed_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_SEALED_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::HOLEY_SEALED_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_packed_double_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_DOUBLE_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::PACKED_DOUBLE_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_holey_double_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_DOUBLE_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::HOLEY_DOUBLE_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_uint8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT8_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::UINT8_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_int8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::INT8_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::INT8_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_uint16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT16_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::UINT16_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_int16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::INT16_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::INT16_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_uint32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT32_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::UINT32_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_int32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::INT32_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::INT32_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_float16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::FLOAT16_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::FLOAT16_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_float32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::FLOAT32_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::FLOAT32_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_float64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::FLOAT64_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::FLOAT64_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_uint8_clamped_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT8_CLAMPED_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::UINT8_CLAMPED_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_biguint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::BIGUINT64_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::BIGUINT64_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_bigint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::BIGINT64_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::BIGINT64_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_uint8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT8_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_UINT8_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_int8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_INT8_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_INT8_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_uint16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT16_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_UINT16_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_int16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_INT16_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_INT16_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_uint32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT32_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_UINT32_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_int32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_INT32_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_INT32_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_float16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_float32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_float64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_uint8_clamped_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_biguint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_rab_gsab_bigint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS)
        {
            self.unreachable();
        } else {
            case_function.call(ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS);
            self.goto(next);
        }
        self.bind(if_unknown_type);
        self.unreachable();
        self.bind(next);
    }

    pub unsafe fn generate_store_fast_element_ic(&self, mut store_mode: KeyedAccessStoreMode) {
        let receiver = self.parameter::<JSObject>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1239_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_269_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_919_VALUE.p() }),
        );
        let slot = self.parameter_2::<Smi>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1385_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2000_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1439_VALUE.p() }),
        );
        self.comment_keyed_access_store_mode(
            MessageWithSourceLocation::new(
                c"StoreFastElementStub: store_mode=".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_521_VALUE.p() }),
            ),
            store_mode.p(),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // For typed arrays maybe_converted_value contains the value obtained after
        // calling ToNumber. We should pass the converted value to the runtime to
        // avoid doing the user visible conversion again.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            maybe_converted_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, self.base_code_assembler.p())
        );
        // TODO(v8:8481): Pass elements_kind in feedback vector slots.
        self.dispatch_by_elements_kind(
            self.load_elements_kind(TNode::from_t_node_js_object(receiver)),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, u8>>(rt::function!(
                    move |elements_kind: ElementsKind| {
                        self.emit_element_store(
                            receiver,
                            key,
                            value,
                            elements_kind,
                            store_mode,
                            miss,
                            context,
                            maybe_converted_value,
                        );
                    }
                ))
                .0,
            ),
            store_mode_supports_type_array(store_mode),
        );
        self.return_(value);
        self.bind(miss);
        self.tail_call_runtime_t_node_function_id::<Smi, HeapObject, JSObject>(
            FunctionId::KeyedStoreIC_Miss,
            TNode::from_t_node_context(context),
            maybe_converted_value.value(),
            slot,
            vector,
            receiver,
            key,
        );
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_InBounds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StoreFastElementICInBoundsAssembler::construct(state));
        state.set_initial_debug_information(
            c"StoreFastElementIC_InBounds".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            336,
        );
        assembler.emit_builtin_prolog(builtin::StoreFastElementIC_InBounds);
        assembler.generate_store_fast_element_ic_in_bounds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICInBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(StoreFastElementICInBoundsAssembler, base: HandlerBuiltinsAssembler);

impl StoreFastElementICInBoundsAssembler {
    pub unsafe fn generate_store_fast_element_ic_in_bounds_impl(&self) {
        self.generate_store_fast_element_ic(KeyedAccessStoreMode::InBounds);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for StoreFastElementICInBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICInBoundsAssembler) {
        StoreFastElementICInBoundsAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StoreFastElementICNoTransitionGrowAndHandleCOWAssembler::construct(state));
        state.set_initial_debug_information(
            c"StoreFastElementIC_NoTransitionGrowAndHandleCOW".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            343,
        );
        assembler.emit_builtin_prolog(builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW);
        assembler.generate_store_fast_element_ic_no_transition_grow_and_handle_cow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICNoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(StoreFastElementICNoTransitionGrowAndHandleCOWAssembler, base: HandlerBuiltinsAssembler);

impl StoreFastElementICNoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn generate_store_fast_element_ic_no_transition_grow_and_handle_cow_impl(&self) {
        self.generate_store_fast_element_ic(KeyedAccessStoreMode::GrowAndHandleCOW);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for StoreFastElementICNoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICNoTransitionGrowAndHandleCOWAssembler) {
        StoreFastElementICNoTransitionGrowAndHandleCOWAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler::construct(state));
        state.set_initial_debug_information(
            c"StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            348,
        );
        assembler.emit_builtin_prolog(builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB);
        assembler.generate_store_fast_element_ic_no_transition_ignore_typed_array_oob_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler, base: HandlerBuiltinsAssembler);

impl StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn generate_store_fast_element_ic_no_transition_ignore_typed_array_oob_impl(&self) {
        self.generate_store_fast_element_ic(KeyedAccessStoreMode::IgnoreTypedArrayOOB);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler) {
        StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StoreFastElementICNoTransitionHandleCOWAssembler::construct(state));
        state.set_initial_debug_information(
            c"StoreFastElementIC_NoTransitionHandleCOW".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            352,
        );
        assembler.emit_builtin_prolog(builtin::StoreFastElementIC_NoTransitionHandleCOW);
        assembler.generate_store_fast_element_ic_no_transition_handle_cow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICNoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(StoreFastElementICNoTransitionHandleCOWAssembler, base: HandlerBuiltinsAssembler);

impl StoreFastElementICNoTransitionHandleCOWAssembler {
    pub unsafe fn generate_store_fast_element_ic_no_transition_handle_cow_impl(&self) {
        self.generate_store_fast_element_ic(KeyedAccessStoreMode::HandleCOW);
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for StoreFastElementICNoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICNoTransitionHandleCOWAssembler) {
        StoreFastElementICNoTransitionHandleCOWAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn LoadIC_FunctionPrototype(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LoadICFunctionPrototypeAssembler::construct(state));
        state.set_initial_debug_information(
            c"LoadIC_FunctionPrototype".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            356,
        );
        assembler.emit_builtin_prolog(builtin::LoadIC_FunctionPrototype);
        assembler.generate_load_ic_function_prototype_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICFunctionPrototypeAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LoadICFunctionPrototypeAssembler, base: CodeStubAssembler);

impl LoadICFunctionPrototypeAssembler {
    pub unsafe fn generate_load_ic_function_prototype_impl(&self) {
        let receiver = self.parameter::<JSFunction>(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_772_VALUE.p() }),
        );
        let name = self.parameter::<Name>(
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_440_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_799_VALUE.p() }),
        );
        let vector = self.parameter::<FeedbackVector>(
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_97_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_76_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.return_(TNode::from_t_node_js_any(self.load_js_function_prototype(
            receiver,
            miss,
            Ptr::null(),
            Ptr::null(),
        )));
        self.bind(miss);
        self.tail_call_runtime_with_4_args_2::<JSFunction, Name, Smi, FeedbackVector>(
            FunctionId::LoadIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for LoadICFunctionPrototypeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICFunctionPrototypeAssembler) { LoadICFunctionPrototypeAssembler::destroy(&*this) }
}

impl Generate {
    /// The value of a native data property comes from a getter in C++. Those of a
    /// function's name and length only read its SharedFunctionInfo, which works from
    /// here, too. Mirrors Accessors::function_name_getter and function_length_getter.
    pub unsafe fn LoadIC_NativeDataProperty(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // The value of a native data property comes from a getter in C++. Those of a
        // function's name and length only read its SharedFunctionInfo, which works from
        // here, too. Mirrors Accessors::function_name_getter and function_length_getter.
        rt::object!(assembler = LoadICNativeDataPropertyAssembler::construct(state));
        state.set_initial_debug_information(
            c"LoadIC_NativeDataProperty".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            373,
        );
        assembler.emit_builtin_prolog(builtin::LoadIC_NativeDataProperty);
        assembler.generate_load_ic_native_data_property_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICNativeDataPropertyAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LoadICNativeDataPropertyAssembler, base: CodeStubAssembler);

impl LoadICNativeDataPropertyAssembler {
    pub unsafe fn generate_load_ic_native_data_property_impl(&self) {
        let name = self.parameter::<Name>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_761_VALUE.p() }),
        );
        let accessor_info = self.parameter::<AccessorInfo>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::AccessorInfo,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_147_VALUE.p() }),
        );
        let holder = self.parameter::<JSObject>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::Holder,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_425_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_19::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1874_VALUE.p() }),
        );
        rt::object!(
            function_name =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            function_length =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            call_getter =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_function_name_accessor(
                TNode::from_t_node_accessor_info(accessor_info),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_599_VALUE.p() }),
            )),
            function_name,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.is_function_length_accessor(
                TNode::from_t_node_accessor_info(accessor_info),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_946_VALUE.p() }),
            )),
            function_length,
            call_getter,
            BranchHint::None,
        );
        self.bind(function_name);
        {
            let shared = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
                TNode::from_t_node_js_object(holder),
                offset_of!(JSFunction, shared_function_info) as i32,
            );
            self.goto_if(
                TNode::from_t_node(self.is_set_word32::<{ <BitField<bool, 24, 1>>::MASK_BOOL }>(
                    TNode::from_t_node_uint32_t(self.load_object_field_as_2::<Uint32T>(
                        TNode::from_t_node_shared_function_info(shared),
                        offset_of!(SharedFunctionInfo, flags) as i32,
                    )),
                )),
                call_getter,
                GotoHint::None,
            );
            rt::object!(
                TypedCodeAssemblerVariable<Object>,
                var_name = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                >(
                    self.load_object_field(
                        TNode::from_t_node_shared_function_info(shared),
                        offset_of!(SharedFunctionInfo, name_or_scope_info) as i32
                    ),
                    self.base_code_assembler.p()
                )
            );
            rt::object!(
                no_name =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_name.value()))),
                no_name,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_scope_info_map(
                    TNode::from_t_node_map(self.load_map(cast!(self, var_name.value(), Object, HeapObject))),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_505_VALUE.p() }),
                )),
                done,
                GotoHint::None,
            );
            var_name.assign(TNode::<Object>::from_t_node_smi_union_object_3(
                self.load_scope_info_function_name(cast!(self, var_name.value(), Object, ScopeInfo), call_getter),
            ));
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(var_name.value()))),
                no_name,
                done,
                BranchHint::None,
            );
            self.bind(no_name);
            self.return_(TNode::from_t_node_internalized_string_read_only(self.empty_string_constant()));
            self.bind(done);
            self.return_(var_name.value());
        }
        self.bind(function_length);
        let shared = self.load_object_field_as::<SharedFunctionInfo, MachineTypeOf_2<SharedFunctionInfo>>(
            TNode::from_t_node_js_object(holder),
            offset_of!(JSFunction, shared_function_info) as i32,
        );
        self.return_(TNode::from_t_node_smi(self.smi_from_uint32(TNode::from_t_node_uint16_t(
            self.load_object_field_as_2::<Uint16T>(
                TNode::from_t_node_shared_function_info(shared),
                offset_of!(SharedFunctionInfo, length) as i32,
            ),
        ))));
        self.bind(call_getter);
        self.tail_call_builtin_with_3_args::<Name, AccessorInfo, JSObject>(
            builtin::CallApiGetter,
            TNode::from_t_node_context(context),
            name,
            accessor_info,
            holder,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        CodeStubAssembler::construct(self, state);
        // The value of a native data property comes from a getter in C++. Those of a
        // function's name and length only read its SharedFunctionInfo, which works from
        // here, too. Mirrors Accessors::function_name_getter and function_length_getter.
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_19,
        loc: SourceLocation,
    ) -> TNode<T> {
        // The value of a native data property comes from a getter in C++. Those of a
        // function's name and length only read its SharedFunctionInfo, which works from
        // here, too. Mirrors Accessors::function_name_getter and function_length_getter.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for LoadICNativeDataPropertyAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICNativeDataPropertyAssembler) {
        LoadICNativeDataPropertyAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn StoreGlobalIC_Slow(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = StoreGlobalICSlowAssembler::construct(state));
        state.set_initial_debug_information(
            c"StoreGlobalIC_Slow".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            430,
        );
        assembler.emit_builtin_prolog(builtin::StoreGlobalIC_Slow);
        assembler.generate_store_global_ic_slow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalICSlowAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(StoreGlobalICSlowAssembler, base: CodeStubAssembler);

impl StoreGlobalICSlowAssembler {
    pub unsafe fn generate_store_global_ic_slow_impl(&self) {
        let receiver = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1977_VALUE.p() }),
        );
        let name = self.parameter::<Name>(
            StoreWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1094_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1833_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            StoreWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_647_VALUE.p() }),
        );
        let vector = self.parameter::<FeedbackVector>(
            StoreWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1156_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() }),
        );
        // The slow case calls into the runtime to complete the store without causing
        // an IC miss that would otherwise cause a transition to the generic stub.
        self.tail_call_runtime_feedback_vector(
            FunctionId::StoreGlobalIC_Slow,
            TNode::from_t_node_context(context),
            value,
            slot,
            vector,
            receiver,
            name,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: StoreWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for StoreGlobalICSlowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreGlobalICSlowAssembler) { StoreGlobalICSlowAssembler::destroy(&*this) }
}

impl Generate {
    pub unsafe fn KeyedLoadIC_SloppyArguments(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = KeyedLoadICSloppyArgumentsAssembler::construct(state));
        state.set_initial_debug_information(
            c"KeyedLoadIC_SloppyArguments".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            444,
        );
        assembler.emit_builtin_prolog(builtin::KeyedLoadIC_SloppyArguments);
        assembler.generate_keyed_load_ic_sloppy_arguments_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadICSloppyArgumentsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(KeyedLoadICSloppyArgumentsAssembler, base: HandlerBuiltinsAssembler);

impl KeyedLoadICSloppyArgumentsAssembler {
    pub unsafe fn generate_keyed_load_ic_sloppy_arguments_impl(&self) {
        let receiver = self.parameter::<JSObject>(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_156_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2056_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1842_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2031_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1485_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result = TNode::<Object>::from_t_node_js_any(
            self.base_torque_generated_exported_macros_assembler.SloppyArgumentsLoad(receiver, key, miss),
        );
        self.return_(result);
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_248_VALUE.p() }),
        ));
        self.tail_call_runtime::<JSObject, Smi, HeapObject>(
            FunctionId::KeyedLoadIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for KeyedLoadICSloppyArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedLoadICSloppyArgumentsAssembler) {
        KeyedLoadICSloppyArgumentsAssembler::destroy(&*this)
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments(&self) {
        let receiver = self.parameter::<JSObject>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1682_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1225_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1430_VALUE.p() }),
        );
        let slot = self.parameter_2::<Smi>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1939_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_208_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1908_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.base_torque_generated_exported_macros_assembler.SloppyArgumentsStore(receiver, key, value, miss);
        self.return_(TNode::from_t_node_js_any(value));
        self.bind(miss);
        self.tail_call_runtime_heap_object_js_object(
            FunctionId::KeyedStoreIC_Miss,
            TNode::from_t_node_context(context),
            value,
            slot,
            vector,
            receiver,
            key,
        );
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_InBounds(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = KeyedStoreICSloppyArgumentsInBoundsAssembler::construct(state));
        state.set_initial_debug_information(
            c"KeyedStoreIC_SloppyArguments_InBounds".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            483,
        );
        assembler.emit_builtin_prolog(builtin::KeyedStoreIC_SloppyArguments_InBounds);
        assembler.generate_keyed_store_ic_sloppy_arguments_in_bounds_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsInBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(KeyedStoreICSloppyArgumentsInBoundsAssembler, base: HandlerBuiltinsAssembler);

impl KeyedStoreICSloppyArgumentsInBoundsAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_in_bounds_impl(&self) {
        self.generate_keyed_store_ic_sloppy_arguments();
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsInBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsInBoundsAssembler) {
        KeyedStoreICSloppyArgumentsInBoundsAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler::construct(state));
        state.set_initial_debug_information(
            c"KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            488,
        );
        assembler.emit_builtin_prolog(builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW);
        assembler.generate_keyed_store_ic_sloppy_arguments_no_transition_grow_and_handle_cow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler, base: HandlerBuiltinsAssembler);

impl KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_no_transition_grow_and_handle_cow_impl(&self) {
        self.generate_keyed_store_ic_sloppy_arguments();
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler) {
        KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler::construct(state));
        state.set_initial_debug_information(
            c"KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            493,
        );
        assembler.emit_builtin_prolog(builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB);
        assembler.generate_keyed_store_ic_sloppy_arguments_no_transition_ignore_typed_array_oob_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler, base: HandlerBuiltinsAssembler);

impl KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_no_transition_ignore_typed_array_oob_impl(&self) {
        self.generate_keyed_store_ic_sloppy_arguments();
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler) {
        KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler::construct(state));
        state.set_initial_debug_information(
            c"KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            498,
        );
        assembler.emit_builtin_prolog(builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW);
        assembler.generate_keyed_store_ic_sloppy_arguments_no_transition_handle_cow_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler, base: HandlerBuiltinsAssembler);

impl KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_no_transition_handle_cow_impl(&self) {
        self.generate_keyed_store_ic_sloppy_arguments();
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler) {
        KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn LoadIndexedInterceptorIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = LoadIndexedInterceptorICAssembler::construct(state));
        state.set_initial_debug_information(
            c"LoadIndexedInterceptorIC".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            502,
        );
        assembler.emit_builtin_prolog(builtin::LoadIndexedInterceptorIC);
        assembler.generate_load_indexed_interceptor_ic_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIndexedInterceptorICAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(LoadIndexedInterceptorICAssembler, base: CodeStubAssembler);

impl LoadIndexedInterceptorICAssembler {
    pub unsafe fn generate_load_indexed_interceptor_ic_impl(&self) {
        let receiver = self.parameter::<JSObject>(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1118_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_113_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_576_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_64_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1661_VALUE.p() }),
        );
        rt::object!(
            if_keyispositivesmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_keyisinvalid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_positive_smi(key)),
            if_keyispositivesmi,
            if_keyisinvalid,
            BranchHint::None,
        );
        self.bind(if_keyispositivesmi);
        self.tail_call_runtime_function_id::<JSObject>(
            FunctionId::LoadElementWithInterceptor,
            TNode::from_t_node_context(context),
            receiver,
            key,
        );
        self.bind(if_keyisinvalid);
        self.tail_call_runtime::<JSObject, Smi, HeapObject>(
            FunctionId::KeyedLoadIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for LoadIndexedInterceptorICAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIndexedInterceptorICAssembler) {
        LoadIndexedInterceptorICAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn KeyedHasIC_SloppyArguments(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = KeyedHasICSloppyArgumentsAssembler::construct(state));
        state.set_initial_debug_information(
            c"KeyedHasIC_SloppyArguments".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            519,
        );
        assembler.emit_builtin_prolog(builtin::KeyedHasIC_SloppyArguments);
        assembler.generate_keyed_has_ic_sloppy_arguments_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedHasICSloppyArgumentsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

rt::derives!(KeyedHasICSloppyArgumentsAssembler, base: HandlerBuiltinsAssembler);

impl KeyedHasICSloppyArgumentsAssembler {
    pub unsafe fn generate_keyed_has_ic_sloppy_arguments_impl(&self) {
        let receiver = self.parameter::<JSObject>(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1365_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1533_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1943_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1783_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_578_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let result = TNode::<Object>::from_t_node_js_any(
            self.base_torque_generated_exported_macros_assembler.SloppyArgumentsHas(receiver, key, miss),
        );
        self.return_(result);
        self.bind(miss);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Miss".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1620_VALUE.p() }),
        ));
        self.tail_call_runtime::<JSObject, Smi, HeapObject>(
            FunctionId::KeyedHasIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { HandlerBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { HandlerBuiltinsAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for KeyedHasICSloppyArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedHasICSloppyArgumentsAssembler) {
        KeyedHasICSloppyArgumentsAssembler::destroy(&*this)
    }
}

impl Generate {
    pub unsafe fn HasIndexedInterceptorIC(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = HasIndexedInterceptorICAssembler::construct(state));
        state.set_initial_debug_information(
            c"HasIndexedInterceptorIC".p(),
            c"../../src/builtins/builtins-handler-gen.cc".p(),
            539,
        );
        assembler.emit_builtin_prolog(builtin::HasIndexedInterceptorIC);
        assembler.generate_has_indexed_interceptor_ic_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasIndexedInterceptorICAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(HasIndexedInterceptorICAssembler, base: CodeStubAssembler);

impl HasIndexedInterceptorICAssembler {
    pub unsafe fn generate_has_indexed_interceptor_ic_impl(&self) {
        let receiver = self.parameter::<JSObject>(
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_865_VALUE.p() }),
        );
        let key = self.parameter::<Object>(
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1695_VALUE.p() }),
        );
        let slot = self.parameter::<Smi>(
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_218_VALUE.p() }),
        );
        let vector = self.parameter::<HeapObject>(
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_69_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            LoadWithVectorDescriptorParameterIndices::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_985_VALUE.p() }),
        );
        rt::object!(
            if_keyispositivesmi =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_keyisinvalid =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_positive_smi(key)),
            if_keyispositivesmi,
            if_keyisinvalid,
            BranchHint::None,
        );
        self.bind(if_keyispositivesmi);
        self.tail_call_runtime_function_id::<JSObject>(
            FunctionId::HasElementWithInterceptor,
            TNode::from_t_node_context(context),
            receiver,
            key,
        );
        self.bind(if_keyisinvalid);
        self.tail_call_runtime::<JSObject, Smi, HeapObject>(
            FunctionId::KeyedHasIC_Miss,
            TNode::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }
}

impl rt::Destroy for HasIndexedInterceptorICAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasIndexedInterceptorICAssembler) { HasIndexedInterceptorICAssembler::destroy(&*this) }
}
