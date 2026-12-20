// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-handler-gen.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::fast::scope::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_83};
use crate::lib::source_location::source_location;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins_array_gen;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1006_VALUE, SOURCE_LOCATION_IMPL_1030_VALUE, SOURCE_LOCATION_IMPL_1051_VALUE,
    SOURCE_LOCATION_IMPL_1067_VALUE, SOURCE_LOCATION_IMPL_1082_VALUE, SOURCE_LOCATION_IMPL_1113_VALUE,
    SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_1148_VALUE, SOURCE_LOCATION_IMPL_1189_VALUE,
    SOURCE_LOCATION_IMPL_121_VALUE, SOURCE_LOCATION_IMPL_1325_VALUE, SOURCE_LOCATION_IMPL_1350_VALUE,
    SOURCE_LOCATION_IMPL_1404_VALUE, SOURCE_LOCATION_IMPL_1418_VALUE, SOURCE_LOCATION_IMPL_1455_VALUE,
    SOURCE_LOCATION_IMPL_1482_VALUE, SOURCE_LOCATION_IMPL_1510_VALUE, SOURCE_LOCATION_IMPL_1513_VALUE,
    SOURCE_LOCATION_IMPL_1543_VALUE, SOURCE_LOCATION_IMPL_1578_VALUE, SOURCE_LOCATION_IMPL_1657_VALUE,
    SOURCE_LOCATION_IMPL_1677_VALUE, SOURCE_LOCATION_IMPL_1684_VALUE, SOURCE_LOCATION_IMPL_1704_VALUE,
    SOURCE_LOCATION_IMPL_1707_VALUE, SOURCE_LOCATION_IMPL_1746_VALUE, SOURCE_LOCATION_IMPL_1859_VALUE,
    SOURCE_LOCATION_IMPL_1870_VALUE, SOURCE_LOCATION_IMPL_1907_VALUE, SOURCE_LOCATION_IMPL_1913_VALUE,
    SOURCE_LOCATION_IMPL_1925_VALUE, SOURCE_LOCATION_IMPL_1963_VALUE, SOURCE_LOCATION_IMPL_1973_VALUE,
    SOURCE_LOCATION_IMPL_1997_VALUE, SOURCE_LOCATION_IMPL_2016_VALUE, SOURCE_LOCATION_IMPL_2020_VALUE,
    SOURCE_LOCATION_IMPL_204_VALUE, SOURCE_LOCATION_IMPL_215_VALUE, SOURCE_LOCATION_IMPL_277_VALUE,
    SOURCE_LOCATION_IMPL_2_VALUE, SOURCE_LOCATION_IMPL_31_VALUE, SOURCE_LOCATION_IMPL_358_VALUE,
    SOURCE_LOCATION_IMPL_394_VALUE, SOURCE_LOCATION_IMPL_412_VALUE, SOURCE_LOCATION_IMPL_537_VALUE,
    SOURCE_LOCATION_IMPL_57_VALUE, SOURCE_LOCATION_IMPL_582_VALUE, SOURCE_LOCATION_IMPL_629_VALUE,
    SOURCE_LOCATION_IMPL_710_VALUE, SOURCE_LOCATION_IMPL_765_VALUE, SOURCE_LOCATION_IMPL_798_VALUE,
    SOURCE_LOCATION_IMPL_811_VALUE, SOURCE_LOCATION_IMPL_854_VALUE, SOURCE_LOCATION_IMPL_870_VALUE,
    SOURCE_LOCATION_IMPL_937_VALUE, SOURCE_LOCATION_IMPL_948_VALUE,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::interface_descriptors::{
    LoadWithVectorDescriptorParameterIndices, StoreTransitionDescriptorParameterIndices,
    StoreWithVectorDescriptorParameterIndices,
};
use crate::src::codegen::tnode::{Int32T, IntegralT, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode};
use crate::src::common::globals::{BITS_PER_BYTE, BranchHint, KeyedAccessStoreMode, store_mode_supports_type_array};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    MessageWithSourceLocation, Parameter, TypedCodeAssemblerVariable,
};
use crate::src::flags::flags::FlagValues;
use crate::src::ic::keyed_store_generic::{
    DefineKeyedOwnGenericGenerator, DefineNamedOwnICNoFeedbackGenerator, KeyedStoreMegamorphicGenerator,
    StoreICNoFeedbackGenerator,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{ElementsKind, is_typed_array_or_rab_gsab_typed_array_elements_kind};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSPrimitiveWrapper};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::runtime::runtime::FunctionId;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandlerBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl HandlerBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl Generate {
    pub unsafe fn LoadIC_StringLength(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LoadICStringLengthAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LoadIC_StringLength".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            46,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LoadIC_StringLength);
        LoadICStringLengthAssembler::generate_load_ic_string_length_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICStringLengthAssembler {
    pub base: CodeStubAssembler,
}

impl LoadICStringLengthAssembler {
    pub unsafe fn generate_load_ic_string_length_impl(this: *mut Self) {
        let string = Self::parameter(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1913_VALUE.p() }),
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::load_string_length_as_smi(
                this as *mut CodeStubAssembler,
                string,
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
    pub unsafe fn parameter(
        this: *mut Self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String> {
        CodeAssembler::parameter_string(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for LoadICStringLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICStringLengthAssembler) { LoadICStringLengthAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn LoadIC_StringWrapperLength(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LoadICStringWrapperLengthAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LoadIC_StringWrapperLength".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            51,
        );
        CodeStubAssembler::emit_builtin_prolog(
            assembler as *mut CodeStubAssembler,
            builtin::LoadIC_StringWrapperLength,
        );
        LoadICStringWrapperLengthAssembler::generate_load_ic_string_wrapper_length_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICStringWrapperLengthAssembler {
    pub base: CodeStubAssembler,
}

impl LoadICStringWrapperLengthAssembler {
    pub unsafe fn generate_load_ic_string_wrapper_length_impl(this: *mut Self) {
        let value = Self::parameter(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1543_VALUE.p() }),
        );
        let string =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_js_primitive_wrapper_value(this as *mut CodeStubAssembler, value),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::load_string_length_as_smi(
                this as *mut CodeStubAssembler,
                string,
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
    pub unsafe fn parameter(
        this: *mut Self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSPrimitiveWrapper> {
        CodeAssembler::parameter_js_primitive_wrapper(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for LoadICStringWrapperLengthAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICStringWrapperLengthAssembler) {
        LoadICStringWrapperLengthAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_Megamorphic(state: *mut CodeAssemblerState) {
        KeyedStoreMegamorphicGenerator::generate(state);
    }

    pub unsafe fn DefineKeyedOwnIC_Megamorphic(state: *mut CodeAssemblerState) {
        DefineKeyedOwnGenericGenerator::generate(state);
    }

    pub unsafe fn StoreIC_NoFeedback(state: *mut CodeAssemblerState) { StoreICNoFeedbackGenerator::generate(state); }

    /// For the "no feedback" case, we don't need to distinguish between "in literal"
    /// and "not in literal".
    pub unsafe fn DefineNamedOwnIC_NoFeedback(state: *mut CodeAssemblerState) {
        DefineNamedOwnICNoFeedbackGenerator::generate(state);
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn dispatch_for_elements_kind_transition(
        this: *mut Self,
        from_kind: TNode<Int32T>,
        to_kind: TNode<Int32T>,
        case_function: *const function_83,
    ) {
        const { assert!(size_of::<ElementsKind>() == size_of::<u8>()) };
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unknown_type = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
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
            if_packed_smi_elements_holey_smi_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_smi_elements_packed_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_smi_elements_holey_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_smi_elements_packed_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_smi_elements_holey_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_smi_elements_holey_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_smi_elements_holey_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_double_elements_holey_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_double_elements_packed_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_double_elements_holey_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_double_elements_holey_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_elements_holey_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 12] = [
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
        let combined_elements_kind = CodeAssembler::word32_or(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word32_shl(
                &raw mut (*this).base.base_code_assembler,
                from_kind,
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, BITS_PER_BYTE),
            ),
            to_kind,
        );
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base_code_assembler,
            combined_elements_kind.to_node_ptr(),
            if_unknown_type,
            &raw mut combined_elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(combined_elements_kinds),
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_smi_elements_holey_smi_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_SMI_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_smi_elements_packed_double_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::PACKED_DOUBLE_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_smi_elements_holey_double_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_smi_elements_packed_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::PACKED_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_smi_elements_holey_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_smi_elements_holey_double_elements);
        function_83::call_fn(case_function, ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_smi_elements_holey_elements);
        function_83::call_fn(case_function, ElementsKind::HOLEY_SMI_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_double_elements_holey_double_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::HOLEY_DOUBLE_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_double_elements_packed_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::PACKED_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_double_elements_holey_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_DOUBLE_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_double_elements_holey_elements);
        function_83::call_fn(case_function, ElementsKind::HOLEY_DOUBLE_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_elements_holey_elements);
        function_83::call_fn(case_function, ElementsKind::PACKED_ELEMENTS, ElementsKind::HOLEY_ELEMENTS);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        bind!(this, if_unknown_type);
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, next);
    }

    pub unsafe fn generate_elements_transition_and_store(this: *mut Self, mut store_mode: KeyedAccessStoreMode) {
        let receiver = CodeAssembler::parameter_js_object(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() }),
        );
        let key = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_537_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1418_VALUE.p() }),
        );
        let map = CodeAssembler::parameter_map(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Map as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_121_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_811_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_feedback_vector(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1684_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreTransitionDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_629_VALUE.p() }),
        );
        CodeAssembler::comment_keyed_access_store_mode(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"ElementsTransitionAndStore: store_mode=".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1189_VALUE.p() }),
            ),
            &raw mut store_mode,
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        if FlagValues::TRACE_ELEMENTS_TRANSITIONS.to_bool() {
            // Tracing elements transitions is the job of the runtime.
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, miss);
        } else {
            // TODO(v8:8481): Pass from_kind and to_kind in feedback vector slots.
            {
                rt::temp!(t, function_83);
                Self::dispatch_for_elements_kind_transition(
                    this,
                    CodeStubAssembler::load_elements_kind(
                        this as *mut CodeStubAssembler,
                        TNode::<HeapObject>::from_t_node_js_object(receiver),
                    ),
                    CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, map),
                    {
                        function_83::construct::<GenerateElementsTransitionAndStoreClosure>(
                            t.p(),
                            GenerateElementsTransitionAndStoreClosure {
                                this_: this,
                                miss,
                                receiver,
                                map,
                                key,
                                value,
                                store_mode,
                                context,
                            },
                        );
                        t.live()
                    },
                );
            }
            CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, value);
        }
        bind!(this, miss);
        CodeAssembler::tail_call_runtime_object_t_node_2::<JSObject, Map, Smi, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ElementsTransitionAndStoreIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            value,
            map,
            slot,
            vector,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateElementsTransitionAndStoreClosure {
    pub this_: *mut HandlerBuiltinsAssembler,
    pub miss: *mut CodeAssemblerLabel,
    pub receiver: TNode<JSObject>,
    pub map: TNode<Map>,
    pub key: TNode<Object>,
    pub value: TNode<Object>,
    pub store_mode: KeyedAccessStoreMode,
    pub context: TNode<Context>,
}

impl GenerateElementsTransitionAndStoreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, from_kind: ElementsKind, to_kind: ElementsKind) {
        CodeStubAssembler::transition_elements_kind(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).receiver,
            (*this).map,
            from_kind,
            to_kind,
            (*this).miss,
        );
        CodeStubAssembler::emit_element_store(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).receiver,
            (*this).key,
            (*this).value,
            to_kind,
            (*this).store_mode,
            (*this).miss,
            (*this).context,
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
    }
}

impl Call<ElementsKind, ElementsKind> for GenerateElementsTransitionAndStoreClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, from_kind: ElementsKind, to_kind: ElementsKind) {
        GenerateElementsTransitionAndStoreClosure::call(this, from_kind, to_kind)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_InBounds(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ElementsTransitionAndStoreInBoundsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ElementsTransitionAndStore_InBounds".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            178,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_InBounds,
        );
        ElementsTransitionAndStoreInBoundsAssembler::generate_elements_transition_and_store_in_bounds_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreInBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl ElementsTransitionAndStoreInBoundsAssembler {
    pub unsafe fn generate_elements_transition_and_store_in_bounds_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_elements_transition_and_store(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::InBounds,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for ElementsTransitionAndStoreInBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreInBoundsAssembler) {
        ElementsTransitionAndStoreInBoundsAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            183,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_NoTransitionGrowAndHandleCOW,
        );
        ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler::generate_elements_transition_and_store_no_transition_grow_and_handle_cow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn generate_elements_transition_and_store_no_transition_grow_and_handle_cow_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_elements_transition_and_store(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::GrowAndHandleCOW,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler) {
        ElementsTransitionAndStoreNoTransitionGrowAndHandleCOWAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            188,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_NoTransitionIgnoreTypedArrayOOB,
        );
        ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler::generate_elements_transition_and_store_no_transition_ignore_typed_array_oob_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn generate_elements_transition_and_store_no_transition_ignore_typed_array_oob_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_elements_transition_and_store(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::IgnoreTypedArrayOOB,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler) {
        ElementsTransitionAndStoreNoTransitionIgnoreTypedArrayOOBAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn ElementsTransitionAndStore_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        rt::object!(assembler = ElementsTransitionAndStoreNoTransitionHandleCOWAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"ElementsTransitionAndStore_NoTransitionHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            194,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::ElementsTransitionAndStore_NoTransitionHandleCOW,
        );
        ElementsTransitionAndStoreNoTransitionHandleCOWAssembler::generate_elements_transition_and_store_no_transition_handle_cow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsTransitionAndStoreNoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl ElementsTransitionAndStoreNoTransitionHandleCOWAssembler {
    pub unsafe fn generate_elements_transition_and_store_no_transition_handle_cow_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_elements_transition_and_store(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::HandleCOW,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for ElementsTransitionAndStoreNoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsTransitionAndStoreNoTransitionHandleCOWAssembler) {
        ElementsTransitionAndStoreNoTransitionHandleCOWAssembler::destroy(this)
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn dispatch_by_elements_kind(
        this: *mut Self,
        elements_kind: TNode<Int32T>,
        case_function: *const function<*const __policy_storage, u8>,
        handle_typed_elements_kind: bool,
    ) {
        rt::object!(
            next = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unknown_type = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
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
            if_packed_smi_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_smi_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_nonextensible_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_sealed_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_nonextensible_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_sealed_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_packed_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_holey_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint8_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_int8_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint16_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_int16_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint32_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_int32_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_float16_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_float32_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_float64_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_uint8_clamped_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_biguint64_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bigint64_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint8_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_int8_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint16_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_int16_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint32_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_int32_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_float16_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_float32_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_float64_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_uint8_clamped_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_biguint64_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_rab_gsab_bigint64_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind_labels: [*mut CodeAssemblerLabel; 34] = [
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
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base_code_assembler,
            elements_kind.to_node_ptr(),
            if_unknown_type,
            &raw mut elements_kinds as *const i32,
            &raw mut elements_kind_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(elements_kinds),
        );
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_smi_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_SMI_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::PACKED_SMI_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_smi_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_SMI_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::HOLEY_SMI_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::PACKED_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_nonextensible_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_sealed_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_SEALED_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::PACKED_SEALED_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::HOLEY_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_nonextensible_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_sealed_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_SEALED_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::HOLEY_SEALED_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_packed_double_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::PACKED_DOUBLE_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_holey_double_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::HOLEY_DOUBLE_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT8_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::UINT8_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_int8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::INT8_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::INT8_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT16_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::UINT16_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_int16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::INT16_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::INT16_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT32_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::UINT32_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_int32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::INT32_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::INT32_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_float16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::FLOAT16_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::FLOAT16_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_float32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::FLOAT32_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::FLOAT32_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_float64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::FLOAT64_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::FLOAT64_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_uint8_clamped_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::UINT8_CLAMPED_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::UINT8_CLAMPED_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_biguint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::BIGUINT64_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::BIGUINT64_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_bigint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::BIGINT64_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(case_function, ElementsKind::BIGINT64_ELEMENTS);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT8_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_UINT8_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_int8_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_INT8_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_INT8_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT16_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_UINT16_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_int16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_INT16_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_INT16_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT32_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_UINT32_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_int32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_INT32_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_INT32_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_float16_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_FLOAT16_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_float32_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_FLOAT32_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_float64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_FLOAT64_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_uint8_clamped_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_UINT8_CLAMPED_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_biguint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_BIGUINT64_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_rab_gsab_bigint64_elements);
        if !handle_typed_elements_kind
            && is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS)
        {
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        } else {
            function::<*const __policy_storage, u8>::call_elements_kind(
                case_function,
                ElementsKind::RAB_GSAB_BIGINT64_ELEMENTS,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
        }
        bind!(this, if_unknown_type);
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, next);
    }

    pub unsafe fn generate_store_fast_element_ic(this: *mut Self, mut store_mode: KeyedAccessStoreMode) {
        let receiver = CodeAssembler::parameter_js_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_870_VALUE.p() }),
        );
        let key = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1510_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_215_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1677_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1704_VALUE.p() }),
        );
        CodeAssembler::comment_keyed_access_store_mode(
            &raw mut (*this).base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"StoreFastElementStub: store_mode=".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1907_VALUE.p() }),
            ),
            &raw mut store_mode,
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // For typed arrays maybe_converted_value contains the value obtained after
        // calling ToNumber. We should pass the converted value to the runtime to
        // avoid doing the user visible conversion again.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            maybe_converted_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, &raw mut (*this).base.base_code_assembler)
        );
        // TODO(v8:8481): Pass elements_kind in feedback vector slots.
        {
            rt::temp!(t, function<*const __policy_storage, u8>);
            Self::dispatch_by_elements_kind(
                this,
                CodeStubAssembler::load_elements_kind(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_js_object(receiver),
                ),
                {
                    function::<*const __policy_storage, u8>::construct::<GenerateStoreFastElementICClosure>(
                        t.p(),
                        GenerateStoreFastElementICClosure {
                            this_: this,
                            miss,
                            maybe_converted_value,
                            receiver,
                            key,
                            value,
                            store_mode,
                            context,
                        },
                    );
                    t.live()
                },
                store_mode_supports_type_array(store_mode),
            );
        }
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, value);
        bind!(this, miss);
        CodeAssembler::tail_call_runtime_t_node_object_2::<Smi, HeapObject, JSObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::KeyedStoreIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(maybe_converted_value),
            slot,
            vector,
            receiver,
            key,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateStoreFastElementICClosure {
    pub this_: *mut HandlerBuiltinsAssembler,
    pub miss: *mut CodeAssemblerLabel,
    pub maybe_converted_value: *mut TypedCodeAssemblerVariable<Object>,
    pub receiver: TNode<JSObject>,
    pub key: TNode<Object>,
    pub value: TNode<Object>,
    pub store_mode: KeyedAccessStoreMode,
    pub context: TNode<Context>,
}

impl GenerateStoreFastElementICClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, elements_kind: ElementsKind) {
        CodeStubAssembler::emit_element_store(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).receiver,
            (*this).key,
            (*this).value,
            elements_kind,
            (*this).store_mode,
            (*this).miss,
            (*this).context,
            (*this).maybe_converted_value,
        );
    }
}

impl builtins_array_gen::Call<ElementsKind, ()> for GenerateStoreFastElementICClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, elements_kind: ElementsKind) {
        GenerateStoreFastElementICClosure::call(this, elements_kind)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_InBounds(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StoreFastElementICInBoundsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StoreFastElementIC_InBounds".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            336,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::StoreFastElementIC_InBounds);
        StoreFastElementICInBoundsAssembler::generate_store_fast_element_ic_in_bounds_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICInBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl StoreFastElementICInBoundsAssembler {
    pub unsafe fn generate_store_fast_element_ic_in_bounds_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_store_fast_element_ic(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::InBounds,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StoreFastElementICInBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICInBoundsAssembler) {
        StoreFastElementICInBoundsAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StoreFastElementICNoTransitionGrowAndHandleCOWAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StoreFastElementIC_NoTransitionGrowAndHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            343,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::StoreFastElementIC_NoTransitionGrowAndHandleCOW,
        );
        StoreFastElementICNoTransitionGrowAndHandleCOWAssembler::generate_store_fast_element_ic_no_transition_grow_and_handle_cow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICNoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl StoreFastElementICNoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn generate_store_fast_element_ic_no_transition_grow_and_handle_cow_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_store_fast_element_ic(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::GrowAndHandleCOW,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StoreFastElementICNoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICNoTransitionGrowAndHandleCOWAssembler) {
        StoreFastElementICNoTransitionGrowAndHandleCOWAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            348,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::StoreFastElementIC_NoTransitionIgnoreTypedArrayOOB,
        );
        StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler::generate_store_fast_element_ic_no_transition_ignore_typed_array_oob_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn generate_store_fast_element_ic_no_transition_ignore_typed_array_oob_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_store_fast_element_ic(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::IgnoreTypedArrayOOB,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler) {
        StoreFastElementICNoTransitionIgnoreTypedArrayOOBAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn StoreFastElementIC_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StoreFastElementICNoTransitionHandleCOWAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StoreFastElementIC_NoTransitionHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            352,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::StoreFastElementIC_NoTransitionHandleCOW,
        );
        StoreFastElementICNoTransitionHandleCOWAssembler::generate_store_fast_element_ic_no_transition_handle_cow_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreFastElementICNoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl StoreFastElementICNoTransitionHandleCOWAssembler {
    pub unsafe fn generate_store_fast_element_ic_no_transition_handle_cow_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_store_fast_element_ic(
            this as *mut HandlerBuiltinsAssembler,
            KeyedAccessStoreMode::HandleCOW,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for StoreFastElementICNoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreFastElementICNoTransitionHandleCOWAssembler) {
        StoreFastElementICNoTransitionHandleCOWAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn LoadIC_FunctionPrototype(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LoadICFunctionPrototypeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LoadIC_FunctionPrototype".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            356,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LoadIC_FunctionPrototype);
        LoadICFunctionPrototypeAssembler::generate_load_ic_function_prototype_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadICFunctionPrototypeAssembler {
    pub base: CodeStubAssembler,
}

impl LoadICFunctionPrototypeAssembler {
    pub unsafe fn generate_load_ic_function_prototype_impl(this: *mut Self) {
        let receiver = Self::parameter::<JSFunction>(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1006_VALUE.p() }),
        );
        let name = Self::parameter::<Name>(
            this,
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_710_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1746_VALUE.p() }),
        );
        let vector = Self::parameter::<FeedbackVector>(
            this,
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1030_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            LoadWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1482_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_js_any(CodeStubAssembler::load_js_function_prototype(
                this as *mut CodeStubAssembler,
                receiver,
                miss,
                std::ptr::null_mut::<CodeAssemblerLabel>(),
                std::ptr::null_mut::<TypedCodeAssemblerVariable<UnionHeapNumberBigInt>>(),
            )),
        );
        bind!(this, miss);
        CodeAssembler::tail_call_runtime_t_node_t_node_t_node::<JSFunction, Name, Smi, FeedbackVector>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::LoadIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            name,
            slot,
            vector,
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
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for LoadICFunctionPrototypeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadICFunctionPrototypeAssembler) { LoadICFunctionPrototypeAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn StoreGlobalIC_Slow(state: *mut CodeAssemblerState) {
        rt::object!(assembler = StoreGlobalICSlowAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"StoreGlobalIC_Slow".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            370,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::StoreGlobalIC_Slow);
        StoreGlobalICSlowAssembler::generate_store_global_ic_slow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalICSlowAssembler {
    pub base: CodeStubAssembler,
}

impl StoreGlobalICSlowAssembler {
    pub unsafe fn generate_store_global_ic_slow_impl(this: *mut Self) {
        let receiver = Self::parameter::<Object>(
            this,
            StoreWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1350_VALUE.p() }),
        );
        let name = Self::parameter::<Name>(
            this,
            StoreWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1707_VALUE.p() }),
        );
        let value = Self::parameter::<Object>(
            this,
            StoreWithVectorDescriptorParameterIndices::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1963_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            StoreWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1870_VALUE.p() }),
        );
        let vector = Self::parameter::<FeedbackVector>(
            this,
            StoreWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_412_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            StoreWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_277_VALUE.p() }),
        );
        // The slow case calls into the runtime to complete the store without causing
        // an IC miss that would otherwise cause a transition to the generic stub.
        CodeAssembler::tail_call_runtime_feedback_vector(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::StoreGlobalIC_Slow,
            TNode::<Object>::from_t_node_context(context),
            value,
            slot,
            vector,
            receiver,
            name,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: StoreWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for StoreGlobalICSlowAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut StoreGlobalICSlowAssembler) { StoreGlobalICSlowAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn KeyedLoadIC_SloppyArguments(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedLoadICSloppyArgumentsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"KeyedLoadIC_SloppyArguments".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            384,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::KeyedLoadIC_SloppyArguments);
        KeyedLoadICSloppyArgumentsAssembler::generate_keyed_load_ic_sloppy_arguments_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedLoadICSloppyArgumentsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl KeyedLoadICSloppyArgumentsAssembler {
    pub unsafe fn generate_keyed_load_ic_sloppy_arguments_impl(this: *mut Self) {
        let receiver = Self::parameter::<JSObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_31_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1148_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_582_VALUE.p() }),
        );
        let vector = Self::parameter::<HeapObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_358_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            LoadWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_798_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result = TNode::<Object>::from_t_node_js_any(TorqueGeneratedExportedMacrosAssembler::SloppyArgumentsLoad(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            receiver,
            key,
            miss,
        ));
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
        bind_2!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_937_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::KeyedLoadIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for KeyedLoadICSloppyArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedLoadICSloppyArgumentsAssembler) {
        KeyedLoadICSloppyArgumentsAssembler::destroy(this)
    }
}

impl HandlerBuiltinsAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1325_VALUE.p() }),
        );
        let key = CodeAssembler::parameter_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_204_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_57_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter::<Smi>(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1082_VALUE.p() }),
        );
        let vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1113_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1578_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TorqueGeneratedExportedMacrosAssembler::SloppyArgumentsStore(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            receiver,
            key,
            value,
            miss,
        );
        CodeAssembler::return_(&raw mut (*this).base.base_code_assembler, TNode::<Object>::from_t_node_js_any(value));
        bind!(this, miss);
        CodeAssembler::tail_call_runtime_heap_object_js_any(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::KeyedStoreIC_Miss,
            TNode::<Object>::from_t_node_context(context),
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
        rt::object!(assembler = KeyedStoreICSloppyArgumentsInBoundsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"KeyedStoreIC_SloppyArguments_InBounds".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            423,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_InBounds,
        );
        KeyedStoreICSloppyArgumentsInBoundsAssembler::generate_keyed_store_ic_sloppy_arguments_in_bounds_impl(
            assembler,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsInBoundsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl KeyedStoreICSloppyArgumentsInBoundsAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_in_bounds_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_keyed_store_ic_sloppy_arguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsInBoundsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsInBoundsAssembler) {
        KeyedStoreICSloppyArgumentsInBoundsAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            428,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_NoTransitionGrowAndHandleCOW,
        );
        KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler::generate_keyed_store_ic_sloppy_arguments_no_transition_grow_and_handle_cow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_no_transition_grow_and_handle_cow_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_keyed_store_ic_sloppy_arguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler) {
        KeyedStoreICSloppyArgumentsNoTransitionGrowAndHandleCOWAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            433,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_NoTransitionIgnoreTypedArrayOOB,
        );
        KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler::generate_keyed_store_ic_sloppy_arguments_no_transition_ignore_typed_array_oob_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_no_transition_ignore_typed_array_oob_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_keyed_store_ic_sloppy_arguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler) {
        KeyedStoreICSloppyArgumentsNoTransitionIgnoreTypedArrayOOBAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            438,
        );
        CodeStubAssembler::emit_builtin_prolog(
            &raw mut (*assembler).base.base,
            builtin::KeyedStoreIC_SloppyArguments_NoTransitionHandleCOW,
        );
        KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler::generate_keyed_store_ic_sloppy_arguments_no_transition_handle_cow_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler {
    pub unsafe fn generate_keyed_store_ic_sloppy_arguments_no_transition_handle_cow_impl(this: *mut Self) {
        HandlerBuiltinsAssembler::generate_keyed_store_ic_sloppy_arguments(this as *mut HandlerBuiltinsAssembler);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }
}

impl rt::Destroy for KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler) {
        KeyedStoreICSloppyArgumentsNoTransitionHandleCOWAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn LoadIndexedInterceptorIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = LoadIndexedInterceptorICAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"LoadIndexedInterceptorIC".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            442,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::LoadIndexedInterceptorIC);
        LoadIndexedInterceptorICAssembler::generate_load_indexed_interceptor_ic_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadIndexedInterceptorICAssembler {
    pub base: CodeStubAssembler,
}

impl LoadIndexedInterceptorICAssembler {
    pub unsafe fn generate_load_indexed_interceptor_ic_impl(this: *mut Self) {
        let receiver = Self::parameter::<JSObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_394_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_948_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2020_VALUE.p() }),
        );
        let vector = Self::parameter::<HeapObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1051_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            LoadWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1657_VALUE.p() }),
        );
        rt::object!(
            if_keyispositivesmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_keyisinvalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_positive_smi(
                this as *mut CodeStubAssembler,
                key,
            )),
            if_keyispositivesmi,
            if_keyisinvalid,
            BranchHint::None,
        );
        bind!(this, if_keyispositivesmi);
        CodeAssembler::tail_call_runtime_function_id_t_node::<JSObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::LoadElementWithInterceptor,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
        );
        bind!(this, if_keyisinvalid);
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::KeyedLoadIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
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
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for LoadIndexedInterceptorICAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadIndexedInterceptorICAssembler) { LoadIndexedInterceptorICAssembler::destroy(this) }
}

impl Generate {
    pub unsafe fn KeyedHasIC_SloppyArguments(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedHasICSloppyArgumentsAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"KeyedHasIC_SloppyArguments".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            459,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::KeyedHasIC_SloppyArguments);
        KeyedHasICSloppyArgumentsAssembler::generate_keyed_has_ic_sloppy_arguments_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedHasICSloppyArgumentsAssembler {
    pub base: HandlerBuiltinsAssembler,
}

impl KeyedHasICSloppyArgumentsAssembler {
    pub unsafe fn generate_keyed_has_ic_sloppy_arguments_impl(this: *mut Self) {
        let receiver = Self::parameter::<JSObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1404_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2016_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1455_VALUE.p() }),
        );
        let vector = Self::parameter::<HeapObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1513_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            LoadWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1067_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let result = TNode::<Object>::from_t_node_js_any(TorqueGeneratedExportedMacrosAssembler::SloppyArgumentsHas(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            receiver,
            key,
            miss,
        ));
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
        bind_2!(this, miss);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Miss".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1997_VALUE.p() }),
            ),
        );
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::KeyedHasIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HandlerBuiltinsAssembler::destroy(this as *mut HandlerBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        HandlerBuiltinsAssembler::construct(this as *mut HandlerBuiltinsAssembler, state);
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for KeyedHasICSloppyArgumentsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedHasICSloppyArgumentsAssembler) {
        KeyedHasICSloppyArgumentsAssembler::destroy(this)
    }
}

impl Generate {
    pub unsafe fn HasIndexedInterceptorIC(state: *mut CodeAssemblerState) {
        rt::object!(assembler = HasIndexedInterceptorICAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"HasIndexedInterceptorIC".as_ptr(),
            c"../../src/builtins/builtins-handler-gen.cc".as_ptr(),
            479,
        );
        CodeStubAssembler::emit_builtin_prolog(assembler as *mut CodeStubAssembler, builtin::HasIndexedInterceptorIC);
        HasIndexedInterceptorICAssembler::generate_has_indexed_interceptor_ic_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasIndexedInterceptorICAssembler {
    pub base: CodeStubAssembler,
}

impl HasIndexedInterceptorICAssembler {
    pub unsafe fn generate_has_indexed_interceptor_ic_impl(this: *mut Self) {
        let receiver = Self::parameter::<JSObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_854_VALUE.p() }),
        );
        let key = Self::parameter::<Object>(
            this,
            LoadWithVectorDescriptorParameterIndices::Name,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1925_VALUE.p() }),
        );
        let slot = Self::parameter::<Smi>(
            this,
            LoadWithVectorDescriptorParameterIndices::Slot,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_765_VALUE.p() }),
        );
        let vector = Self::parameter::<HeapObject>(
            this,
            LoadWithVectorDescriptorParameterIndices::Vector,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1859_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            LoadWithVectorDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1973_VALUE.p() }),
        );
        rt::object!(
            if_keyispositivesmi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_keyisinvalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_positive_smi(
                this as *mut CodeStubAssembler,
                key,
            )),
            if_keyispositivesmi,
            if_keyisinvalid,
            BranchHint::None,
        );
        bind!(this, if_keyispositivesmi);
        CodeAssembler::tail_call_runtime_function_id_t_node::<JSObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::HasElementWithInterceptor,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
        );
        bind!(this, if_keyisinvalid);
        CodeAssembler::tail_call_runtime_t_node_t_node_object::<JSObject, Smi, HeapObject>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::KeyedHasIC_Miss,
            TNode::<Object>::from_t_node_context(context),
            receiver,
            key,
            slot,
            vector,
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
        index: LoadWithVectorDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for HasIndexedInterceptorICAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasIndexedInterceptorICAssembler) { HasIndexedInterceptorICAssembler::destroy(this) }
}
