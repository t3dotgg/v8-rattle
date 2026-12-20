// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-native-context-specialization.cc, src/compiler/js-native-context-specialization.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::kExternalPointerNullTag;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__hash_table::__Cr_op_ne_T_T_abc4b;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_function_fn_e5b47};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_PropertyCellRef_0, op_shl_StdoutStream_d009, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_string_0, op_shl_i8_array_ref,
};
use crate::lib::__utility::pair::pair;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_u8;
use crate::lib::string::string;
use crate::lib::tuple::tuple_Node_ptr_ref_Node_ptr_ref;
use crate::lib::unordered_set::unordered_set_Handle_String__b2e5;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::ApiFunction;
use crate::src::base::bit_field::{
    BitField_bool_17_1, BitField_bool_18_1, BitField_i32_10_20, BitField_u32_19_11, BitField_u32_6_11,
    base_kShift_1b599, base_kShift_55e82, base_kShift_f0bc7,
};
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27, base_op_and_T_T_26ac5, base_op_or_T_T_62dcf};
use crate::src::base::iterator::{TupleIterator_const_MapRef_ptr_33e1, iterator_range};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::tnode::{BoolT, Int32T, PhiMachineRepresentationOf_Boolean, SloppyTNode, TNode, Word32T};
use crate::src::common::globals::{
    ConvertReceiverMode, KeyedAccessLoadMode, LanguageMode, LoadModeHandlesHoles, LoadModeHandlesOOB, SpeculationMode,
    StoreModeCanGrow, StoreModeHandlesCOW, StoreModeIgnoresTypeArrayOOB, WhereToStart, allocation_type, branch_hint,
    convert_receiver_mode, define_keyed_own_property_in_literal_flag, kExternalBigInt64Array, kExternalBigUint64Array,
    kExternalUint8ClampedArray, kMaxDoubleStringLength, kMaxInt, kRelaxedLoad, kStartAtPrototype, kStartAtReceiver,
    kTaggedSize, keyed_access_store_mode, language_mode, silence_nan_mode, speculation_mode, stub_call_mode,
    typed_array_access_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::{AccessInfoFactory, ElementAccessInfo, PropertyAccessInfo};
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{
    CommonOperatorBuilder, FrameState, FrameStateInfoOf, ProjectionIndexOf, branch_semantics, region_observability,
};
use crate::src::compiler::common_utils::ConcatenateStrings;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::fast_api_calls::GetFastApiCallTarget;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{
    CloneFrameState, CreateStubBuiltinContinuationFrameState, FrameStateInfo, OutputFrameStateCombine,
    continuation_frame_state_mode,
};
use crate::src::compiler::globals::{GetArrayTypeFromElementsKind, call_feedback_relation, kTaggedBase};
use crate::src::compiler::graph_assembler::{
    GraphAssembler, JSGraphAssembler, JSGraphAssembler_CatchScope, JSGraphAssembler_IfBuilder1,
};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AccessMode, CFunctionInfoWithDetails, ContextRef, DescriptorArrayRef, FunctionTemplateInfoRef, HeapObjectRef,
    IsAnyStore, JSArrayRef, JSBoundFunctionRef, JSFunctionRef, JSGlobalObjectRef, JSGlobalProxyRef, JSObjectRef,
    JSTypedArrayRef, MapRef, NameRef, NativeContextRef, ObjectRef, OptionalRef, OptionalRef_ArrowOperatorHelper,
    PropertyCellRef, ScopeInfoRef, SharedFunctionInfoRef, StringRef, WeakHomomorphicFixedArrayRef, access_mode,
    oddball_type,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallFrequency, DefineNamedOwnPropertyParameters, FeedbackParameter, ForInParameters, GetIteratorParameters,
    JSBinaryOpNode, JSCallNodeBase, JSCallOrConstructNode, JSDefineKeyedOwnPropertyInLiteralNode,
    JSDefineKeyedOwnPropertyNode, JSDefineNamedOwnPropertyNode, JSFindNonDefaultConstructorOrConstructNode,
    JSForInNextNode, JSGetIteratorNode, JSHasPropertyNode, JSLoadGlobalNode, JSLoadNamedFromSuperNode, JSLoadNamedNode,
    JSLoadPropertyNode, JSOperatorBuilder, JSSetKeyedPropertyNode, JSSetNamedPropertyNode, JSStoreGlobalNode,
    JSStoreInArrayLiteralNode, LoadGlobalParameters, NamedAccess, PropertyAccess, StoreGlobalParameters,
    ToObjectModeOf, for_in_mode, to_object_mode,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Control, Edge, Effect, Node, Node_UseEdges_iterator};
use crate::src::compiler::node_matchers::{
    FloatMatcher, HeapObjectMatcher, ValueMatcher, ValueMatcher_Handle_HeapObject_25,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::processed_feedback::{
    CallFeedback, ElementAccessFeedback, GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, KeyedAccessMode,
    MegaDOMPropertyAccessFeedback, NamedAccessFeedback, ProcessedFeedback,
};
use crate::src::compiler::property_access_builder::{
    HasOnlyNonResizableTypedArrayMaps, HasOnlyStringMaps, HasOnlyStringWrapperMaps, PropertyAccessBuilder,
};
use crate::src::compiler::simplified_operator::{
    ConstFieldInfo, ElementAccess, ElementsTransition, ElementsTransitionWithMultipleSources, FieldAccess,
    GrowFastElementsMode, SimplifiedOperatorBuilder, big_int_operation_hint, check_bounds_flag,
    check_float64_hole_mode, check_maps_flag, grow_fast_elements_mode, number_operation_hint, op_or_CheckBoundsFlag,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier, kPointerWriteBarrier};
use crate::src::copies::base::iterator::zip_1200;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_MapRef_ptr_Lambda;
use crate::src::copies::lib::tuple::{get_0_MapRef_ref_6c16, get_1_MapRef_ref_f2fc, tie_Node_ptr_Node_ptr};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, ElementsKindToShiftSize, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS,
    IsDoubleElementsKind, IsFastElementsKind, IsHoleyElementsKind, IsHoleyOrDictionaryElementsKind,
    IsRabGsabTypedArrayElementsKind, IsSimpleMapChangeTransition, IsSmiElementsKind, IsSmiOrObjectElementsKind,
    IsTypedArrayElementsKind, IsTypedArrayOrRabGsabTypedArrayElementsKind, PACKED_SMI_ELEMENTS,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsSpecialReceiverInstanceType, Object};
use crate::src::objects::oddball::{Boolean, False, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{Representation, property_cell_type, property_kind, property_location};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, String_};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::{
    ZoneUnorderedSet_Handle_String__hash_equal_to, ZoneVector, ZoneVector_pair_Node_ptr_Representation,
};
use rt::offset_of;

pub unsafe fn HasNumberMaps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if MapRef::IsHeapNumberMap(&raw const map) {
            return true;
        }
    }
    false
}

pub unsafe fn HasOnlyJSArrayMaps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::IsJSArrayMap(&raw const map) {
            return false;
        }
    }
    true
}

impl JSNativeContextSpecialization {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        flags: Flags<u32, u32>,
        zone: *mut Zone,
        shared_zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JSNativeContextSpecialization_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).flags_ = flags;
        (*this).global_object_ = JSGlobalObjectRef::object(&NativeContextRef::global_object(
            &JSHeapBroker::target_native_context(broker),
            broker,
        ));
        (*this).global_proxy_ = JSGlobalProxyRef::object(&NativeContextRef::global_proxy_object(
            &JSHeapBroker::target_native_context(broker),
            broker,
        ));
        (*this).zone_ = zone;
        (*this).shared_zone_ = shared_zone;
        (*this).type_cache_ = TypeCache::Get();
        ZoneUnorderedSet_Handle_String__hash_equal_to::ctor(&raw mut (*this).created_strings_, zone, 0);
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kJSAdd => return Self::ReduceJSAdd(this, node),
            IrOpcode::kJSAsyncFunctionEnter => return Self::ReduceJSAsyncFunctionEnter(this, node),
            IrOpcode::kJSAsyncFunctionReject => return Self::ReduceJSAsyncFunctionReject(this, node),
            IrOpcode::kJSAsyncFunctionResolve => return Self::ReduceJSAsyncFunctionResolve(this, node),
            IrOpcode::kJSGetSuperConstructor => return Self::ReduceJSGetSuperConstructor(this, node),
            IrOpcode::kJSFindNonDefaultConstructorOrConstruct => {
                return Self::ReduceJSFindNonDefaultConstructorOrConstruct(this, node);
            }
            IrOpcode::kJSInstanceOf => return Self::ReduceJSInstanceOf(this, node),
            IrOpcode::kJSHasInPrototypeChain => return Self::ReduceJSHasInPrototypeChain(this, node),
            IrOpcode::kJSOrdinaryHasInstance => return Self::ReduceJSOrdinaryHasInstance(this, node),
            IrOpcode::kJSPromiseResolve => return Self::ReduceJSPromiseResolve(this, node),
            IrOpcode::kJSResolvePromise => return Self::ReduceJSResolvePromise(this, node),
            IrOpcode::kJSLoadGlobal => return Self::ReduceJSLoadGlobal(this, node),
            IrOpcode::kJSStoreGlobal => return Self::ReduceJSStoreGlobal(this, node),
            IrOpcode::kJSLoadNamed => return Self::ReduceJSLoadNamed(this, node),
            IrOpcode::kJSLoadNamedFromSuper => return Self::ReduceJSLoadNamedFromSuper(this, node),
            IrOpcode::kJSSetNamedProperty => return Self::ReduceJSSetNamedProperty(this, node),
            IrOpcode::kJSHasProperty => return Self::ReduceJSHasProperty(this, node),
            IrOpcode::kJSLoadProperty => return Self::ReduceJSLoadProperty(this, node),
            IrOpcode::kJSSetKeyedProperty => return Self::ReduceJSSetKeyedProperty(this, node),
            IrOpcode::kJSDefineKeyedOwnProperty => return Self::ReduceJSDefineKeyedOwnProperty(this, node),
            IrOpcode::kJSDefineNamedOwnProperty => return Self::ReduceJSDefineNamedOwnProperty(this, node),
            IrOpcode::kJSDefineKeyedOwnPropertyInLiteral => {
                return Self::ReduceJSDefineKeyedOwnPropertyInLiteral(this, node);
            }
            IrOpcode::kJSStoreInArrayLiteral => return Self::ReduceJSStoreInArrayLiteral(this, node),
            IrOpcode::kJSToObject => return Self::ReduceJSToObject(this, node),
            IrOpcode::kJSToString => return Self::ReduceJSToString(this, node),
            IrOpcode::kJSGetIterator => return Self::ReduceJSGetIterator(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    // If {node} is a HeapConstant<String>, return the String's length. If {node} is
    // a number, return the maximum size that a stringified number can have.
    // Otherwise, we can't easily convert {node} into a String, and we return
    // nullopt.
    // static
    pub unsafe fn GetMaxStringLength(broker: *mut JSHeapBroker, node: *mut Node) -> __Cr_optional_15d95<usize> {
        let matcher = HeapObjectMatcher::new(node);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const matcher.base)
            && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const matcher, broker).base)
        {
            let input = ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const matcher, broker).base);
            return __Cr_optional_15d95::<usize>::__Cr_new_u32_0_u32_ref_389_bdabc(StringRef::length(&raw const input));
        }
        let number_matcher = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(node);
        if ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const number_matcher.base) {
            return __Cr_optional_15d95::<usize>::new_i32_ref(kMaxDoubleStringLength);
        }
        // We don't support objects with possibly monkey-patched prototype.toString
        // as it might have side-effects, so we shouldn't attempt lowering them.
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
    }

    pub unsafe fn ReduceJSToString(this: *mut Self, node: *mut Node) -> Reduction {
        let input = Node::InputAt(node, 0);
        let matcher = HeapObjectMatcher::new(input);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const matcher.base)
            && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const matcher, Self::broker(this)).base)
        {
            let reduction = Reducer::Changed(input);
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                reduction.replacement(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return reduction;
        }
        // TODO(turbofan): This optimization is weaker than what we used to have
        // in js-typed-lowering for OrderedNumbers. We don't have types here though,
        // so alternative approach should be designed if this causes performance
        // regressions and the stronger optimization should be re-implemented.
        let number_matcher = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(input);
        if ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const number_matcher.base) {
            let num_str = FactoryBase::<LocalFactory>::internal_DoubleToString_f64_bool_NumberCacheMode_35ccb(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(Self::broker(this)))
                    as *mut FactoryBase<LocalFactory>,
                *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const number_matcher.base),
                true,
                number_cache_mode::kBoth,
            );
            let reduced = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::HeapConstant(
                    Self::common(this),
                    &Handle::<HeapObject>::new_T_172::<String_>(
                        JSHeapBroker::CanonicalPersistentHandle_325::<String_>(Self::broker(this), num_str),
                    ),
                ),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                reduced,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(reduced);
        }
        Reducer::NoChange()
    }

    // Return a String from {node}, which should be either a HeapConstant<String>
    // (in which case we return the String), or a number (in which case we convert
    // it to a String).
    pub unsafe fn CreateStringConstant(this: *mut Self, node: *mut Node) -> Handle<String_> {
        let number_matcher = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(node);
        if ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const number_matcher.base) {
            // Note that we do not store the result of NumberToString in
            // {created_strings_}, because the latter is used to know if strings are
            // safe to be used in the background, but we always have as additional
            // information the node from which the string was created ({node} is that
            // case), and if this node is a kHeapNumber, then we know that we must have
            // created the string, and that there it is safe to read. So, we don't need
            // {created_strings_} in that case.
            FactoryBase::<LocalFactory>::internal_DoubleToString_f64_bool_NumberCacheMode_35ccb(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(Self::broker(this)))
                    as *mut FactoryBase<LocalFactory>,
                *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const number_matcher.base),
                true,
                number_cache_mode::kBoth,
            )
        } else {
            let matcher = HeapObjectMatcher::new(node);
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const matcher.base)
                && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const matcher, Self::broker(this)).base)
            {
                StringRef::object(&ObjectRef::AsString(
                    &HeapObjectMatcher::Ref(&raw const matcher, Self::broker(this)).base,
                ))
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        }
    }
}

pub unsafe fn IsStringConstant(broker: *mut JSHeapBroker, node: *mut Node) -> bool {
    let matcher = HeapObjectMatcher::new(node);
    ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const matcher.base)
        && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const matcher, broker).base)
}

pub unsafe fn IsStringWithNonAccessibleContent(broker: *mut JSHeapBroker, node: *mut Node) -> bool {
    let matcher = HeapObjectMatcher::new(node);
    if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const matcher.base)
        && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const matcher, broker).base)
    {
        let input = ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const matcher, broker).base);
        return !StringRef::IsContentAccessible(&raw const input);
    }
    false
}

impl JSNativeContextSpecialization {
    pub unsafe fn ReduceJSAsyncFunctionEnter(this: *mut Self, node: *mut Node) -> Reduction {
        let closure = NodeProperties::GetValueInput(node, 0);
        let receiver = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        // Create the promise for the async function.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            JSOperatorBuilder::CreatePromise(Self::javascript(this)),
            context,
            effect,
        );
        let promise = effect;
        // Create the JSAsyncFunctionObject based on the BytecodeArray
        // extracted from the top-most frame in {frame_state}.
        let state_info = *FrameStateInfoOf(Node::op(frame_state));
        let bytecode_array = FrameStateInfo::bytecode_array(&raw const state_info).ToHandleChecked();
        let register_count =
            (BytecodeArray::parameter_count_without_receiver(bytecode_array.internal_op_arrow_const_e867b().op_arrow())
                as i32)
                .wrapping_add(BytecodeArray::register_count(bytecode_array.internal_op_arrow_const_e867b().op_arrow()));
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::CanAllocateArray(&raw mut ab, register_count, fixed_array_map, allocation_type::kYoung) {
            return Reducer::NoChange();
        }
        effect = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            JSOperatorBuilder::CreateAsyncFunctionObject(Self::javascript(this), register_count),
            closure,
            receiver,
            promise,
            context,
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceJSAsyncFunctionReject(this: *mut Self, node: *mut Node) -> Reduction {
        let async_function_object = NodeProperties::GetValueInput(node, 0);
        let reason = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let mut frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        // Load the promise from the {async_function_object}.
        let promise: *mut Node = {
            let mut t_1 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_1 = AccessBuilder::ForJSAsyncFunctionObjectPromise();
                    &raw const t_1
                }),
                async_function_object,
                effect,
                control,
            );
            effect
        };
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // JSRejectPromise operation (which yields undefined).
        let mut parameters: [*mut Node; 1] = [promise];
        frame_state = CreateStubBuiltinContinuationFrameState(
            Self::jsgraph(this),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            &raw mut parameters as *const *mut Node,
            size_of::<[i8; 1]>() as i32,
            frame_state,
            continuation_frame_state_mode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_Node_ptr();
        // Disable the additional debug event for the rejection since a
        // debug event already happend for the exception that got us here.
        let debug_event = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        effect = TFGraph::NewNode_Node_ptr_c434(
            Self::graph(this),
            JSOperatorBuilder::RejectPromise(Self::javascript(this)),
            promise,
            reason,
            debug_event,
            context,
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, promise, effect, control);
        AdvancedReducer::Replace(promise)
    }

    pub unsafe fn ReduceJSAsyncFunctionResolve(this: *mut Self, node: *mut Node) -> Reduction {
        let async_function_object = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let mut frame_state = NodeProperties::GetFrameStateInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        // Load the promise from the {async_function_object}.
        let promise: *mut Node = {
            let mut t_1 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_1 = AccessBuilder::ForJSAsyncFunctionObjectPromise();
                    &raw const t_1
                }),
                async_function_object,
                effect,
                control,
            );
            effect
        };
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // JSResolvePromise operation (which yields undefined).
        let mut parameters: [*mut Node; 1] = [promise];
        frame_state = CreateStubBuiltinContinuationFrameState(
            Self::jsgraph(this),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            &raw mut parameters as *const *mut Node,
            size_of::<[i8; 1]>() as i32,
            frame_state,
            continuation_frame_state_mode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_Node_ptr();
        effect = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            JSOperatorBuilder::ResolvePromise(Self::javascript(this)),
            promise,
            value,
            context,
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, promise, effect, control);
        AdvancedReducer::Replace(promise)
    }

    pub unsafe fn StringCanSafelyBeRead(this: *mut Self, node: *mut Node, str_: Handle<String_>) -> bool {
        if JSHeapBroker::IsMainThread(Self::broker(this)) {
            // All strings are safe to be read on the main thread.
            return true;
        }
        if Node::opcode(node) == IrOpcode::kNumberConstant {
            // If {node} is a number constant, then {str} is the stringification of this
            // number which we must have created ourselves.
            return true;
        }
        !IsStringWithNonAccessibleContent(Self::broker(this), node)
            || __Cr_op_ne_T_T_abc4b::<Handle<String_>, Handle<String_>>(
                unordered_set_Handle_String__b2e5::find_Handle_String__ref(
                    &raw mut (*this).created_strings_.base,
                    &raw const str_,
                ),
                unordered_set_Handle_String__b2e5::__Cr_end_03469(&raw mut (*this).created_strings_.base),
            )
    }

    pub unsafe fn ReduceJSAdd(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = Node::InputAt(node, 0);
        let rhs = Node::InputAt(node, 1);
        let mut lhs_len = Self::GetMaxStringLength(Self::broker(this), lhs);
        let mut rhs_len = Self::GetMaxStringLength(Self::broker(this), rhs);
        if !lhs_len.__Cr_to_bool_const_b2e93() || !rhs_len.__Cr_to_bool_const_b2e93() {
            return Reducer::NoChange();
        }
        // Fold if at least one of the parameters is a string constant and the
        // addition won't throw due to too long result.
        if (*__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut lhs_len)).wrapping_add(*__Cr_optional_15d95::<
            usize,
        >::__Cr_op_deref_67575(
            &raw mut rhs_len
        )) <= String_::kMaxLength as usize
            && (IsStringConstant(Self::broker(this), lhs) || IsStringConstant(Self::broker(this), rhs))
        {
            // We need canonical handles for {left} and {right}, in order to be able to
            // search {created_strings_} if needed.
            let left = JSHeapBroker::CanonicalPersistentHandle_325::<String_>(
                Self::broker(this),
                Self::CreateStringConstant(this, lhs),
            );
            let right = JSHeapBroker::CanonicalPersistentHandle_325::<String_>(
                Self::broker(this),
                Self::CreateStringConstant(this, rhs),
            );
            if !(Self::StringCanSafelyBeRead(this, lhs, left) && Self::StringCanSafelyBeRead(this, rhs, right)) {
                if String_::length(left.internal_op_arrow_const_e867b().op_arrow())
                    .wrapping_add(String_::length(right.internal_op_arrow_const_e867b().op_arrow()))
                    > ConsString::kMinLength
                {
                    // We can create a ConsString with {left} and {right}, without needing
                    // to read their content.
                    let concatenated = FactoryBase::<LocalFactory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_fb17b(LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(Self::broker(this))) as *mut FactoryBase<LocalFactory>, left, right, allocation_type::kOld).ToHandleChecked();
                    let reduced = TFGraph::NewNode(
                        Self::graph(this),
                        CommonOperatorBuilder::HeapConstant(
                            Self::common(this),
                            &Handle::<HeapObject>::new_T_172::<String_>(JSHeapBroker::CanonicalPersistentHandle_325::<
                                String_,
                            >(
                                Self::broker(this), concatenated
                            )),
                        ),
                    );
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        node,
                        reduced,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::Replace(reduced);
                } else {
                    // Concatenating those strings would not produce a ConsString but rather
                    // a flat string (because the result is small). And, since the strings
                    // are not safe to be read in the background, this wouldn't be safe.
                    return Reducer::NoChange();
                }
            }
            // ConcatenateStrings won't fail, since we already checked the resulting
            // string is not too long.
            let concatenated = ConcatenateStrings(left, right, Self::broker(this)).ToHandleChecked();
            unordered_set_Handle_String__b2e5::__Cr_insert_Handle_String__ref_4f42d(
                &raw mut (*this).created_strings_.base,
                &raw const concatenated,
            );
            let reduced = TFGraph::NewNode(
                Self::graph(this),
                CommonOperatorBuilder::HeapConstant(
                    Self::common(this),
                    &Handle::<HeapObject>::new_T_172::<String_>(
                        JSHeapBroker::CanonicalPersistentHandle_325::<String_>(Self::broker(this), concatenated),
                    ),
                ),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                reduced,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(reduced);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSGetSuperConstructor(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::GetValueInput(node, 0);
        // Check if the input is a known JSFunction.
        let m = HeapObjectMatcher::new(constructor);
        if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            || !ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            return Reducer::NoChange();
        }
        let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
        let function_map = HeapObjectRef::map(&raw const function.base.base.base, Self::broker(this));
        let function_prototype = MapRef::prototype(&raw const function_map, Self::broker(this));
        // We can constant-fold the super constructor access if the
        // {function}s map is stable, i.e. we can use a code dependency
        // to guard against [[Prototype]] changes of {function}.
        if MapRef::is_stable(&raw const function_map) {
            CompilationDependencies::DependOnStableMap(Self::dependencies(this), function_map);
            let value =
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), function_prototype.base, Self::broker(this));
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSFindNonDefaultConstructorOrConstruct(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSFindNonDefaultConstructorOrConstructNode::new(node);
        let this_function = n.this_function().to_Node_ptr();
        let new_target = n.new_target().to_Node_ptr();
        let mut effect = n.base.effect().base.to_Node_ptr();
        let control = n.base.control();
        // If the JSFindNonDefaultConstructorOrConstruct operation is inside a try
        // catch, wiring up the graph is complex (reason: if
        // JSFindNonDefaultConstructorOrConstruct reduces to a constant which is
        // something else than a default base ctor, it cannot throw an exception, and
        // the try-catch structure has to be rewired). As this use case is rare, give
        // up optimizing it here.
        if NodeProperties::IsExceptionalCall(node, std::ptr::null_mut::<*mut Node>()) {
            return Reducer::NoChange();
        }
        // Check if the input is a known JSFunction.
        let m = HeapObjectMatcher::new(this_function);
        if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            || !ObjectRef::IsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            return Reducer::NoChange();
        }
        let this_function_ref = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
        let function_map = HeapObjectRef::map(&raw const this_function_ref.base.base.base, Self::broker(this));
        let mut current = MapRef::prototype(&raw const function_map, Self::broker(this));
        // The uppermost JSFunction on the class hierarchy (above it, there can be
        // other JSObjects, e.g., Proxies).
        let mut last_function = OptionalRef::<JSObjectRef>::new();
        let mut return_value = std::ptr::null_mut::<Node>();
        let mut ctor_or_instance = std::ptr::null_mut::<Node>();
        // Walk the class inheritance tree until we find a ctor which is not a default
        // derived ctor.
        loop {
            if !ObjectRef::IsJSFunction(&raw const current.base) {
                return Reducer::NoChange();
            }
            let current_function = ObjectRef::AsJSFunction(&raw const current.base);
            // If there are class fields, bail out. TODO(v8:13091): Handle them here.
            if SharedFunctionInfoRef::requires_instance_members_initializer(&JSFunctionRef::shared(
                &raw const current_function,
                Self::broker(this),
            )) {
                return Reducer::NoChange();
            }
            // If there are private methods, bail out. TODO(v8:13091): Handle them here.
            if ScopeInfoRef::ClassScopeHasPrivateBrand(&ContextRef::scope_info(
                &JSFunctionRef::context(&raw const current_function, Self::broker(this)),
                Self::broker(this),
            )) {
                return Reducer::NoChange();
            }
            let kind =
                SharedFunctionInfoRef::kind(&JSFunctionRef::shared(&raw const current_function, Self::broker(this)));
            if kind != function_kind::kDefaultDerivedConstructor {
                // The hierarchy walk will end here; this is the last change to bail out
                // before creating new nodes.
                if !CompilationDependencies::DependOnArrayIteratorProtector(Self::dependencies(this)) {
                    return Reducer::NoChange();
                }
                last_function = OptionalRef::<JSObjectRef>::new_JSFunctionRef(current_function);
                if kind == function_kind::kDefaultBaseConstructor {
                    return_value = JSGraph::BooleanConstant(Self::jsgraph(this), true).to_Node_ptr();
                    // Generate a builtin call for creating the instance.
                    let constructor = JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        current_function.base.base.base.base,
                        Self::broker(this),
                    );
                    let old_frame_state = n.base.frame_state();
                    let old_poke_offset =
                        FrameStateInfo::state_combine(old_frame_state.frame_state_info()).GetOffsetToPokeAt();
                    let new_frame_state = CloneFrameState(
                        Self::jsgraph(this),
                        old_frame_state,
                        OutputFrameStateCombine::PokeAt(old_poke_offset.wrapping_sub(1)),
                    );
                    ctor_or_instance = TFGraph::NewNode_Node_ptr_7bae(
                        Self::graph(this),
                        JSOperatorBuilder::Create(JSGraph::javascript(Self::jsgraph(this))),
                        constructor,
                        new_target,
                        n.base.context(),
                        new_frame_state,
                        effect,
                        control,
                    );
                    effect = ctor_or_instance;
                } else {
                    return_value = JSGraph::BooleanConstant(Self::jsgraph(this), false).to_Node_ptr();
                    ctor_or_instance = JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        current_function.base.base.base.base,
                        Self::broker(this),
                    );
                }
                break;
            }
            // Keep walking up the class tree.
            current = MapRef::prototype(
                &HeapObjectRef::map(&raw const current_function.base.base.base, Self::broker(this)),
                Self::broker(this),
            );
        }
        CompilationDependencies::DependOnStablePrototypeChain(
            Self::dependencies(this),
            function_map,
            kStartAtReceiver,
            last_function,
        );
        // Update the uses of {node}.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            let user = edge.from();
            if NodeProperties::IsEffectEdge(edge) {
                Edge::UpdateTo(&raw mut edge, effect);
            } else if NodeProperties::IsControlEdge(edge) {
                Edge::UpdateTo(&raw mut edge, control.base.to_Node_ptr());
            } else {
                match ProjectionIndexOf(Node::op(user)) {
                    0 => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(this as *mut AdvancedReducer, user, return_value);
                    }
                    1 => {
                        AdvancedReducer::Replace_Node_ptr_Node_ptr(
                            this as *mut AdvancedReducer,
                            user,
                            ctor_or_instance,
                        );
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        Node::Kill(node);
        AdvancedReducer::Replace(return_value)
    }

    pub unsafe fn ReduceJSInstanceOf(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSBinaryOpNode::new(node);
        let p = n.Parameters();
        let object = n.left().to_Node_ptr();
        let mut constructor = n.right().to_Node_ptr();
        let context = n.base.context();
        let frame_state = n.base.frame_state();
        let mut effect = n.base.effect();
        let control = n.base.control();
        // Check if the right hand side is a known {receiver}, or
        // we have feedback from the InstanceOfIC.
        let m = HeapObjectMatcher::new(constructor);
        let receiver: OptionalRef<JSObjectRef> =
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                && ObjectRef::IsJSObject(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
            {
                OptionalRef::<JSObjectRef>::new_JSObjectRef(ObjectRef::AsJSObject(
                    &HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base,
                ))
            } else if (*FeedbackParameter::feedback(p)).IsValid() {
                let feedback =
                    JSHeapBroker::GetFeedbackForInstanceOf(Self::broker(this), &{ *FeedbackParameter::feedback(p) });
                if (*feedback).IsInsufficient() {
                    return Reducer::NoChange();
                }
                (*ProcessedFeedback::AsInstanceOf(feedback)).base.value()
            } else {
                return Reducer::NoChange();
            };
        if !receiver.has_value() {
            return Reducer::NoChange();
        }
        let receiver_map = HeapObjectRef::map(
            OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(&mut receiver.compiler_op_arrow_const_649d4())
                as *const HeapObjectRef,
            Self::broker(this),
        );
        let name = JSHeapBroker::has_instance_symbol(Self::broker(this)).base;
        rt::local!(access_info, PropertyAccessInfo);
        JSHeapBroker::GetPropertyAccessInfo(
            access_info,
            Self::broker(this),
            receiver_map,
            name,
            access_mode::kLoad,
            OptionalRef::<ObjectRef>::new(),
        );
        // TODO(v8:11457) Support dictionary mode holders here.
        if PropertyAccessInfo::IsInvalid(access_info) || PropertyAccessInfo::HasDictionaryHolder(access_info) {
            return Reducer::NoChange();
        }
        PropertyAccessInfo::RecordDependencies(access_info, Self::dependencies(this));
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        if PropertyAccessInfo::IsNotFound(access_info) {
            // If there's no @@hasInstance handler, the OrdinaryHasInstance operation
            // takes over, but that requires the constructor to be callable.
            if !MapRef::is_callable(&raw const receiver_map) {
                return Reducer::NoChange();
            }
            CompilationDependencies::DependOnStablePrototypeChains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                kStartAtPrototype,
                OptionalRef::<JSObjectRef>::new(),
            );
            // Monomorphic property access.
            PropertyAccessBuilder::BuildCheckMaps(
                &raw mut access_builder,
                constructor,
                &raw mut effect,
                control,
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                false,
            );
            // Lower to OrdinaryHasInstance(C, O).
            NodeProperties::ReplaceValueInput(node, constructor, 0);
            NodeProperties::ReplaceValueInput(node, object, 1);
            NodeProperties::ReplaceEffectInput(node, effect.base.to_Node_ptr(), 0);
            Node::RemoveInput(node, JSBinaryOpNode::FeedbackVectorIndex());
            NodeProperties::ChangeOp(node, JSOperatorBuilder::OrdinaryHasInstance(Self::javascript(this)));
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSOrdinaryHasInstance(this, node));
        }
        if PropertyAccessInfo::IsFastDataConstant(access_info) {
            let holder = PropertyAccessInfo::holder(access_info);
            let found_on_proto = holder.has_value();
            let holder_ref: JSObjectRef = if found_on_proto {
                holder.compiler_value_const_7dc3a()
            } else {
                receiver.compiler_value_const_7dc3a()
            };
            if PropertyAccessInfo::field_representation(access_info).IsDouble() {
                return Reducer::NoChange();
            }
            let constant = JSObjectRef::GetOwnFastConstantDataProperty(
                &raw const holder_ref,
                Self::broker(this),
                PropertyAccessInfo::field_representation(access_info),
                PropertyAccessInfo::field_index(access_info),
                Self::dependencies(this),
            );
            if !constant.has_value()
                || !ObjectRef::IsHeapObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                    &mut constant.compiler_op_arrow_const_e4f7d(),
                ))
                || !MapRef::is_callable(&HeapObjectRef::map(
                    &ObjectRef::AsHeapObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut constant.compiler_op_arrow_const_e4f7d(),
                    )),
                    Self::broker(this),
                ))
            {
                return Reducer::NoChange();
            }
            if found_on_proto {
                CompilationDependencies::DependOnStablePrototypeChains(
                    Self::dependencies(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                    kStartAtPrototype,
                    OptionalRef::<JSObjectRef>::new_JSObjectRef(holder.compiler_value_const_7dc3a()),
                );
            }
            // Check that {constructor} is actually {receiver}.
            constructor = PropertyAccessBuilder::BuildCheckValue(
                &raw mut access_builder,
                constructor,
                &raw mut effect,
                control,
                receiver.compiler_op_deref_const_42eec().base.base.base,
            );
            // Monomorphic property access.
            PropertyAccessBuilder::BuildCheckMaps(
                &raw mut access_builder,
                constructor,
                &raw mut effect,
                control,
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                false,
            );
            // Create a nested frame state inside the current method's most-recent frame
            // state that will ensure that deopts that happen after this point will not
            // fallback to the last Checkpoint--which would completely re-execute the
            // instanceof logic--but rather create an activation of a version of the
            // ToBoolean stub that finishes the remaining work of instanceof and returns
            // to the caller without duplicating side-effects upon a lazy deopt.
            let continuation_frame_state = CreateStubBuiltinContinuationFrameState(
                Self::jsgraph(this),
                builtin::ToBooleanLazyDeoptContinuation,
                context.to_Node_ptr(),
                std::ptr::null::<*mut Node>(),
                0,
                frame_state.base.base.to_Node_ptr(),
                continuation_frame_state_mode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_Node_ptr();
            // Call the @@hasInstance handler.
            let target = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                constant.compiler_op_deref_const_636c6(),
                Self::broker(this),
            );
            let feedback = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            // Value inputs plus context, frame state, effect, control.
            Node::EnsureInputCount(node, TFGraph::zone(Self::graph(this)), 8);
            Node::ReplaceInput(node, JSCallNodeBase::<997>::TargetIndex(), target);
            Node::ReplaceInput(node, JSCallNodeBase::<997>::ReceiverIndex(), constructor);
            Node::ReplaceInput(node, JSCallOrConstructNode::ArgumentIndex(0), object);
            Node::ReplaceInput(node, 3, feedback);
            Node::ReplaceInput(node, 4, context.to_Node_ptr());
            Node::ReplaceInput(node, 5, continuation_frame_state);
            Node::ReplaceInput(node, 6, effect.base.to_Node_ptr());
            Node::ReplaceInput(node, 7, control.base.to_Node_ptr());
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::Call(
                    Self::javascript(this),
                    JSCallOrConstructNode::ArityForArgc(1) as usize,
                    &CallFrequency::new(),
                    &FeedbackSource::new(),
                    convert_receiver_mode::kNotNullOrUndefined,
                    speculation_mode::kDisallowSpeculation,
                    call_feedback_relation::kUnrelated,
                ),
            );
            // Rewire the value uses of {node} to ToBoolean conversion of the result.
            let value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
                node,
            );
            let range_1 = Node::use_edges(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                let mut edge = begin_1.op_deref();
                if NodeProperties::IsValueEdge(edge) && edge.from() != value {
                    Edge::UpdateTo(&raw mut edge, value);
                    AdvancedReducer::Revisit(this as *mut AdvancedReducer, edge.from());
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_1);
            }
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn InferHasInPrototypeChain(
        this: *mut Self,
        receiver: *mut Node,
        effect: Effect,
        prototype: HeapObjectRef,
    ) -> JSNativeContextSpecialization_InferHasInPrototypeChainResult {
        let mut receiver_maps = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::InferMapsUnsafe(Self::broker(this), receiver, effect, &raw mut receiver_maps);
        if result == NodeProperties::kNoMaps {
            return Self::kMayBeInPrototypeChain;
        }
        let mut receiver_map_refs = ZoneVector::<MapRef>::new(Self::zone(this));
        // Try to determine either that all of the {receiver_maps} have the given
        // {prototype} in their chain, or that none do. If we can't tell, return
        // kMayBeInPrototypeChain.
        let mut all = true;
        let mut none = true;
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const receiver_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(&raw const receiver_maps);
        while begin_1.op_ne(end_1) {
            let mut map = begin_1.op_deref();
            ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut receiver_map_refs, &raw const map);
            if result == NodeProperties::kUnreliableMaps && !MapRef::is_stable(&raw const map) {
                return Self::kMayBeInPrototypeChain;
            }
            loop {
                if IsSpecialReceiverInstanceType(MapRef::instance_type(&raw const map)) {
                    return Self::kMayBeInPrototypeChain;
                }
                if !MapRef::IsJSObjectMap(&raw const map) {
                    all = false;
                    break;
                }
                let map_prototype = MapRef::prototype(&raw const map, Self::broker(this));
                if ObjectRef::equals(&raw const map_prototype.base, prototype.base) {
                    none = false;
                    break;
                }
                map = HeapObjectRef::map(&raw const map_prototype, Self::broker(this));
                // TODO(v8:11457) Support dictionary mode protoypes here.
                if !MapRef::is_stable(&raw const map) || MapRef::is_dictionary_map(&raw const map) {
                    return Self::kMayBeInPrototypeChain;
                }
                if MapRef::oddball_type(&raw const map, Self::broker(this)) == oddball_type::kNull {
                    all = false;
                    break;
                }
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        if !all && !none {
            return Self::kMayBeInPrototypeChain;
        }
        let mut last_prototype = OptionalRef::<JSObjectRef>::new();
        if all {
            // We don't need to protect the full chain if we found the prototype, we
            // can stop at {prototype}.  In fact we could stop at the one before
            // {prototype} but since we're dealing with multiple receiver maps this
            // might be a different object each time, so it's much simpler to include
            // {prototype}. That does, however, mean that we must check {prototype}'s
            // map stability.
            if !ObjectRef::IsJSObject(&raw const prototype.base)
                || !MapRef::is_stable(&HeapObjectRef::map(&raw const prototype, Self::broker(this)))
            {
                return Self::kMayBeInPrototypeChain;
            }
            last_prototype =
                OptionalRef::<JSObjectRef>::new_JSObjectRef(ObjectRef::AsJSObject(&raw const prototype.base));
        }
        let start: WhereToStart =
            if result == NodeProperties::kUnreliableMaps { kStartAtReceiver } else { kStartAtPrototype };
        CompilationDependencies::DependOnStablePrototypeChains(
            Self::dependencies(this),
            &raw const receiver_map_refs,
            start,
            last_prototype,
        );
        if all { Self::kIsInPrototypeChain } else { Self::kIsNotInPrototypeChain }
    }

    pub unsafe fn ReduceJSHasInPrototypeChain(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let prototype = NodeProperties::GetValueInput(node, 1);
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        // Check if we can constant-fold the prototype chain walk
        // for the given {value} and the {prototype}.
        let m = HeapObjectMatcher::new(prototype);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let result = Self::InferHasInPrototypeChain(
                this,
                value,
                effect,
                HeapObjectMatcher::Ref(&raw const m, Self::broker(this)),
            );
            if result != Self::kMayBeInPrototypeChain {
                let result_in_chain =
                    JSGraph::BooleanConstant(Self::jsgraph(this), result == Self::kIsInPrototypeChain).to_Node_ptr();
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    result_in_chain,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(result_in_chain);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSOrdinaryHasInstance(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::GetValueInput(node, 0);
        let object = NodeProperties::GetValueInput(node, 1);
        // Check if the {constructor} is known at compile time.
        let m = HeapObjectMatcher::new(constructor);
        if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            return Reducer::NoChange();
        }
        if ObjectRef::IsJSBoundFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base) {
            // OrdinaryHasInstance on bound functions turns into a recursive invocation
            // of the instanceof operator again.
            let function = ObjectRef::AsJSBoundFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            let feedback = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            NodeProperties::ReplaceValueInput(node, object, JSBinaryOpNode::LeftIndex());
            NodeProperties::ReplaceValueInput(
                node,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    JSBoundFunctionRef::bound_target_function(&raw const function, Self::broker(this)).base.base,
                    Self::broker(this),
                ),
                JSBinaryOpNode::RightIndex(),
            );
            Node::InsertInput(node, Self::zone(this), JSBinaryOpNode::FeedbackVectorIndex(), feedback);
            NodeProperties::ChangeOp(
                node,
                JSOperatorBuilder::InstanceOf(Self::javascript(this), &FeedbackSource::new()),
            );
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSInstanceOf(this, node));
        }
        if ObjectRef::IsJSFunctionWithPrototype(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base) {
            let function = ObjectRef::AsJSFunction(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            if !JSFunctionRef::has_instance_prototype(&raw const function, Self::broker(this))
                || JSFunctionRef::PrototypeRequiresRuntimeLookup(&raw const function, Self::broker(this))
            {
                return Reducer::NoChange();
            }
            let prototype = CompilationDependencies::DependOnPrototypeProperty(Self::dependencies(this), function);
            let prototype_constant =
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), prototype.base, Self::broker(this));
            // Lower the {node} to JSHasInPrototypeChain.
            NodeProperties::ReplaceValueInput(node, object, 0);
            NodeProperties::ReplaceValueInput(node, prototype_constant, 1);
            NodeProperties::ChangeOp(node, JSOperatorBuilder::HasInPrototypeChain(Self::javascript(this)));
            return Reducer::Changed(node).FollowedBy(Self::ReduceJSHasInPrototypeChain(this, node));
        }
        Reducer::NoChange()
    }

    // https://tc39.es/ecma262/#sec-promise-resolve
    pub unsafe fn ReduceJSPromiseResolve(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let mut frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        // Check if the {constructor} is the %Promise% function.
        let m = HeapObjectMatcher::new(constructor);
        if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            || !ObjectRef::equals(
                &HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base,
                NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            )
        {
            return Reducer::NoChange();
        }
        // Only optimize if {value} cannot be a JSPromise.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), value, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference)
            || MapInference::AnyOfInstanceTypesAre(inference, instance_types::JS_PROMISE_TYPE)
        {
            return Reducer::NoChange();
        }
        if !CompilationDependencies::DependOnPromiseHookProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        // Create a %Promise% instance and resolve it with {value}.
        let promise = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_Effect(
                Self::graph(this),
                JSOperatorBuilder::CreatePromise(Self::javascript(this)),
                context,
                effect,
            ),
        );
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // ResolvePromise operation (which yields undefined).
        let mut parameters: [*mut Node; 1] = [promise];
        frame_state = CreateStubBuiltinContinuationFrameState(
            Self::jsgraph(this),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            &raw mut parameters as *const *mut Node,
            size_of::<[i8; 1]>() as i32,
            frame_state.base.base.to_Node_ptr(),
            continuation_frame_state_mode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        );
        Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_f68d(
                Self::graph(this),
                JSOperatorBuilder::ResolvePromise(Self::javascript(this)),
                promise,
                value,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            promise,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(promise)
    }

    // https://tc39.es/ecma262/#sec-promise-resolve-functions
    pub unsafe fn ReduceJSResolvePromise(this: *mut Self, node: *mut Node) -> Reduction {
        let promise = NodeProperties::GetValueInput(node, 0);
        let resolution = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let control = Control::new(NodeProperties::GetControlInput(node, 0));
        // Check if we know something about the {resolution}.
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), resolution, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) {
            return Reducer::NoChange();
        }
        let resolution_maps = MapInference::GetMaps(inference);
        // Compute property access info for "then" on {resolution}.
        let mut access_infos = ZoneVector::<PropertyAccessInfo>::new(TFGraph::zone(Self::graph(this)));
        rt::local!(access_info_factory, AccessInfoFactory);
        AccessInfoFactory::ctor(access_info_factory, Self::broker(this), TFGraph::zone(Self::graph(this)));
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(resolution_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(resolution_maps);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            // Reducing to FulfillPromise skips the SameValue(resolution, promise)
            // self-resolution cycle check, which precedes the "then" lookup in the
            // spec. That is only sound because a promise resolution would carry a
            // "then" property; a JSPromise whose prototype chain was mutated to drop
            // "then" breaks that reasoning, so refuse promise values explicitly.
            // Instance types are immutable per object, so this needs no stability
            // dependency.
            if MapRef::IsJSPromiseMap(&raw const map) {
                return MapInference::NoChange(inference);
            }
            {
                rt::local!(t_1, PropertyAccessInfo);
                JSHeapBroker::GetPropertyAccessInfo(
                    t_1,
                    Self::broker(this),
                    map,
                    JSHeapBroker::then_string(Self::broker(this)).base.base,
                    access_mode::kLoad,
                    OptionalRef::<ObjectRef>::new(),
                );
                ZoneVector::<PropertyAccessInfo>::internal_push_back_PropertyAccessInfo_ref_1bdfe(
                    &raw mut access_infos,
                    t_1,
                );
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        rt::local!(access_info, PropertyAccessInfo);
        {
            rt::local!(t_2, ZoneVector<PropertyAccessInfo>);
            ZoneVector::<PropertyAccessInfo>::ctor_ZoneVector_PropertyAccessInfo_ref(t_2, &raw const access_infos);
            AccessInfoFactory::FinalizePropertyAccessInfosAsOne(
                access_info,
                access_info_factory,
                t_2,
                access_mode::kLoad,
            );
        }
        // TODO(v8:11457) Support dictionary mode prototypes here.
        if PropertyAccessInfo::IsInvalid(access_info) || PropertyAccessInfo::HasDictionaryHolder(access_info) {
            return MapInference::NoChange(inference);
        }
        // Only optimize when {resolution} definitely doesn't have a "then" property.
        if !PropertyAccessInfo::IsNotFound(access_info) {
            return MapInference::NoChange(inference);
        }
        if !MapInference::RelyOnMapsViaStability(inference, Self::dependencies(this)) {
            return MapInference::NoChange(inference);
        }
        CompilationDependencies::DependOnStablePrototypeChains(
            Self::dependencies(this),
            PropertyAccessInfo::lookup_start_object_maps(access_info),
            kStartAtPrototype,
            OptionalRef::<JSObjectRef>::new(),
        );
        // Simply fulfill the {promise} with the {resolution}.
        let value = Effect::op_assign(
            &raw mut effect,
            TFGraph::NewNode_Node_ptr_8bc6(
                Self::graph(this),
                JSOperatorBuilder::FulfillPromise(Self::javascript(this)),
                promise,
                resolution,
                context,
                effect,
                control,
            ),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }
}

pub unsafe fn ForPropertyCellValue(
    representation: MachineRepresentation,
    type_: Type,
    map: OptionalRef<MapRef>,
    name: NameRef,
) -> FieldAccess {
    let mut kind = kFullWriteBarrier;
    if representation == machine_representation::kTaggedSigned {
        kind = kNoWriteBarrier;
    } else if representation == machine_representation::kTaggedPointer {
        kind = kPointerWriteBarrier;
    }
    let r = MachineType::TypeForRepresentation(representation, true);
    rt::local!(access, FieldAccess);
    FieldAccess::ctor(
        access,
        kTaggedBase,
        offset_of!(PropertyCell, value_) as i32,
        MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const name)),
        map,
        type_,
        r,
        kind,
        c"PropertyCellValue".as_ptr(),
        ConstFieldInfo::None_(),
        false,
        kExternalPointerNullTag,
        kTrustedPointerNullTag,
        false,
        false,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
    );
    *access
}

impl JSNativeContextSpecialization {
    // TODO(neis): Try to merge this with ReduceNamedAccess by introducing a new
    // PropertyAccessInfo kind for global accesses and using the existing mechanism
    // for building loads/stores.
    // Note: The "receiver" parameter is only used for DCHECKS, but that's on
    // purpose. This way we can assert the super property access cases won't hit the
    // code which hasn't been modified to support super property access.
    pub unsafe fn ReduceGlobalAccess(
        this: *mut Self,
        node: *mut Node,
        lookup_start_object: *mut Node,
        receiver: *mut Node,
        mut value: *mut Node,
        name: NameRef,
        access_mode: AccessMode,
        key: *mut Node,
        property_cell: PropertyCellRef,
        mut effect: *mut Node,
    ) -> Reduction {
        if !PropertyCellRef::Cache(&raw const property_cell, Self::broker(this)) {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 55>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_PropertyCellRef_0(
                                                op_shl_i8_array_ref::<StdoutStream, 17>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"usable data for ".as_ptr() as *const [i8; 17],
                                                ),
                                                property_cell,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-native-context-specialization.cc".as_ptr()
                                            as *const [i8; 55],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                1018,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return Reducer::NoChange();
        }
        let property_cell_value = PropertyCellRef::value(&raw const property_cell, Self::broker(this));
        if ObjectRef::IsPropertyCellHole(&raw const property_cell_value) {
            // The property cell is no longer valid.
            return Reducer::NoChange();
        }
        let property_details = PropertyCellRef::property_details(&raw const property_cell);
        let property_cell_type = property_details.cell_type();
        let mut control = Control::new(NodeProperties::GetControlInput(node, 0));
        if effect.is_null() {
            effect = NodeProperties::GetEffectInput(node, 0);
        }
        // We have additional constraints for stores.
        if access_mode == access_mode::kStore {
            if property_details.IsReadOnly() {
                // Don't even bother trying to lower stores to read-only data properties.
                // TODO(neis): We could generate code that checks if the new value equals
                // the old one and then does nothing or deopts, respectively.
                return Reducer::NoChange();
            } else if property_cell_type == property_cell_type::kUndefined {
                return Reducer::NoChange();
            } else if property_cell_type == property_cell_type::kConstantType {
                // We rely on stability further below.
                if ObjectRef::IsHeapObject(&raw const property_cell_value)
                    && !MapRef::is_stable(&HeapObjectRef::map(
                        &ObjectRef::AsHeapObject(&raw const property_cell_value),
                        Self::broker(this),
                    ))
                {
                    return Reducer::NoChange();
                }
            }
        } else if access_mode == access_mode::kHas {
            // has checks cannot follow the fast-path used by loads when these
            // conditions hold.
            if (property_details.IsConfigurable() || !property_details.IsReadOnly())
                && property_details.cell_type() != property_cell_type::kConstant
                && property_details.cell_type() != property_cell_type::kUndefined
            {
                return Reducer::NoChange();
            }
        }
        // Ensure that {key} matches the specified {name} (if {key} is given).
        if !key.is_null() {
            effect = Self::BuildCheckEqualsName(this, name, key, effect, &raw mut control);
        }
        // If we have a {lookup_start_object} to validate, we do so by checking that
        // its map is the (target) global proxy's map. This guarantees that in fact
        // the lookup start object is the global proxy.
        // Note: we rely on the map constant below being the same as what is used in
        // NativeContextRef::GlobalIsDetached().
        if !lookup_start_object.is_null() {
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckMaps(
                    Self::simplified(this),
                    Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kNone),
                    ZoneCompactSet::<MapRef>::new_MapRef(HeapObjectRef::map(
                        &NativeContextRef::global_proxy_object(&Self::native_context(this), Self::broker(this))
                            .base
                            .base
                            .base,
                        Self::broker(this),
                    )),
                    &FeedbackSource::new(),
                ),
                lookup_start_object,
                effect,
                control,
            );
        }
        if access_mode == access_mode::kLoad || access_mode == access_mode::kHas {
            // Load from non-configurable, read-only data property on the global
            // object can be constant-folded, even without deoptimization support.
            if !property_details.IsConfigurable() && property_details.IsReadOnly() {
                value = if access_mode == access_mode::kHas {
                    JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr()
                } else {
                    JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), property_cell_value, Self::broker(this))
                };
            } else {
                // Record a code dependency on the cell if we can benefit from the
                // additional feedback, or the global property is configurable (i.e.
                // can be deleted or reconfigured to an accessor property).
                if property_details.cell_type() != property_cell_type::kMutable || property_details.IsConfigurable() {
                    CompilationDependencies::DependOnGlobalProperty(Self::dependencies(this), property_cell);
                }
                // Load from constant/undefined global property can be constant-folded.
                if property_details.cell_type() == property_cell_type::kConstant
                    || property_details.cell_type() == property_cell_type::kUndefined
                {
                    value = if access_mode == access_mode::kHas {
                        JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr()
                    } else {
                        JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), property_cell_value, Self::broker(this))
                    };
                } else {
                    // Load from constant type cell can benefit from type feedback.
                    let mut map = OptionalRef::<MapRef>::new();
                    let mut property_cell_value_type = Type::NonInternal();
                    let mut representation = machine_representation::kTagged;
                    if property_details.cell_type() == property_cell_type::kConstantType {
                        // Compute proper type based on the current value in the cell.
                        if ObjectRef::IsSmi(&raw const property_cell_value) {
                            property_cell_value_type = Type::SignedSmall();
                            representation = machine_representation::kTaggedSigned;
                        } else if ObjectRef::IsHeapNumber(&raw const property_cell_value) {
                            property_cell_value_type = Type::Number();
                            representation = machine_representation::kTaggedPointer;
                        } else {
                            let property_cell_value_map = HeapObjectRef::map(
                                &ObjectRef::AsHeapObject(&raw const property_cell_value),
                                Self::broker(this),
                            );
                            property_cell_value_type = Type::For(property_cell_value_map, Self::broker(this));
                            representation = machine_representation::kTaggedPointer;
                            // We can only use the property cell value map for map check
                            // elimination if it's stable, i.e. the HeapObject wasn't
                            // mutated without the cell state being updated.
                            if MapRef::is_stable(&raw const property_cell_value_map) {
                                CompilationDependencies::DependOnStableMap(
                                    Self::dependencies(this),
                                    property_cell_value_map,
                                );
                                map = OptionalRef::<MapRef>::new_MapRef(property_cell_value_map);
                            }
                        }
                    }
                    {
                        let mut t_3 = rt::room!(FieldAccess);
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                                t_3 = ForPropertyCellValue(representation, property_cell_value_type, map, name);
                                &raw const t_3
                            }),
                            JSGraph::ConstantNoHole_ObjectRef(
                                Self::jsgraph(this),
                                property_cell.base.base,
                                Self::broker(this),
                            ),
                            effect,
                            control,
                        );
                        value = effect;
                    }
                }
            }
        } else if access_mode == access_mode::kStore {
            match property_details.cell_type() {
                property_cell_type::kConstant => {
                    // Record a code dependency on the cell, and just deoptimize if the new
                    // value doesn't match the previous value stored inside the cell.
                    CompilationDependencies::DependOnGlobalProperty(Self::dependencies(this), property_cell);
                    let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                        value,
                        JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), property_cell_value, Self::broker(this)),
                    );
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckIf(
                            Self::simplified(this),
                            deoptimize_reason::kValueMismatch,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    );
                }
                property_cell_type::kConstantType => {
                    // Record a code dependency on the cell, and just deoptimize if the new
                    // value's type doesn't match the type of the previous value in the
                    // cell.
                    CompilationDependencies::DependOnGlobalProperty(Self::dependencies(this), property_cell);
                    let property_cell_value_type: Type;
                    let representation: MachineRepresentation;
                    if ObjectRef::IsHeapObject(&raw const property_cell_value) {
                        let property_cell_value_map = HeapObjectRef::map(
                            &ObjectRef::AsHeapObject(&raw const property_cell_value),
                            Self::broker(this),
                        );
                        CompilationDependencies::DependOnStableMap(Self::dependencies(this), property_cell_value_map);
                        // Check that the {value} is a HeapObject.
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckHeapObject(Self::simplified(this)),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        // Check {value} map against the {property_cell_value} map.
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckMaps(
                                Self::simplified(this),
                                Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kNone),
                                ZoneCompactSet::<MapRef>::new_MapRef(property_cell_value_map),
                                &FeedbackSource::new(),
                            ),
                            value,
                            effect,
                            control,
                        );
                        property_cell_value_type = Type::OtherInternal();
                        representation = machine_representation::kTaggedPointer;
                    } else {
                        // Check that the {value} is a Smi.
                        {
                            let mut t_4 = rt::room!(FeedbackSource);
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), {
                                    t_4 = FeedbackSource::new();
                                    &raw const t_4
                                }),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                        property_cell_value_type = Type::SignedSmall();
                        representation = machine_representation::kTaggedSigned;
                    }
                    effect = TFGraph::NewNode_Node_ptr_5eb4(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreField(
                            Self::simplified(this),
                            &ForPropertyCellValue(
                                representation,
                                property_cell_value_type,
                                OptionalRef::<MapRef>::new(),
                                name,
                            ),
                            true,
                        ),
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            property_cell.base.base,
                            Self::broker(this),
                        ),
                        value,
                        effect,
                        control,
                    );
                }
                property_cell_type::kMutable => {
                    // Record a code dependency on the cell, and just deoptimize if the
                    // property ever becomes read-only.
                    CompilationDependencies::DependOnGlobalProperty(Self::dependencies(this), property_cell);
                    effect = TFGraph::NewNode_Node_ptr_5eb4(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreField(
                            Self::simplified(this),
                            &ForPropertyCellValue(
                                machine_representation::kTagged,
                                Type::NonInternal(),
                                OptionalRef::<MapRef>::new(),
                                name,
                            ),
                            true,
                        ),
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            property_cell.base.base,
                            Self::broker(this),
                        ),
                        value,
                        effect,
                        control,
                    );
                }
                property_cell_type::kUndefined | property_cell_type::kInTransition => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        } else {
            return Reducer::NoChange();
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect,
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceJSLoadGlobal(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadGlobalNode::new(node);
        let p = n.Parameters();
        if !(*LoadGlobalParameters::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        let processed =
            JSHeapBroker::GetFeedbackForGlobalAccess(Self::broker(this), &{ *LoadGlobalParameters::feedback(p) });
        if (*processed).IsInsufficient() {
            return Reducer::NoChange();
        }
        let feedback = ProcessedFeedback::AsGlobalAccess(processed);
        if GlobalAccessFeedback::IsScriptContextSlot(feedback) {
            let mut effect = n.base.effect();
            let mut control = n.base.control();
            let script_context_ref = GlobalAccessFeedback::script_context(feedback);
            let script_context = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                script_context_ref.base.base,
                Self::broker(this),
            );
            let value: *mut Node = if ScopeInfoRef::HasContextCells(&ContextRef::scope_info(
                &raw const script_context_ref,
                Self::broker(this),
            )) && !GlobalAccessFeedback::immutable(feedback)
            {
                // We collect feedback only for mutable context slots.
                Effect::op_assign(
                    &raw mut effect,
                    Control::op_assign(
                        &raw mut control,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            JSOperatorBuilder::LoadContext(
                                Self::javascript(this),
                                0,
                                GlobalAccessFeedback::slot_index(feedback) as usize,
                            ),
                            script_context,
                            effect,
                            control,
                        ),
                    ),
                )
            } else {
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        JSOperatorBuilder::LoadContextNoCell(
                            Self::javascript(this),
                            0,
                            GlobalAccessFeedback::slot_index(feedback) as usize,
                            GlobalAccessFeedback::immutable(feedback),
                        ),
                        script_context,
                        effect,
                        control,
                    ),
                )
            };
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
            );
            AdvancedReducer::Replace(value)
        } else if GlobalAccessFeedback::IsPropertyCell(feedback) {
            Self::ReduceGlobalAccess(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
                LoadGlobalParameters::name(p),
                access_mode::kLoad,
                std::ptr::null_mut::<Node>(),
                GlobalAccessFeedback::property_cell(feedback),
                std::ptr::null_mut::<Node>(),
            )
        } else {
            Reducer::NoChange()
        }
    }

    pub unsafe fn ReduceJSStoreGlobal(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSStoreGlobalNode::new(node);
        let p = n.Parameters();
        let value = n.value().to_Node_ptr();
        if !(*StoreGlobalParameters::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        let processed =
            JSHeapBroker::GetFeedbackForGlobalAccess(Self::broker(this), &{ *StoreGlobalParameters::feedback(p) });
        if (*processed).IsInsufficient() {
            return Reducer::NoChange();
        }
        let feedback = ProcessedFeedback::AsGlobalAccess(processed);
        if GlobalAccessFeedback::IsScriptContextSlot(feedback) {
            if GlobalAccessFeedback::immutable(feedback) {
                return Reducer::NoChange();
            }
            let mut effect = n.base.effect().base.to_Node_ptr();
            let mut control = n.base.control().base.to_Node_ptr();
            let frame_state = n.base.frame_state().base.base.to_Node_ptr();
            let script_context_ref = GlobalAccessFeedback::script_context(feedback);
            let script_context = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                script_context_ref.base.base,
                Self::broker(this),
            );
            if ScopeInfoRef::HasContextCells(&ContextRef::scope_info(&raw const script_context_ref, Self::broker(this)))
            {
                control = TFGraph::NewNode_Node_ptr_6ece(
                    Self::graph(this),
                    JSOperatorBuilder::StoreContext(
                        Self::javascript(this),
                        0,
                        GlobalAccessFeedback::slot_index(feedback) as usize,
                    ),
                    value,
                    script_context,
                    frame_state,
                    effect,
                    control,
                );
                effect = control;
            } else {
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    JSOperatorBuilder::StoreContextNoCell(
                        Self::javascript(this),
                        0,
                        GlobalAccessFeedback::slot_index(feedback) as usize,
                    ),
                    value,
                    script_context,
                    effect,
                    control,
                );
            }
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
            AdvancedReducer::Replace(value)
        } else if GlobalAccessFeedback::IsPropertyCell(feedback) {
            Self::ReduceGlobalAccess(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
                value,
                StoreGlobalParameters::name(p),
                access_mode::kStore,
                std::ptr::null_mut::<Node>(),
                GlobalAccessFeedback::property_cell(feedback),
                std::ptr::null_mut::<Node>(),
            )
        } else {
            Reducer::NoChange()
        }
    }

    pub unsafe fn ReduceMegaDOMPropertyAccess(
        this: *mut Self,
        node: *mut Node,
        mut value: *mut Node,
        feedback: *const MegaDOMPropertyAccessFeedback,
        source: *const FeedbackSource,
    ) -> Reduction {
        // TODO(mslekova): Add support and tests for kJSLoadNamedFromSuper.
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        let frame_state = NodeProperties::GetFrameStateInput(node);
        let lookup_start_object = NodeProperties::GetValueInput(node, 0);
        if !CompilationDependencies::DependOnMegaDOMProtector(Self::dependencies(this)) {
            return Reducer::NoChange();
        }
        let function_template_info = (*feedback).info();
        // TODO(mslekova): This could be a new InstanceTypeCheck operator
        // that gets lowered later on (e.g. during generic lowering).
        let receiver_map: *mut Node = {
            let mut t_1 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_1 = AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    );
                    &raw const t_1
                }),
                lookup_start_object,
                effect,
                control,
            );
            effect
        };
        let receiver_instance_type: *mut Node = {
            let mut t_2 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_2 = AccessBuilder::ForMapInstanceType();
                    &raw const t_2
                }),
                receiver_map,
                effect,
                control,
            );
            effect
        };
        if FunctionTemplateInfoRef::is_signature_undefined(&raw const function_template_info, Self::broker(this)) {
            // Signature is undefined, enough to check if the receiver is a JSApiObject.
            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                receiver_instance_type,
                JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::JS_API_OBJECT_TYPE as f64),
            );
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kWrongInstanceType,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
        } else {
            // Calling out to builtin to do signature check.
            let callable =
                Builtins::CallableFor(Self::isolate(this), builtin::CallFunctionTemplate_CheckCompatibleReceiver);
            let stack_arg_count = callable.descriptor().GetStackParameterCount().wrapping_add(1);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                stack_arg_count,
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            );
            let mut inputs: [*mut Node; 8] = [
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    function_template_info.base.base,
                    Self::broker(this),
                ),
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, stack_arg_count),
                lookup_start_object,
                JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    Self::native_context(this).base.base.base,
                    Self::broker(this),
                ),
                frame_state,
                effect,
                control,
            ];
            control = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
                8,
                &raw mut inputs as *const *mut Node,
                false,
            );
            effect = control;
            value = effect;
            return AdvancedReducer::Replace(value);
        }
        value = Self::InlineApiCall(
            this,
            lookup_start_object,
            frame_state,
            std::ptr::null_mut::<Node>(),
            &raw mut effect,
            &raw mut control,
            function_template_info,
            source,
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceNamedAccess(
        this: *mut Self,
        node: *mut Node,
        mut value: *mut Node,
        feedback: *const NamedAccessFeedback,
        access_mode: AccessMode,
        source: *const FeedbackSource,
        key: *mut Node,
    ) -> Reduction {
        let context = NodeProperties::GetContextInput(node);
        let frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let mut control = Control::new(NodeProperties::GetControlInput(node, 0));
        // receiver = the object we pass to the accessor (if any) as the "this" value.
        let mut receiver = NodeProperties::GetValueInput(node, 0);
        // lookup_start_object = the object where we start looking for the property.
        let mut lookup_start_object: *mut Node = if Node::opcode(node) == IrOpcode::kJSLoadNamedFromSuper {
            let n = JSLoadNamedFromSuperNode::new(node);
            // Lookup start object is the __proto__ of the home object.
            Effect::op_assign(
                &raw mut effect,
                Self::BuildLoadPrototypeFromObject(
                    this,
                    n.home_object().to_Node_ptr(),
                    effect.base.to_Node_ptr(),
                    control.base.to_Node_ptr(),
                ),
            )
        } else {
            receiver
        };
        // Either infer maps from the graph or use the feedback.
        let mut inferred_maps = ZoneVector::<MapRef>::new(Self::zone(this));
        if !Self::InferMaps(this, lookup_start_object, effect, &raw mut inferred_maps) {
            let range_1 = NamedAccessFeedback::maps(feedback);
            for map in rt::values(ZoneVector::<MapRef>::begin_const(range_1), ZoneVector::<MapRef>::end_const(range_1))
            {
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut inferred_maps, &raw const map);
            }
        }
        Self::RemoveImpossibleMaps(this, lookup_start_object, &raw mut inferred_maps);
        // Check if we have an access o.x or o.x=v where o is the target native
        // contexts' global proxy, and turn that into a direct access to the
        // corresponding global object instead.
        if ZoneVector::<MapRef>::size(&raw const inferred_maps) == 1 {
            let lookup_start_object_map = *ZoneVector::<MapRef>::op_index(&raw mut inferred_maps, 0);
            if ObjectRef::equals(
                &raw const lookup_start_object_map.base.base,
                HeapObjectRef::map(
                    &NativeContextRef::global_proxy_object(&Self::native_context(this), Self::broker(this))
                        .base
                        .base
                        .base,
                    Self::broker(this),
                )
                .base
                .base,
            ) {
                if !NativeContextRef::GlobalIsDetached(&Self::native_context(this), Self::broker(this)) {
                    let cell = JSGlobalObjectRef::GetPropertyCell(
                        &NativeContextRef::global_object(&Self::native_context(this), Self::broker(this)),
                        Self::broker(this),
                        NamedAccessFeedback::name(feedback),
                        access_mode,
                    );
                    if !cell.has_value() {
                        return Reducer::NoChange();
                    }
                    // Note: The map check generated by ReduceGlobalAccesses ensures that we
                    // will deopt when/if GlobalIsDetached becomes true.
                    return Self::ReduceGlobalAccess(
                        this,
                        node,
                        lookup_start_object,
                        receiver,
                        value,
                        NamedAccessFeedback::name(feedback),
                        access_mode,
                        key,
                        cell.compiler_op_deref_const_f6064(),
                        effect.base.to_Node_ptr(),
                    );
                }
            }
        }
        let mut access_infos = ZoneVector::<PropertyAccessInfo>::new(Self::zone(this));
        {
            let mut access_infos_for_feedback = ZoneVector::<PropertyAccessInfo>::new(Self::zone(this));
            for map in rt::values(
                ZoneVector::<MapRef>::begin(&raw mut inferred_maps),
                ZoneVector::<MapRef>::end(&raw mut inferred_maps),
            ) {
                if MapRef::is_deprecated(&raw const map) {
                    continue;
                }
                let mut handler = OptionalRef::<ObjectRef>::new();
                let range_3 = zip_1200(NamedAccessFeedback::maps(feedback), NamedAccessFeedback::handlers(feedback));
                let mut begin_3 =
                    iterator_range::<TupleIterator_const_MapRef_ptr_33e1>::base_begin_const_1eae7(&raw const range_3);
                let end_3 =
                    iterator_range::<TupleIterator_const_MapRef_ptr_33e1>::base_end_const_5cd47(&raw const range_3);
                while TupleIterator_const_MapRef_ptr_33e1::op_ne_bc55(&raw const begin_3, &raw const end_3) {
                    let parts = TupleIterator_const_MapRef_ptr_33e1::base_op_deref_const_d3b7e(&raw const begin_3);
                    let m = get_0_MapRef_ref_6c16(&raw const parts);
                    let h = get_1_MapRef_ref_f2fc(&raw const parts);
                    if ObjectRef::equals(&raw const (*m).base.base, map.base.base) {
                        handler = *h;
                        break;
                    }
                    TupleIterator_const_MapRef_ptr_33e1::base_op_inc_4a4e6(&raw mut begin_3);
                }
                rt::local!(access_info, PropertyAccessInfo);
                JSHeapBroker::GetPropertyAccessInfo(
                    access_info,
                    Self::broker(this),
                    map,
                    NamedAccessFeedback::name(feedback),
                    access_mode,
                    handler,
                );
                ZoneVector::<PropertyAccessInfo>::internal_push_back_PropertyAccessInfo_ref_4b8a3(
                    &raw mut access_infos_for_feedback,
                    access_info,
                );
            }
            rt::local!(access_info_factory, AccessInfoFactory);
            AccessInfoFactory::ctor(access_info_factory, Self::broker(this), TFGraph::zone(Self::graph(this)));
            if {
                rt::local!(t_1, ZoneVector<PropertyAccessInfo>);
                ZoneVector::<PropertyAccessInfo>::ctor_ZoneVector_PropertyAccessInfo_ref(
                    t_1,
                    &raw const access_infos_for_feedback,
                );
                !AccessInfoFactory::FinalizePropertyAccessInfos(
                    access_info_factory,
                    t_1,
                    access_mode,
                    &raw mut access_infos,
                )
            } {
                return Reducer::NoChange();
            }
        }
        // Ensure that {key} matches the specified name (if {key} is given).
        if !key.is_null() {
            Effect::op_assign(
                &raw mut effect,
                Self::BuildCheckEqualsName(
                    this,
                    NamedAccessFeedback::name(feedback),
                    key,
                    effect.base.to_Node_ptr(),
                    &raw mut control,
                ),
            );
        }
        // Collect call nodes to rewire exception edges.
        let mut if_exception_nodes = ZoneVector::<*mut Node>::new(Self::zone(this));
        let mut if_exceptions: *mut ZoneVector<*mut Node> = std::ptr::null_mut::<ZoneVector<*mut Node>>();
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut if_exception) {
            if_exceptions = &raw mut if_exception_nodes;
        }
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        // Check for the monomorphic cases.
        if ZoneVector::<PropertyAccessInfo>::size(&raw const access_infos) == 1 {
            let access_info =
                ZoneVector::<PropertyAccessInfo>::front(&raw mut access_infos) as *const PropertyAccessInfo;
            if receiver != lookup_start_object {
                PropertyAccessBuilder::BuildCheckMaps(
                    &raw mut access_builder,
                    lookup_start_object,
                    &raw mut effect,
                    control,
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                    NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                );
                if HasOnlyStringWrapperMaps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use StringWrapperLength, we need a TypeGuard
                    // when all input maps are StringWrapper maps.
                    lookup_start_object = Effect::op_assign(
                        &raw mut effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::StringWrapper()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                } else if HasOnlyNonResizableTypedArrayMaps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use TypedArrayLength, we need a TypeGuard
                    // when all input maps are TypedArray maps. We need this only when
                    // all maps are non-RAB/GSAB maps, since TypedArrayLength only handles
                    // non-RAB/GSAB maps.
                    lookup_start_object = Effect::op_assign(
                        &raw mut effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::TypedArray()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                }
            } else if !PropertyAccessBuilder::TryBuildStringCheck(
                &raw mut access_builder,
                Self::broker(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                &raw mut receiver,
                &raw mut effect,
                control,
            ) && !PropertyAccessBuilder::TryBuildNumberCheck(
                &raw mut access_builder,
                Self::broker(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                &raw mut receiver,
                &raw mut effect,
                control,
            ) {
                if HasNumberMaps(Self::broker(this), PropertyAccessInfo::lookup_start_object_maps(access_info)) {
                    // We need to also let Smi {receiver}s through in this case, so
                    // we construct a diamond, guarded by the Sminess of the {receiver}
                    // and if {receiver} is not a Smi just emit a sequence of map checks.
                    let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
                        receiver,
                    );
                    let branch = TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        check,
                        control,
                    );
                    let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfTrue(Self::common(this)),
                        branch,
                    );
                    let etrue = effect.base.to_Node_ptr();
                    let if_false = Control::new(TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfFalse(Self::common(this)),
                        branch,
                    ));
                    let mut efalse = effect;
                    PropertyAccessBuilder::BuildCheckMaps(
                        &raw mut access_builder,
                        receiver,
                        &raw mut efalse,
                        if_false,
                        PropertyAccessInfo::lookup_start_object_maps(access_info),
                        NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                    );
                    Control::op_assign(
                        &raw mut control,
                        TFGraph::NewNode_Node_ptr_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::Merge(Self::common(this), 2),
                            if_true,
                            if_false,
                        ),
                    );
                    Effect::op_assign(
                        &raw mut effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                            etrue,
                            efalse,
                            control,
                        ),
                    );
                } else {
                    PropertyAccessBuilder::BuildCheckMaps(
                        &raw mut access_builder,
                        receiver,
                        &raw mut effect,
                        control,
                        PropertyAccessInfo::lookup_start_object_maps(access_info),
                        NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                    );
                }
                if HasOnlyStringWrapperMaps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use StringWrapperLength, we need a TypeGuard
                    // when all input maps are StringWrapper maps. Note that, alternatively,
                    // we could have a CheckStringWrapper, but it makes things simpler to
                    // just rely on CheckMaps. This is slightly suboptimal in case the code
                    // contains multiple string wrappers with different properties, but this
                    // should be a rare case.
                    receiver = Effect::op_assign(
                        &raw mut effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::StringWrapper()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                    lookup_start_object = receiver;
                } else if HasOnlyNonResizableTypedArrayMaps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use TypedArrayLength, we need a TypeGuard
                    // when all input maps are TypedArray maps. We need this only when
                    // all maps are non-RAB/GSAB maps, since TypedArrayLength only handles
                    // non-RAB/GSAB maps.
                    receiver = Effect::op_assign(
                        &raw mut effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::TypedArray()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                    lookup_start_object = receiver;
                }
            } else {
                // At least one of TryBuildStringCheck & TryBuildNumberCheck succeeded
                // and updated the receiver. Update lookup_start_object to match (they
                // should be the same).
                lookup_start_object = receiver;
            }
            // Extract feedback vector node.
            // Generate the actual property access.
            let mut continuation = Self::BuildPropertyAccess(
                this,
                lookup_start_object,
                receiver,
                value,
                context,
                frame_state.base.base.to_Node_ptr(),
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
                NamedAccessFeedback::name(feedback),
                if_exceptions,
                access_info,
                access_mode,
                source,
            );
            if !__Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_to_bool_const_7821f(
                &raw const continuation,
            ) {
                // At this point we maybe have added nodes into the graph (e.g. via
                // NewNode or BuildCheckMaps) in some cases but we haven't connected them
                // to End since we haven't called ReplaceWithValue. Since they are nodes
                // which are not connected with End, they will be removed by graph
                // trimming.
                return Reducer::NoChange();
            }
            value = JSNativeContextSpecialization_ValueEffectControl::value(__Cr_optional_15d95::<
                JSNativeContextSpecialization_ValueEffectControl,
            >::__Cr_op_arrow_35013(
                &raw mut continuation
            ));
            Effect::op_assign(
                &raw mut effect,
                JSNativeContextSpecialization_ValueEffectControl::effect(__Cr_optional_15d95::<
                    JSNativeContextSpecialization_ValueEffectControl,
                >::__Cr_op_arrow_35013(
                    &raw mut continuation
                )),
            );
            Control::op_assign(
                &raw mut control,
                JSNativeContextSpecialization_ValueEffectControl::control(__Cr_optional_15d95::<
                    JSNativeContextSpecialization_ValueEffectControl,
                >::__Cr_op_arrow_35013(
                    &raw mut continuation
                )),
            );
        } else {
            // The final states for every polymorphic branch. We join them with
            // Merge+Phi+EffectPhi at the bottom.
            let mut values = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut effects = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut controls = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut receiverissmi_control: *mut Node = std::ptr::null_mut::<Node>();
            let mut receiverissmi_effect = effect.base.to_Node_ptr();
            if receiver == lookup_start_object {
                // Check if {receiver} may be a number.
                let mut receiverissmi_possible = false;
                for access_info in rt::each(
                    ZoneVector::<PropertyAccessInfo>::begin(&raw mut access_infos),
                    ZoneVector::<PropertyAccessInfo>::end(&raw mut access_infos),
                ) {
                    if HasNumberMaps(Self::broker(this), PropertyAccessInfo::lookup_start_object_maps(access_info)) {
                        receiverissmi_possible = true;
                        break;
                    }
                }
                // Handle the case that {receiver} may be a number.
                if receiverissmi_possible {
                    let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
                        receiver,
                    );
                    let branch = TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        check,
                        control,
                    );
                    Control::op_assign(
                        &raw mut control,
                        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                            Self::graph(this),
                            CommonOperatorBuilder::IfFalse(Self::common(this)),
                            branch,
                        ),
                    );
                    receiverissmi_control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfTrue(Self::common(this)),
                        branch,
                    );
                    receiverissmi_effect = effect.base.to_Node_ptr();
                }
            }
            // Generate code for the various different property access patterns.
            let mut fallthrough_control = control.base.to_Node_ptr();
            let mut j: usize = 0;
            while j < ZoneVector::<PropertyAccessInfo>::size(&raw const access_infos) {
                let access_info =
                    ZoneVector::<PropertyAccessInfo>::op_index(&raw mut access_infos, j) as *const PropertyAccessInfo;
                let this_value = value;
                let mut this_lookup_start_object = lookup_start_object;
                let mut this_receiver = receiver;
                let mut this_effect = effect;
                let mut this_control = Control::new(fallthrough_control);
                // Perform map check on {lookup_start_object}.
                let lookup_start_object_maps = PropertyAccessInfo::lookup_start_object_maps(access_info);
                // Whether to insert a dedicated MapGuard node into the
                // effect to be able to learn from the control flow.
                let mut insert_map_guard = true;
                // Check maps for the {lookup_start_object}s.
                if j == ZoneVector::<PropertyAccessInfo>::size(&raw const access_infos).wrapping_sub(1) {
                    // Last map check on the fallthrough control path, do a
                    // conditional eager deoptimization exit here.
                    PropertyAccessBuilder::BuildCheckMaps(
                        &raw mut access_builder,
                        lookup_start_object,
                        &raw mut this_effect,
                        this_control,
                        lookup_start_object_maps,
                        NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                    );
                    fallthrough_control = std::ptr::null_mut::<Node>();
                    // Don't insert a MapGuard in this case, as the CheckMaps
                    // node already gives you all the information you need
                    // along the effect chain.
                    insert_map_guard = false;
                } else {
                    // Explicitly branch on the {lookup_start_object_maps}.
                    let maps = ZoneCompactSet::<MapRef>::new_const_MapRef_ptr_a2c6(
                        ZoneVector::<MapRef>::begin_const(lookup_start_object_maps),
                        ZoneVector::<MapRef>::end_const(lookup_start_object_maps),
                        TFGraph::zone(Self::graph(this)),
                    );
                    let check = Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CompareMaps(Self::simplified(this), maps),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    let branch = TFGraph::NewNode_Node_ptr_Control(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        check,
                        this_control,
                    );
                    fallthrough_control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfFalse(Self::common(this)),
                        branch,
                    );
                    Control::op_assign(
                        &raw mut this_control,
                        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                            Self::graph(this),
                            CommonOperatorBuilder::IfTrue(Self::common(this)),
                            branch,
                        ),
                    );
                }
                // The Number case requires special treatment to also deal with Smis.
                if HasNumberMaps(Self::broker(this), lookup_start_object_maps) {
                    Control::op_assign(
                        &raw mut this_control,
                        TFGraph::NewNode_Control_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Merge(Self::common(this), 2),
                            this_control,
                            receiverissmi_control,
                        ),
                    );
                    Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Effect_Node_ptr_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                            this_effect,
                            receiverissmi_effect,
                            this_control,
                        ),
                    );
                    receiverissmi_control = std::ptr::null_mut::<Node>();
                    receiverissmi_effect = std::ptr::null_mut::<Node>();
                    // The {lookup_start_object} can also be a Smi in this case, so
                    // a MapGuard doesn't make sense for this at all.
                    insert_map_guard = false;
                }
                // Introduce a MapGuard to learn from this on the effect chain.
                if insert_map_guard {
                    let maps = ZoneCompactSet::<MapRef>::new_const_MapRef_ptr_a2c6(
                        ZoneVector::<MapRef>::begin_const(lookup_start_object_maps),
                        ZoneVector::<MapRef>::end_const(lookup_start_object_maps),
                        TFGraph::zone(Self::graph(this)),
                    );
                    Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::MapGuard(Self::simplified(this), maps),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                }
                // If all {lookup_start_object_maps} are Strings we also need to rename
                // the {lookup_start_object} here to make sure that TurboFan knows that
                // along this path the {this_lookup_start_object} is a String. This is
                // because we want strict checking of types, for example for
                // StringLength operators.
                if HasOnlyStringMaps(Self::broker(this), lookup_start_object_maps) {
                    this_receiver = Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::String_()),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    this_lookup_start_object = this_receiver;
                } else if HasOnlyStringWrapperMaps(Self::broker(this), lookup_start_object_maps) {
                    let receiver_is_lookup_start = this_lookup_start_object == this_receiver;
                    this_lookup_start_object = Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::StringWrapper()),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    if receiver_is_lookup_start {
                        this_receiver = this_lookup_start_object;
                    }
                } else if HasOnlyNonResizableTypedArrayMaps(Self::broker(this), lookup_start_object_maps) {
                    let receiver_is_lookup_start = this_lookup_start_object == this_receiver;
                    this_lookup_start_object = Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::TypedArray()),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    if receiver_is_lookup_start {
                        this_receiver = this_lookup_start_object;
                    }
                }
                // Generate the actual property access.
                let mut continuation = Self::BuildPropertyAccess(
                    this,
                    this_lookup_start_object,
                    this_receiver,
                    this_value,
                    context,
                    frame_state.base.base.to_Node_ptr(),
                    this_effect.base.to_Node_ptr(),
                    this_control.base.to_Node_ptr(),
                    NamedAccessFeedback::name(feedback),
                    if_exceptions,
                    access_info,
                    access_mode,
                    source,
                );
                if !__Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_to_bool_const_7821f(
                    &raw const continuation,
                ) {
                    // At this point we maybe have added nodes into the graph (e.g. via
                    // NewNode or BuildCheckMaps) in some cases but we haven't connected
                    // them to End since we haven't called ReplaceWithValue. Since they are
                    // nodes which are not connected with End, they will be removed by graph
                    // trimming.
                    return Reducer::NoChange();
                }
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut values,
                    &mut JSNativeContextSpecialization_ValueEffectControl::value(__Cr_optional_15d95::<
                        JSNativeContextSpecialization_ValueEffectControl,
                    >::__Cr_op_arrow_35013(
                        &raw mut continuation
                    )),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut effects,
                    &mut JSNativeContextSpecialization_ValueEffectControl::effect(__Cr_optional_15d95::<
                        JSNativeContextSpecialization_ValueEffectControl,
                    >::__Cr_op_arrow_35013(
                        &raw mut continuation
                    )),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut controls,
                    &mut JSNativeContextSpecialization_ValueEffectControl::control(__Cr_optional_15d95::<
                        JSNativeContextSpecialization_ValueEffectControl,
                    >::__Cr_op_arrow_35013(
                        &raw mut continuation
                    )),
                );
                j = j.wrapping_add(1);
            }
            // Generate the final merge point for all (polymorphic) branches.
            let control_count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
            if control_count == 0 {
                value = Effect::op_assign(
                    &raw mut effect,
                    Control::op_assign(&raw mut control, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph)),
                );
            } else if control_count == 1 {
                value = *ZoneVector::<*mut Node>::front(&raw mut values);
                Effect::op_assign(&raw mut effect, *ZoneVector::<*mut Node>::front(&raw mut effects));
                Control::op_assign(&raw mut control, *ZoneVector::<*mut Node>::front(&raw mut controls));
            } else {
                Control::op_assign(
                    &raw mut control,
                    TFGraph::NewNode_i32(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), control_count),
                        control_count,
                        ZoneVector::<*mut Node>::front(&raw mut controls),
                        false,
                    ),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(&raw mut values, &mut control.base.to_Node_ptr());
                value = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, control_count),
                    control_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values),
                    false,
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(&raw mut effects, &mut control.base.to_Node_ptr());
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_i32(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), control_count),
                        control_count.wrapping_add(1),
                        ZoneVector::<*mut Node>::front(&raw mut effects),
                        false,
                    ),
                );
            }
        }
        // Properly rewire IfException edges if {node} is inside a try-block.
        if !ZoneVector::<*mut Node>::empty(&raw const if_exception_nodes) {
            let if_exception_count = ZoneVector::<*mut Node>::size(if_exceptions) as i32;
            let merge = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), if_exception_count),
                if_exception_count,
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(if_exceptions, &raw const merge);
            let ephi = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            let phi = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, if_exception, phi, ephi, merge);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceHomomorphicAccess(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        feedback: *const HomomorphicPropertyAccessFeedback,
        access_mode: AccessMode,
        key: *mut Node,
    ) -> Reduction {
        if access_mode != access_mode::kLoad {
            return Reducer::NoChange();
        }
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let mut lookup_start_object: *mut Node = if Node::opcode(node) == IrOpcode::kJSLoadNamedFromSuper {
            let n = JSLoadNamedFromSuperNode::new(node);
            effect = Self::BuildLoadPrototypeFromObject(this, n.home_object().to_Node_ptr(), effect, control);
            effect
        } else {
            NodeProperties::GetValueInput(node, 0)
        };
        let handler = HomomorphicPropertyAccessFeedback::handler(feedback);
        let is_inobject = BitField_bool_17_1::base_decode_u32_37bc9::<{ BitField_bool_17_1::base_kMask_11d7b }>(
            handler.value() as u32,
        );
        let is_double = BitField_bool_18_1::base_decode_u32_37bc9::<{ BitField_bool_18_1::base_kMask_2aca7 }>(
            handler.value() as u32,
        );
        let offset_in_words = BitField_u32_6_11::base_decode_u32_f0a0f::<
            { BitField_u32_6_11::base_kMask_e7015 },
            { base_kShift_1b599 },
        >(handler.value() as u32) as i32;
        let descriptor_index = BitField_u32_19_11::base_decode_u32_f0a0f::<
            { BitField_u32_19_11::base_kMask_987e2 },
            { base_kShift_55e82 },
        >(handler.value() as u32) as i32;
        if descriptor_index as u32 == LoadHandler::kArrayLengthFieldDescriptorIndex {
            // Emit Smi check
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckHeapObject(Self::simplified(this)),
                lookup_start_object,
                effect,
                control,
            );
            lookup_start_object = effect;
            // Emit instance type check for JS_ARRAY_TYPE
            let receiver_map: *mut Node = {
                let mut t_1 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_1 = AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        );
                        &raw const t_1
                    }),
                    lookup_start_object,
                    effect,
                    control,
                );
                effect
            };
            let receiver_instance_type: *mut Node = {
                let mut t_2 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_2 = AccessBuilder::ForMapInstanceType();
                        &raw const t_2
                    }),
                    receiver_map,
                    effect,
                    control,
                );
                effect
            };
            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                receiver_instance_type,
                JSGraph::ConstantNoHole(Self::jsgraph(this), instance_types::JS_ARRAY_TYPE as f64),
            );
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kWrongInstanceType,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
            // Load JSArray length
            let result_value: *mut Node = {
                let mut t_3 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_3 = AccessBuilder::ForJSArrayLength();
                        &raw const t_3
                    }),
                    lookup_start_object,
                    effect,
                    control,
                );
                effect
            };
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, result_value, effect, control);
            return AdvancedReducer::Replace(result_value);
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut WeakHomomorphicFixedArrayRef::length(
                &HomomorphicPropertyAccessFeedback::homomorphic_array(feedback),
            )),
            (*v8_flags.p()).homomorphic_ic_count.to_u32(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"feedback.homomorphic_array().length().value() == static_cast<uint32_t>(v8_flags.homomorphic_ic_count)"
        );
        let check = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckHomomorphic(
                Self::simplified(this),
                HomomorphicPropertyAccessFeedback::name(feedback),
                HomomorphicPropertyAccessFeedback::homomorphic_array(feedback),
                handler.value(),
                true,
                &FeedbackSource::new(),
            ),
            lookup_start_object,
            effect,
            control,
        );
        effect = check;
        let mut holder = lookup_start_object;
        if !is_inobject {
            {
                let mut t_4 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_4 = AccessBuilder::ForJSObjectPropertiesOrHash();
                        &raw const t_4
                    }),
                    holder,
                    effect,
                    control,
                );
                holder = effect;
            }
        }
        let mut field_access =
            AccessBuilder::ForJSObjectOffset(kTaggedSize.wrapping_mul(offset_in_words), kFullWriteBarrier);
        if is_double {
            // A mutable HeapNumber should be typed as Type::OtherInternal(). However,
            // with in-place field representation changes, this might no longer be a
            // HeapNumber (it could have been generalized to Tagged in-place and now
            // contain any JS value), and the type would then be Type::NonInternal(). We
            // therefore type as the union of the two, and a few lines down emit checks
            // that the value is actually a HeapNumber.
            //
            // TODO(leszeks): This only happens on a homomorphic cache hit, otherwise on
            // a cache miss we would have verified the representation in the descriptor
            // array. We could elide this check in cases where we already verified the
            // representation.
            field_access.type_ = Type::Union(Type::NonInternal(), Type::OtherInternal(), Self::zone(this));
        }
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &raw const field_access),
            holder,
            effect,
            control,
        );
        let mut result = effect;
        if is_double {
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckHeapObject(Self::simplified(this)),
                result,
                effect,
                control,
            );
            result = effect;
            let map: *mut Node = {
                let mut t_5 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_5 = AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        );
                        &raw const t_5
                    }),
                    result,
                    effect,
                    control,
                );
                effect
            };
            let is_heap_number = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Map>(
                Self::graph(this),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                map,
                JSGraph::HeapNumberMapConstant(Self::jsgraph(this)),
            );
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kNotAHeapNumber,
                    &FeedbackSource::new(),
                ),
                is_heap_number,
                effect,
                control,
            );
            {
                let mut t_6 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_6 = AccessBuilder::ForHeapNumberValue();
                        &raw const t_6
                    }),
                    result,
                    effect,
                    control,
                );
                result = effect;
            }
        }
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, result, effect, control);
        Reducer::Changed(result)
    }

    pub unsafe fn ReduceJSLoadNamed(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadNamedNode::new(node);
        let p = n.Parameters();
        let receiver = n.object().to_Node_ptr();
        let name = NamedAccess::name(p);
        // Check if we have a constant receiver.
        let m = HeapObjectMatcher::new(receiver);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let object = HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base;
            if ObjectRef::IsJSFunctionWithPrototype(&raw const object)
                && ObjectRef::equals(
                    &raw const name.base.base,
                    JSHeapBroker::prototype_string(Self::broker(this)).base.base.base.base,
                )
            {
                // Optimize "prototype" property of functions.
                let function = ObjectRef::AsJSFunction(&raw const object);
                if !JSFunctionRef::has_instance_prototype(&raw const function, Self::broker(this))
                    || JSFunctionRef::PrototypeRequiresRuntimeLookup(&raw const function, Self::broker(this))
                {
                    return Reducer::NoChange();
                }
                let prototype = CompilationDependencies::DependOnPrototypeProperty(Self::dependencies(this), function);
                let value = JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), prototype.base, Self::broker(this));
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(value);
            } else if ObjectRef::IsString(&raw const object)
                && ObjectRef::equals(
                    &raw const name.base.base,
                    JSHeapBroker::length_string(Self::broker(this)).base.base.base.base,
                )
            {
                // Constant-fold "length" property on constant strings.
                let value = JSGraph::ConstantNoHole(
                    Self::jsgraph(this),
                    StringRef::length(&ObjectRef::AsString(&raw const object)) as f64,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(value);
            }
        }
        if !(*NamedAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::new_NameRef(name),
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
            &{ *NamedAccess::feedback(p) },
            access_mode::kLoad,
        )
    }

    pub unsafe fn ReduceJSLoadNamedFromSuper(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadNamedFromSuperNode::new(node);
        let p = n.Parameters();
        let name = NamedAccess::name(p);
        if !(*NamedAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::new_NameRef(name),
            MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph),
            &{ *NamedAccess::feedback(p) },
            access_mode::kLoad,
        )
    }

    pub unsafe fn ReduceJSGetIterator(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSGetIteratorNode::new(node);
        let p = n.Parameters();
        let receiver = n.receiver();
        let context = n.base.context();
        let frame_state = n.base.frame_state();
        let mut effect = n.base.effect();
        let mut control = n.base.control();
        let mut iterator_exception_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut if_exception_merge: *mut Node = std::ptr::null_mut::<Node>();
        let mut if_exception_effect_phi: *mut Node = std::ptr::null_mut::<Node>();
        let mut if_exception_phi: *mut Node = std::ptr::null_mut::<Node>();
        let has_exception_node = NodeProperties::IsExceptionalCall(node, &raw mut iterator_exception_node);
        let mut exception_node_index: i32 = 0;
        if has_exception_node {
            let dead_node = MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph);
            if_exception_merge = TFGraph::NewNode_Node_ptr_6ece(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
            );
            if_exception_effect_phi = TFGraph::NewNode_Node_ptr_8d33(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                if_exception_merge,
            );
            if_exception_phi = TFGraph::NewNode_Node_ptr_8d33(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                if_exception_merge,
            );
            // Rewire the original exception node uses.
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                iterator_exception_node,
                if_exception_phi,
                if_exception_effect_phi,
                if_exception_merge,
            );
            Node::ReplaceInput(if_exception_merge, exception_node_index, iterator_exception_node);
            Node::ReplaceInput(if_exception_effect_phi, exception_node_index, iterator_exception_node);
            Node::ReplaceInput(if_exception_phi, exception_node_index, iterator_exception_node);
            exception_node_index = exception_node_index.wrapping_add(1);
        }
        // Load iterator property operator
        let iterator_symbol = JSHeapBroker::iterator_symbol(Self::broker(this)).base;
        let load_op = JSOperatorBuilder::LoadNamed(
            Self::javascript(this),
            iterator_symbol,
            GetIteratorParameters::loadFeedback(p),
        );
        // Lazy deopt of the load iterator property
        // TODO(v8:10047): Use TaggedIndexConstant here once deoptimizer supports it.
        let call_slot =
            JSGraph::SmiConstant(Self::jsgraph(this), (*GetIteratorParameters::callFeedback(p)).slot.ToInt());
        let call_feedback = JSGraph::HeapConstantNoHole(
            Self::jsgraph(this),
            Handle::<HeapObject>::new_T_172::<FeedbackVector>((*GetIteratorParameters::callFeedback(p)).vector),
        );
        let mut lazy_deopt_parameters: [*mut Node; 3] = [receiver.to_Node_ptr(), call_slot, call_feedback];
        let lazy_deopt_frame_state = CreateStubBuiltinContinuationFrameState(
            Self::jsgraph(this),
            builtin::GetIteratorWithFeedbackLazyDeoptContinuation,
            context.to_Node_ptr(),
            &raw mut lazy_deopt_parameters as *const *mut Node,
            size_of::<[i8; 3]>() as i32,
            frame_state.base.base.to_Node_ptr(),
            continuation_frame_state_mode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_Node_ptr();
        let load_property = TFGraph::NewNode_TNode_Object::<HeapObject>(
            Self::graph(this),
            load_op,
            receiver,
            n.feedback_vector(),
            context,
            lazy_deopt_frame_state,
            effect,
            control,
        );
        Effect::op_assign(&raw mut effect, load_property);
        Control::op_assign(&raw mut control, load_property);
        // Merge the exception path for LoadNamed.
        if has_exception_node {
            let if_exception = TFGraph::NewNode_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                effect,
                control,
            );
            Node::ReplaceInput(if_exception_merge, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_phi, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::IfSuccess(Self::common(this)),
                    control,
                ),
            );
        }
        let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Undefined>(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            load_property,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        let branch = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
            check,
            control,
        );
        let if_not_iterator = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch,
        );
        let mut effect_not_iterator = effect.base.to_Node_ptr();
        let mut control_not_iterator = if_not_iterator;
        control_not_iterator = TFGraph::NewNode_TNode_Object_7a96(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime_usize(
                Self::javascript(this),
                Runtime::kThrowIteratorError,
                1,
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            ),
            receiver,
            context,
            frame_state,
            effect_not_iterator,
            control_not_iterator,
        );
        effect_not_iterator = control_not_iterator;
        let call_runtime = effect_not_iterator;
        // Merge the exception path for CallRuntime.
        if has_exception_node {
            let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                effect_not_iterator,
                control_not_iterator,
            );
            Node::ReplaceInput(if_exception_merge, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_phi, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control_not_iterator = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                control_not_iterator,
            );
        }
        let throw_node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Throw(Self::common(this)),
            call_runtime,
            control_not_iterator,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            throw_node,
        );
        Control::op_assign(
            &raw mut control,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            ),
        );
        // Eager deopt of call iterator property
        let mut parameters: [*mut Node; 4] = [receiver.to_Node_ptr(), load_property, call_slot, call_feedback];
        let eager_deopt_frame_state = CreateStubBuiltinContinuationFrameState(
            Self::jsgraph(this),
            builtin::CallIteratorWithFeedback,
            context.to_Node_ptr(),
            &raw mut parameters as *const *mut Node,
            size_of::<[i8; 4]>() as i32,
            frame_state.base.base.to_Node_ptr(),
            continuation_frame_state_mode::EAGER,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_Node_ptr();
        let deopt_checkpoint = TFGraph::NewNode_Node_ptr_Effect_Control(
            Self::graph(this),
            CommonOperatorBuilder::Checkpoint(Self::common(this)),
            eager_deopt_frame_state,
            effect,
            control,
        );
        Effect::op_assign(&raw mut effect, deopt_checkpoint);
        // Call iterator property operator
        let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), GetIteratorParameters::callFeedback(p));
        let mode: SpeculationMode = if (*feedback).IsInsufficient() {
            speculation_mode::kDisallowSpeculation
        } else {
            CallFeedback::speculation_mode(ProcessedFeedback::AsCall(feedback))
        };
        let call_op = JSOperatorBuilder::Call(
            Self::javascript(this),
            JSCallOrConstructNode::ArityForArgc(0) as usize,
            &CallFrequency::new(),
            GetIteratorParameters::callFeedback(p),
            convert_receiver_mode::kNotNullOrUndefined,
            mode,
            call_feedback_relation::kTarget,
        );
        // Lazy deopt to check the call result is JSReceiver.
        let call_lazy_deopt_frame_state = CreateStubBuiltinContinuationFrameState(
            Self::jsgraph(this),
            builtin::CallIteratorWithFeedbackLazyDeoptContinuation,
            context.to_Node_ptr(),
            std::ptr::null::<*mut Node>(),
            0,
            frame_state.base.base.to_Node_ptr(),
            continuation_frame_state_mode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_Node_ptr();
        let call_property = Effect::op_assign(
            &raw mut effect,
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_Node_ptr_fbff(
                    Self::graph(this),
                    call_op,
                    load_property,
                    receiver,
                    n.feedback_vector(),
                    context,
                    call_lazy_deopt_frame_state,
                    effect,
                    control,
                ),
            ),
        );
        // Merge the exception path for Call.
        if has_exception_node {
            let if_exception = TFGraph::NewNode_Effect_Control(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                effect,
                control,
            );
            Node::ReplaceInput(if_exception_merge, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_phi, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            Control::op_assign(
                &raw mut control,
                TFGraph::NewNode_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::IfSuccess(Self::common(this)),
                    control,
                ),
            );
        }
        // If the result is not JSReceiver, throw invalid iterator exception.
        let is_receiver = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
            call_property,
        );
        let branch_node = TFGraph::NewNode_Node_ptr_Control(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
            is_receiver,
            control,
        );
        let if_not_receiver = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch_node,
        );
        let mut effect_not_receiver = effect.base.to_Node_ptr();
        let mut control_not_receiver = if_not_receiver;
        control_not_receiver = TFGraph::NewNode_TNode_Object_7d7d(
            Self::graph(this),
            JSOperatorBuilder::CallRuntime_usize(
                Self::javascript(this),
                Runtime::kThrowSymbolIteratorInvalid,
                0,
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            ),
            context,
            frame_state,
            effect_not_receiver,
            control_not_receiver,
        );
        effect_not_receiver = control_not_receiver;
        let call_runtime = effect_not_receiver;
        // Merge the exception path for CallRuntime.
        if has_exception_node {
            let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                effect_not_receiver,
                control_not_receiver,
            );
            Node::ReplaceInput(if_exception_merge, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_phi, exception_node_index, if_exception);
            Node::ReplaceInput(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control_not_receiver = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                control_not_receiver,
            );
        }
        let throw_node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Throw(Self::common(this)),
            call_runtime,
            control_not_receiver,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            throw_node,
        );
        let if_receiver = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch_node,
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            call_property,
            effect.base.to_Node_ptr(),
            if_receiver,
        );
        AdvancedReducer::Replace(if_receiver)
    }

    pub unsafe fn ReduceJSSetNamedProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSSetNamedPropertyNode::new(node);
        let p = n.Parameters();
        if !(*NamedAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::new_NameRef(NamedAccess::name(p)),
            n.value().to_Node_ptr(),
            &{ *NamedAccess::feedback(p) },
            access_mode::kStore,
        )
    }

    pub unsafe fn ReduceJSDefineNamedOwnProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSDefineNamedOwnPropertyNode::new(node);
        let p = n.Parameters();
        if !(*DefineNamedOwnPropertyParameters::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::new_NameRef(DefineNamedOwnPropertyParameters::name(p)),
            n.value().to_Node_ptr(),
            &{ *DefineNamedOwnPropertyParameters::feedback(p) },
            if DefineNamedOwnPropertyParameters::in_literal(p) {
                access_mode::kStoreInLiteral
            } else {
                access_mode::kDefine
            },
        )
    }

    pub unsafe fn ReduceElementAccessOnString(
        this: *mut Self,
        node: *mut Node,
        index: *mut Node,
        mut value: *mut Node,
        keyed_mode: *const KeyedAccessMode,
    ) -> Reduction {
        let mut receiver = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        // Strings are immutable in JavaScript.
        if KeyedAccessMode::access_mode(keyed_mode) == access_mode::kStore {
            return Reducer::NoChange();
        }
        // `in` cannot be used on strings.
        if KeyedAccessMode::access_mode(keyed_mode) == access_mode::kHas {
            return Reducer::NoChange();
        }
        // Ensure that the {receiver} is actually a String.
        {
            let mut t_1 = rt::room!(FeedbackSource);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckString(Self::simplified(this), {
                    t_1 = FeedbackSource::new();
                    &raw const t_1
                }),
                receiver,
                effect,
                control,
            );
            receiver = effect;
        }
        // Determine the {receiver} length.
        let length = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
            receiver,
        );
        // Load the single character string from {receiver} or yield undefined
        // if the {index} is out of bounds (depending on the {load_mode}).
        value = Self::BuildIndexedStringLoad(
            this,
            receiver,
            index,
            length,
            &raw mut effect,
            &raw mut control,
            KeyedAccessMode::load_mode(keyed_mode),
        );
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }
}

pub unsafe fn GetTypedArrayConstant(broker: *mut JSHeapBroker, receiver: *mut Node) -> OptionalRef<JSTypedArrayRef> {
    let m = HeapObjectMatcher::new(receiver);
    if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
        return OptionalRef::<JSTypedArrayRef>::new_nullopt_t(nullopt);
    }
    let object = HeapObjectMatcher::Ref(&raw const m, broker).base;
    if !ObjectRef::IsJSTypedArray(&raw const object) {
        return OptionalRef::<JSTypedArrayRef>::new_nullopt_t(nullopt);
    }
    let typed_array = ObjectRef::AsJSTypedArray(&raw const object);
    if JSTypedArrayRef::is_on_heap(&raw const typed_array) {
        return OptionalRef::<JSTypedArrayRef>::new_nullopt_t(nullopt);
    }
    OptionalRef::<JSTypedArrayRef>::new_JSTypedArrayRef(typed_array)
}

impl JSNativeContextSpecialization {
    pub unsafe fn RemoveImpossibleMaps(this: *const Self, object: *mut Node, maps: *mut ZoneVector<MapRef>) {
        let root_map = Self::InferRootMap(this, object);
        if root_map.has_value()
            && !MapRef::is_abandoned_prototype_map(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                &mut root_map.compiler_op_arrow_const_e229c(),
            ))
        {
            ZoneVector::<MapRef>::erase_T(
                maps,
                remove_if_MapRef_ptr_Lambda(
                    ZoneVector::<MapRef>::begin(maps),
                    ZoneVector::<MapRef>::end(maps),
                    JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda { root_map, this_: this },
                ),
                ZoneVector::<MapRef>::end(maps),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda {
    pub root_map: OptionalRef<MapRef>,
    pub this_: *const JSNativeContextSpecialization,
}

impl JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        MapRef::is_abandoned_prototype_map(&raw const map)
            || !ObjectRef::equals(
                &MapRef::FindRootMap(&raw const map, JSNativeContextSpecialization::broker((*this).this_)).base.base,
                (*this).root_map.compiler_op_deref_const_071cb().base.base,
            )
    }
}

impl JSNativeContextSpecialization {
    // Possibly refine the feedback using inferred map information from the graph.
    pub unsafe fn TryRefineElementAccessFeedback(
        this: *const Self,
        feedback: *const ElementAccessFeedback,
        receiver: *mut Node,
        effect: Effect,
    ) -> *const ElementAccessFeedback {
        let access_mode = KeyedAccessMode::access_mode(&ElementAccessFeedback::keyed_mode(feedback));
        let use_inference = access_mode == access_mode::kLoad || access_mode == access_mode::kHas;
        if !use_inference {
            return feedback;
        }
        let mut inferred_maps = ZoneVector::<MapRef>::new(Self::zone(this));
        if !Self::InferMaps(this, receiver, effect, &raw mut inferred_maps) {
            return feedback;
        }
        Self::RemoveImpossibleMaps(this, receiver, &raw mut inferred_maps);
        // TODO(neis): After Refine, the resulting feedback can still contain
        // impossible maps when a target is kept only because more than one of its
        // sources was inferred. Think of a way to completely rule out impossible
        // maps.
        ElementAccessFeedback::Refine_ZoneVector_MapRef_ref(feedback, Self::broker(this), &raw const inferred_maps)
    }

    pub unsafe fn ReduceElementAccess(
        this: *mut Self,
        node: *mut Node,
        index: *mut Node,
        mut value: *mut Node,
        feedback: *const ElementAccessFeedback,
    ) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 0);
        let mut effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        let mut control = Control::new(NodeProperties::GetControlInput(node, 0));
        let context = NodeProperties::GetContextInput(node);
        let frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        // TODO(neis): It's odd that we do optimizations below that don't really care
        // about the feedback, but we don't do them when the feedback is megamorphic.
        if ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(feedback)) {
            return Reducer::NoChange();
        }
        let refined_feedback = Self::TryRefineElementAccessFeedback(this, feedback, receiver, effect);
        let mut language_mode = language_mode::kSloppy;
        // Only stores (via Proxy) care about strict mode.
        if Node::opcode(node) == IrOpcode::kJSSetKeyedProperty {
            language_mode = PropertyAccess::language_mode(JSSetKeyedPropertyNode::new(node).Parameters());
        }
        let access_mode = KeyedAccessMode::access_mode(&ElementAccessFeedback::keyed_mode(refined_feedback));
        if (access_mode == access_mode::kLoad || access_mode == access_mode::kHas)
            && Node::opcode(receiver) == IrOpcode::kHeapConstant
        {
            let reduction = Self::ReduceElementLoadFromHeapConstant(
                this,
                node,
                index,
                access_mode,
                KeyedAccessMode::load_mode(&ElementAccessFeedback::keyed_mode(refined_feedback)),
            );
            if reduction.Changed() {
                return reduction;
            }
        }
        if !ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(refined_feedback))
            && ElementAccessFeedback::HasOnlyStringMaps(refined_feedback, Self::broker(this))
        {
            return Self::ReduceElementAccessOnString(
                this,
                node,
                index,
                value,
                &ElementAccessFeedback::keyed_mode(refined_feedback),
            );
        }
        rt::local!(access_info_factory, AccessInfoFactory);
        AccessInfoFactory::ctor(access_info_factory, Self::broker(this), TFGraph::zone(Self::graph(this)));
        let mut access_infos = ZoneVector::<ElementAccessInfo>::new(Self::zone(this));
        if !AccessInfoFactory::ComputeElementAccessInfos(access_info_factory, refined_feedback, &raw mut access_infos)
            || ZoneVector::<ElementAccessInfo>::empty(&raw const access_infos)
        {
            return Reducer::NoChange();
        }
        // Do not optimize AccessMode::kDefine for typed arrays.
        if access_mode == access_mode::kDefine {
            for access_info in rt::each(
                ZoneVector::<ElementAccessInfo>::begin(&raw mut access_infos),
                ZoneVector::<ElementAccessInfo>::end(&raw mut access_infos),
            ) {
                if IsTypedArrayOrRabGsabTypedArrayElementsKind(ElementAccessInfo::elements_kind(access_info)) {
                    return Reducer::NoChange();
                }
            }
        }
        // For holey stores or growing stores, we need to check that the prototype
        // chain contains no setters for elements, and we need to guard those checks
        // via code dependencies on the relevant prototype maps.
        if access_mode == access_mode::kStore {
            // TODO(turbofan): We could have a fast path here, that checks for the
            // common case of Array or Object prototype only and therefore avoids
            // the zone allocation of this vector.
            let mut prototype_maps = ZoneVector::<MapRef>::new(Self::zone(this));
            for access_info in rt::each(
                ZoneVector::<ElementAccessInfo>::begin(&raw mut access_infos),
                ZoneVector::<ElementAccessInfo>::end(&raw mut access_infos),
            ) {
                let range_3 = ElementAccessInfo::lookup_start_object_maps(access_info);
                for mut receiver_map in
                    rt::values(ZoneVector::<MapRef>::begin_const(range_3), ZoneVector::<MapRef>::end_const(range_3))
                {
                    // If the {receiver_map} has a prototype and its elements backing
                    // store is either holey, or we have a potentially growing store,
                    // then we need to check that all prototypes have stable maps with
                    // no element accessors and no throwing behavior for elements (and we
                    // need to guard against changes to that below).
                    if (IsHoleyOrDictionaryElementsKind(MapRef::elements_kind(&raw const receiver_map))
                        || StoreModeCanGrow(KeyedAccessMode::store_mode(&ElementAccessFeedback::keyed_mode(feedback))))
                        && !ElementAccessInfo::is_proxy_on_prototype(access_info)
                        && !MapRef::PrototypesElementsDoNotHaveAccessorsOrThrow(
                            &raw mut receiver_map,
                            Self::broker(this),
                            &raw mut prototype_maps,
                        )
                    {
                        return Reducer::NoChange();
                    }
                }
            }
            for prototype_map in rt::values(
                ZoneVector::<MapRef>::begin(&raw mut prototype_maps),
                ZoneVector::<MapRef>::end(&raw mut prototype_maps),
            ) {
                CompilationDependencies::DependOnStableMap(Self::dependencies(this), prototype_map);
            }
        } else if access_mode == access_mode::kHas {
            // If we have any fast arrays, we need to check and depend on
            // NoElementsProtector.
            for access_info in rt::each(
                ZoneVector::<ElementAccessInfo>::begin(&raw mut access_infos),
                ZoneVector::<ElementAccessInfo>::end(&raw mut access_infos),
            ) {
                if IsFastElementsKind(ElementAccessInfo::elements_kind(access_info)) {
                    if !CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this)) {
                        return Reducer::NoChange();
                    }
                    break;
                }
            }
        }
        // Collect call nodes to rewire exception edges.
        let mut if_exception_nodes = ZoneVector::<*mut Node>::new(Self::zone(this));
        let mut if_exceptions: *mut ZoneVector<*mut Node> = std::ptr::null_mut::<ZoneVector<*mut Node>>();
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut if_exception) {
            if_exceptions = &raw mut if_exception_nodes;
        }
        // Check for the monomorphic case.
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        if ZoneVector::<ElementAccessInfo>::size(&raw const access_infos) == 1 {
            let access_info = ZoneVector::<ElementAccessInfo>::front(&raw mut access_infos) as *const ElementAccessInfo;
            if !ZoneVector::<MapRef>::empty(ElementAccessInfo::transition_sources(access_info)) {
                // Perform possible elements kind transitions.
                let transition_target =
                    *ZoneVector::<MapRef>::front_const(ElementAccessInfo::lookup_start_object_maps(access_info));
                let sources = ZoneCompactSet::<MapRef>::new_const_MapRef_ptr_a2c6(
                    ZoneVector::<MapRef>::begin_const(ElementAccessInfo::transition_sources(access_info)),
                    ZoneVector::<MapRef>::end_const(ElementAccessInfo::transition_sources(access_info)),
                    TFGraph::zone(Self::graph(this)),
                );
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_Node_ptr_Effect_Control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::TransitionElementsKindOrCheckMap(
                            Self::simplified(this),
                            ElementsTransitionWithMultipleSources::new(
                                sources,
                                transition_target,
                                FeedbackSource::new(),
                            ),
                        ),
                        receiver,
                        effect,
                        control,
                    ),
                );
            } else {
                // Perform map check on the {receiver}.
                PropertyAccessBuilder::BuildCheckMaps(
                    &raw mut access_builder,
                    receiver,
                    &raw mut effect,
                    control,
                    ElementAccessInfo::lookup_start_object_maps(access_info),
                    false,
                );
            }
            // Access the actual element.
            let continuation = Self::BuildElementAccess(
                this,
                receiver,
                index,
                value,
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
                context,
                access_info,
                language_mode,
                &ElementAccessFeedback::keyed_mode(feedback),
                if_exceptions,
                frame_state.base.base.to_Node_ptr(),
            );
            value = JSNativeContextSpecialization_ValueEffectControl::value(&raw const continuation);
            Effect::op_assign(
                &raw mut effect,
                JSNativeContextSpecialization_ValueEffectControl::effect(&raw const continuation),
            );
            Control::op_assign(
                &raw mut control,
                JSNativeContextSpecialization_ValueEffectControl::control(&raw const continuation),
            );
        } else {
            // The final states for every polymorphic branch. We join them with
            // Merge+Phi+EffectPhi at the bottom.
            let mut values = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut effects = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut controls = ZoneVector::<*mut Node>::new(Self::zone(this));
            // Generate code for the various different element access patterns.
            let mut fallthrough_control = control.base.to_Node_ptr();
            let mut j: usize = 0;
            while j < ZoneVector::<ElementAccessInfo>::size(&raw const access_infos) {
                let access_info =
                    ZoneVector::<ElementAccessInfo>::op_index(&raw mut access_infos, j) as *const ElementAccessInfo;
                let this_receiver = receiver;
                let this_value = value;
                let this_index = index;
                let mut this_effect = effect;
                let mut this_control = Control::new(fallthrough_control);
                // Perform possible elements kind transitions.
                let transition_target =
                    *ZoneVector::<MapRef>::front_const(ElementAccessInfo::lookup_start_object_maps(access_info));
                let range_6 = ElementAccessInfo::transition_sources(access_info);
                for transition_source in
                    rt::values(ZoneVector::<MapRef>::begin_const(range_6), ZoneVector::<MapRef>::end_const(range_6))
                {
                    Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::TransitionElementsKind(
                                Self::simplified(this),
                                ElementsTransition::new(
                                    if IsSimpleMapChangeTransition(
                                        MapRef::elements_kind(&raw const transition_source),
                                        MapRef::elements_kind(&raw const transition_target),
                                    ) {
                                        ElementsTransition::kFastTransition
                                    } else {
                                        ElementsTransition::kSlowTransition
                                    },
                                    transition_source,
                                    transition_target,
                                ),
                            ),
                            receiver,
                            this_effect,
                            this_control,
                        ),
                    );
                }
                // Perform map check(s) on {receiver}.
                let receiver_maps = ElementAccessInfo::lookup_start_object_maps(access_info);
                if j == ZoneVector::<ElementAccessInfo>::size(&raw const access_infos).wrapping_sub(1) {
                    // Last map check on the fallthrough control path, do a
                    // conditional eager deoptimization exit here.
                    PropertyAccessBuilder::BuildCheckMaps(
                        &raw mut access_builder,
                        receiver,
                        &raw mut this_effect,
                        this_control,
                        receiver_maps,
                        false,
                    );
                    fallthrough_control = std::ptr::null_mut::<Node>();
                } else {
                    // Explicitly branch on the {receiver_maps}.
                    let maps = ZoneCompactSet::<MapRef>::new_const_MapRef_ptr_a2c6(
                        ZoneVector::<MapRef>::begin_const(receiver_maps),
                        ZoneVector::<MapRef>::end_const(receiver_maps),
                        TFGraph::zone(Self::graph(this)),
                    );
                    let check = Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CompareMaps(Self::simplified(this), maps),
                            receiver,
                            this_effect,
                            fallthrough_control,
                        ),
                    );
                    let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        check,
                        fallthrough_control,
                    );
                    fallthrough_control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfFalse(Self::common(this)),
                        branch,
                    );
                    Control::op_assign(
                        &raw mut this_control,
                        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                            Self::graph(this),
                            CommonOperatorBuilder::IfTrue(Self::common(this)),
                            branch,
                        ),
                    );
                    // Introduce a MapGuard to learn from this on the effect chain.
                    Effect::op_assign(
                        &raw mut this_effect,
                        TFGraph::NewNode_Node_ptr_Effect_Control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::MapGuard(Self::simplified(this), maps),
                            receiver,
                            this_effect,
                            this_control,
                        ),
                    );
                }
                // Access the actual element.
                let continuation = Self::BuildElementAccess(
                    this,
                    this_receiver,
                    this_index,
                    this_value,
                    this_effect.base.to_Node_ptr(),
                    this_control.base.to_Node_ptr(),
                    context,
                    access_info,
                    language_mode,
                    &ElementAccessFeedback::keyed_mode(feedback),
                    if_exceptions,
                    frame_state.base.base.to_Node_ptr(),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut values,
                    &mut JSNativeContextSpecialization_ValueEffectControl::value(&raw const continuation),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut effects,
                    &mut JSNativeContextSpecialization_ValueEffectControl::effect(&raw const continuation),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    &raw mut controls,
                    &mut JSNativeContextSpecialization_ValueEffectControl::control(&raw const continuation),
                );
                j = j.wrapping_add(1);
            }
            // Generate the final merge point for all (polymorphic) branches.
            let control_count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
            if control_count == 0 {
                value = Effect::op_assign(
                    &raw mut effect,
                    Control::op_assign(&raw mut control, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph)),
                );
            } else if control_count == 1 {
                value = *ZoneVector::<*mut Node>::front(&raw mut values);
                Effect::op_assign(&raw mut effect, *ZoneVector::<*mut Node>::front(&raw mut effects));
                Control::op_assign(&raw mut control, *ZoneVector::<*mut Node>::front(&raw mut controls));
            } else {
                Control::op_assign(
                    &raw mut control,
                    TFGraph::NewNode_i32(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), control_count),
                        control_count,
                        ZoneVector::<*mut Node>::front(&raw mut controls),
                        false,
                    ),
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(&raw mut values, &mut control.base.to_Node_ptr());
                value = TFGraph::NewNode_i32(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, control_count),
                    control_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values),
                    false,
                );
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(&raw mut effects, &mut control.base.to_Node_ptr());
                Effect::op_assign(
                    &raw mut effect,
                    TFGraph::NewNode_i32(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), control_count),
                        control_count.wrapping_add(1),
                        ZoneVector::<*mut Node>::front(&raw mut effects),
                        false,
                    ),
                );
            }
        }
        // Properly rewire IfException edges if {node} is inside a try-block.
        if !ZoneVector::<*mut Node>::empty(&raw const if_exception_nodes) {
            let if_exception_count = ZoneVector::<*mut Node>::size(if_exceptions) as i32;
            let merge = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), if_exception_count),
                if_exception_count,
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(if_exceptions, &raw const merge);
            let ephi = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            let phi = TFGraph::NewNode_i32(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, if_exception, phi, ephi, merge);
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceElementLoadFromHeapConstant(
        this: *mut Self,
        node: *mut Node,
        key: *mut Node,
        access_mode: AccessMode,
        load_mode: KeyedAccessLoadMode,
    ) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let mut control = NodeProperties::GetControlInput(node, 0);
        let mreceiver = HeapObjectMatcher::new(receiver);
        let receiver_ref = HeapObjectMatcher::Ref(&raw const mreceiver, Self::broker(this));
        if ObjectRef::IsNull(&raw const receiver_ref.base)
            || ObjectRef::IsUndefined(&raw const receiver_ref.base)
            || (ObjectRef::IsString(&raw const receiver_ref.base) && access_mode == access_mode::kHas)
        {
            return Reducer::NoChange();
        }
        // Check whether we're accessing a known element on the {receiver} and can
        // constant-fold the load.
        let mkey = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(key);
        if FloatMatcher::<f64, 23>::IsInteger(&raw const mkey)
            && FloatMatcher::<f64, 23>::IsInRange(&raw const mkey, &0.0, &(JSObject::kMaxElementIndex as f64))
        {
            let index: u32 =
                rt::f64_to_u32(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const mkey.base));
            let mut element = OptionalRef::<ObjectRef>::new();
            if ObjectRef::IsJSObject(&raw const receiver_ref.base) {
                let jsobject_ref = ObjectRef::AsJSObject(&raw const receiver_ref.base);
                let elements = JSObjectRef::elements(&raw const jsobject_ref, Self::broker(this), kRelaxedLoad);
                if elements.has_value() {
                    element = JSObjectRef::GetOwnConstantElement(
                        &raw const jsobject_ref,
                        Self::broker(this),
                        elements.compiler_op_deref_const_ae206(),
                        index,
                        Self::dependencies(this),
                    );
                    if !element.has_value() && ObjectRef::IsJSArray(&raw const receiver_ref.base) {
                        // We didn't find a constant element, but if the receiver is a
                        // cow-array we can exploit the fact that any future write to the
                        // element will replace the whole elements storage.
                        element = JSArrayRef::GetOwnCowElement(
                            &ObjectRef::AsJSArray(&raw const receiver_ref.base),
                            Self::broker(this),
                            elements.compiler_op_deref_const_ae206(),
                            index,
                        );
                        if element.has_value() {
                            let actual_elements: *mut Node = {
                                let mut t_1 = rt::room!(FieldAccess);
                                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                    Self::graph(this),
                                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                                        t_1 = AccessBuilder::ForJSObjectElements();
                                        &raw const t_1
                                    }),
                                    receiver,
                                    effect,
                                    control,
                                );
                                effect
                            };
                            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                                actual_elements,
                                JSGraph::ConstantNoHole_ObjectRef(
                                    Self::jsgraph(this),
                                    elements.compiler_op_deref_const_ae206().base.base,
                                    Self::broker(this),
                                ),
                            );
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckIf(
                                    Self::simplified(this),
                                    deoptimize_reason::kCowArrayElementsChanged,
                                    &FeedbackSource::new(),
                                ),
                                check,
                                effect,
                                control,
                            );
                        }
                    }
                }
            } else if ObjectRef::IsString(&raw const receiver_ref.base) {
                element = StringRef::GetCharAsStringOrUndefined(
                    &ObjectRef::AsString(&raw const receiver_ref.base),
                    Self::broker(this),
                    index,
                );
            }
            if element.has_value() {
                let value: *mut Node = if access_mode == access_mode::kHas {
                    JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr()
                } else {
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        element.compiler_op_deref_const_636c6(),
                        Self::broker(this),
                    )
                };
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
                return AdvancedReducer::Replace(value);
            }
        }
        // For constant Strings we can eagerly strength-reduce the keyed
        // accesses using the known length, which doesn't change.
        if ObjectRef::IsString(&raw const receiver_ref.base) {
            // Ensure that {key} is less than {receiver} length.
            let length = JSGraph::ConstantNoHole(
                Self::jsgraph(this),
                StringRef::length(&ObjectRef::AsString(&raw const receiver_ref.base)) as f64,
            );
            // Load the single character string from {receiver} or yield
            // undefined if the {key} is out of bounds (depending on the
            // {load_mode}).
            let value =
                Self::BuildIndexedStringLoad(this, receiver, key, length, &raw mut effect, &raw mut control, load_mode);
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReducePropertyAccess(
        this: *mut Self,
        node: *mut Node,
        key: *mut Node,
        static_name: OptionalRef<NameRef>,
        value: *mut Node,
        source: *const FeedbackSource,
        access_mode: AccessMode,
    ) -> Reduction {
        let mut feedback = JSHeapBroker::GetFeedbackForPropertyAccess(
            Self::broker(this),
            source,
            access_mode,
            static_name,
            (*v8_flags.p()).homomorphic_ic.to_bool(),
        );
        if (*feedback).kind() == ProcessedFeedback::kElementAccess
            && ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(
                ProcessedFeedback::AsElementAccess(feedback),
            ))
        {
            let m_key = HeapObjectMatcher::new(key);
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m_key.base)
                && ObjectRef::IsName(&HeapObjectMatcher::Ref(&raw const m_key, Self::broker(this)).base)
            {
                let name_key = ObjectRef::AsName(&HeapObjectMatcher::Ref(&raw const m_key, Self::broker(this)).base);
                if NameRef::IsUniqueName(&raw const name_key)
                    && !Name::IsArrayIndex(
                        NameRef::object(&raw const name_key).internal_op_arrow_const_e867b().op_arrow(),
                    )
                {
                    feedback = ElementAccessFeedback::Refine(
                        ProcessedFeedback::AsElementAccess(feedback),
                        Self::broker(this),
                        ObjectRef::AsName(&HeapObjectMatcher::Ref(&raw const m_key, Self::broker(this)).base),
                    ) as *const ProcessedFeedback;
                }
            }
        }
        match (*feedback).kind() {
            ProcessedFeedback::kInsufficient => Self::ReduceEagerDeoptimize(
                this,
                node,
                deoptimize_reason::kInsufficientTypeFeedbackForGenericNamedAccess,
            ),
            ProcessedFeedback::kProxy => Reducer::NoChange(),
            ProcessedFeedback::kNamedAccess => Self::ReduceNamedAccess(
                this,
                node,
                value,
                ProcessedFeedback::AsNamedAccess(feedback),
                access_mode,
                source,
                key,
            ),
            ProcessedFeedback::kHomomorphicPropertyAccess => Self::ReduceHomomorphicAccess(
                this,
                node,
                value,
                ProcessedFeedback::AsHomomorphicPropertyAccess(feedback),
                access_mode,
                key,
            ),
            ProcessedFeedback::kMegaDOMPropertyAccess => Self::ReduceMegaDOMPropertyAccess(
                this,
                node,
                value,
                ProcessedFeedback::AsMegaDOMPropertyAccess(feedback),
                source,
            ),
            ProcessedFeedback::kElementAccess => {
                Self::ReduceElementAccess(this, node, key, value, ProcessedFeedback::AsElementAccess(feedback))
            }
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn ReduceEagerDeoptimize(this: *mut Self, node: *mut Node, reason: DeoptimizeReason) -> Reduction {
        if base_op_and_T_T_26ac5(Self::flags(this), Self::kBailoutOnUninitialized).base_op_lnot_const_bdfd3() {
            return Reducer::NoChange();
        }
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let frame_state =
            NodeProperties::FindFrameStateBefore(node, MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph));
        let deoptimize = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Deoptimize(Self::common(this), reason, &FeedbackSource::new()),
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::MergeControlToEnd(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            deoptimize,
        );
        Node::TrimInputCount(node, 0);
        NodeProperties::ChangeOp(node, CommonOperatorBuilder::Dead(Self::common(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSHasProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSHasPropertyNode::new(node);
        let p = n.Parameters();
        let value = MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph);
        if !(*PropertyAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            n.key().to_Node_ptr(),
            OptionalRef::<NameRef>::new_nullopt_t(nullopt),
            value,
            &{ *PropertyAccess::feedback(p) },
            access_mode::kHas,
        )
    }

    pub unsafe fn ReduceJSLoadPropertyWithEnumeratedKey(this: *mut Self, node: *mut Node) -> Reduction {
        let mut receiver = NodeProperties::GetValueInput(node, 0);
        let name = JSForInNextNode::new(NodeProperties::GetValueInput(node, 1));
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if ForInParameters::mode(name.Parameters()) != for_in_mode::kUseEnumCacheKeysAndIndices {
            return Reducer::NoChange();
        }
        let mut object = name.receiver().to_Node_ptr();
        let cache_type = name.cache_type().to_Node_ptr();
        let index = name.index().to_Node_ptr();
        let mut check_receiver = false;
        if Node::opcode(object) == IrOpcode::kJSToObject && NodeProperties::GetValueInput(object, 0) == receiver {
            if !NodeProperties::CanBePrimitive(Self::broker(this), receiver, Effect::new(effect)) {
                object = receiver;
            } else if ToObjectModeOf(Node::op(object)) == to_object_mode::kForInOrWith {
                object = receiver;
                check_receiver = true;
            }
        }
        let mut speculating_object_is_receiver = false;
        if object == receiver {
            if check_receiver {
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckReceiver(Self::simplified(this)),
                    receiver,
                    effect,
                    control,
                );
                receiver = effect;
            }
        } else {
            let n = JSLoadPropertyNode::new(node);
            let p = n.Parameters();
            let feedback = JSHeapBroker::GetFeedbackForPropertyAccess(
                Self::broker(this),
                &{ *PropertyAccess::feedback(p) },
                access_mode::kLoad,
                OptionalRef::<NameRef>::new_nullopt_t(nullopt),
                (*v8_flags.p()).homomorphic_ic.to_bool(),
            );
            // When the feedback is uninitialized, it is either a load from a
            // {GetEnumeratedKeyedProperty} which always hits the enum cache, or a
            // keyed load that had never been reached. In either case, we can check
            // the map of the receiver and use the enum cache if the map match the
            // {cache_type}.
            if (*feedback).kind() != ProcessedFeedback::kInsufficient {
                return Reducer::NoChange();
            }
            // Ensure that {receiver} is a HeapObject.
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckHeapObject(Self::simplified(this)),
                receiver,
                effect,
                control,
            );
            receiver = effect;
            speculating_object_is_receiver = true;
        }
        // No need to repeat the map check if we can prove that there's no
        // observable side effect between {effect} and {name]. But we always need a
        // map check when {object} is not identical to {receiver}.
        if !NodeProperties::NoObservableSideEffectBetween(effect, name.base.base.to_Node_ptr())
            || speculating_object_is_receiver
        {
            // Check that the {receiver} map is still valid.
            let receiver_map: *mut Node = {
                let mut t_1 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_1 = AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        );
                        &raw const t_1
                    }),
                    receiver,
                    effect,
                    control,
                );
                effect
            };
            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                receiver_map,
                cache_type,
            );
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kWrongMap,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
        }
        // Load the enum cache indices from the {cache_type}.
        let descriptor_array: *mut Node = {
            let mut t_2 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_2 = AccessBuilder::ForMapDescriptors();
                    &raw const t_2
                }),
                cache_type,
                effect,
                control,
            );
            effect
        };
        let enum_cache: *mut Node = {
            let mut t_3 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_3 = AccessBuilder::ForDescriptorArrayEnumCache();
                    &raw const t_3
                }),
                descriptor_array,
                effect,
                control,
            );
            effect
        };
        let enum_indices: *mut Node = {
            let mut t_4 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_4 = AccessBuilder::ForEnumCacheIndices();
                    &raw const t_4
                }),
                enum_cache,
                effect,
                control,
            );
            effect
        };
        // Ensure that the {enum_indices} are valid.
        let check = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
            TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<FixedArray>(
                Self::graph(this),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                enum_indices,
                JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)),
            ),
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckIf(
                Self::simplified(this),
                deoptimize_reason::kWrongEnumIndices,
                &FeedbackSource::new(),
            ),
            check,
            effect,
            control,
        );
        // Determine the key from the {enum_indices}.
        let key: *mut Node = {
            let mut t_5 = rt::room!(ElementAccess);
            effect = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), {
                    t_5 = AccessBuilder::ForFixedArrayElement_ElementsKind(PACKED_SMI_ELEMENTS);
                    &raw const t_5
                }),
                enum_indices,
                index,
                effect,
                control,
            );
            effect
        };
        // Load the actual field value.
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadFieldByIndex(Self::simplified(this)),
            receiver,
            key,
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceJSLoadProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadPropertyNode::new(node);
        let p = n.Parameters();
        let name = n.key().to_Node_ptr();
        if Node::opcode(name) == IrOpcode::kJSForInNext {
            let reduction = Self::ReduceJSLoadPropertyWithEnumeratedKey(this, node);
            if reduction.Changed() {
                return reduction;
            }
        }
        if !(*PropertyAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        let value = MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph);
        Self::ReducePropertyAccess(
            this,
            node,
            name,
            OptionalRef::<NameRef>::new_nullopt_t(nullopt),
            value,
            &{ *PropertyAccess::feedback(p) },
            access_mode::kLoad,
        )
    }

    pub unsafe fn ReduceJSSetKeyedProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSSetKeyedPropertyNode::new(node);
        let p = n.Parameters();
        if !(*PropertyAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            n.key().to_Node_ptr(),
            OptionalRef::<NameRef>::new_nullopt_t(nullopt),
            n.value().to_Node_ptr(),
            &{ *PropertyAccess::feedback(p) },
            access_mode::kStore,
        )
    }

    pub unsafe fn ReduceJSDefineKeyedOwnProperty(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSDefineKeyedOwnPropertyNode::new(node);
        let p = n.Parameters();
        if !(*PropertyAccess::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            n.key().to_Node_ptr(),
            OptionalRef::<NameRef>::new_nullopt_t(nullopt),
            n.value().to_Node_ptr(),
            &{ *PropertyAccess::feedback(p) },
            access_mode::kDefine,
        )
    }

    pub unsafe fn InlinePropertyGetterCall(
        this: *mut Self,
        receiver: *mut Node,
        receiver_mode: ConvertReceiverMode,
        lookup_start_object: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        if_exceptions: *mut ZoneVector<*mut Node>,
        access_info: *const PropertyAccessInfo,
    ) -> *mut Node {
        let constant = PropertyAccessInfo::constant(access_info).compiler_value_const_89a8a();
        if PropertyAccessInfo::IsDictionaryProtoAccessorConstant(access_info) {
            // For fast mode holders we recorded dependencies in BuildPropertyLoad.
            let range_1 = PropertyAccessInfo::lookup_start_object_maps(access_info);
            for map in rt::values(ZoneVector::<MapRef>::begin_const(range_1), ZoneVector::<MapRef>::end_const(range_1))
            {
                CompilationDependencies::DependOnConstantInDictionaryPrototypeChain(
                    Self::dependencies(this),
                    map,
                    PropertyAccessInfo::name(access_info),
                    constant,
                    property_kind::kAccessor,
                );
            }
        }
        let target = JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), constant, Self::broker(this));
        // Introduce the call to the getter function.
        let value: *mut Node = if ObjectRef::IsJSFunction(&raw const constant) {
            let feedback = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            {
                let mut t_1 = rt::room!(CallFrequency);
                let mut t_2 = rt::room!(FeedbackSource);
                *control = TFGraph::NewNode_Node_ptr_c434(
                    Self::graph(this),
                    JSOperatorBuilder::Call(
                        JSGraph::javascript(Self::jsgraph(this)),
                        JSCallOrConstructNode::ArityForArgc(0) as usize,
                        {
                            t_1 = CallFrequency::new();
                            &raw const t_1
                        },
                        {
                            t_2 = FeedbackSource::new();
                            &raw const t_2
                        },
                        receiver_mode,
                        speculation_mode::kDisallowSpeculation,
                        call_feedback_relation::kUnrelated,
                    ),
                    target,
                    receiver,
                    feedback,
                    context,
                    frame_state,
                    *effect,
                    *control,
                );
                *effect = *control;
                *effect
            }
        } else {
            // Disable optimizations for super ICs using API getters, so that we get
            // the correct receiver checks.
            if receiver != lookup_start_object {
                return std::ptr::null_mut::<Node>();
            }
            Self::InlineApiCall(
                this,
                receiver,
                frame_state,
                std::ptr::null_mut::<Node>(),
                effect,
                control,
                ObjectRef::AsFunctionTemplateInfo(&raw const constant),
                &FeedbackSource::new(),
            )
        };
        // Remember to rewire the IfException edge if this is inside a try-block.
        if !if_exceptions.is_null() {
            // Create the appropriate IfException/IfSuccess projections.
            let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                *control,
                *effect,
            );
            let if_success = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                *control,
            );
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(if_exceptions, &raw const if_exception);
            *control = if_success;
        }
        value
    }

    pub unsafe fn InlinePropertySetterCall(
        this: *mut Self,
        receiver: *mut Node,
        value: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        if_exceptions: *mut ZoneVector<*mut Node>,
        access_info: *const PropertyAccessInfo,
    ) {
        let constant = PropertyAccessInfo::constant(access_info).compiler_value_const_89a8a();
        let target = JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), constant, Self::broker(this));
        // Introduce the call to the setter function.
        if ObjectRef::IsJSFunction(&raw const constant) {
            let feedback = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            {
                let mut t_1 = rt::room!(CallFrequency);
                let mut t_2 = rt::room!(FeedbackSource);
                *control = TFGraph::NewNode_Node_ptr_25e6(
                    Self::graph(this),
                    JSOperatorBuilder::Call(
                        JSGraph::javascript(Self::jsgraph(this)),
                        JSCallOrConstructNode::ArityForArgc(1) as usize,
                        {
                            t_1 = CallFrequency::new();
                            &raw const t_1
                        },
                        {
                            t_2 = FeedbackSource::new();
                            &raw const t_2
                        },
                        convert_receiver_mode::kNotNullOrUndefined,
                        speculation_mode::kDisallowSpeculation,
                        call_feedback_relation::kUnrelated,
                    ),
                    target,
                    receiver,
                    value,
                    feedback,
                    context,
                    frame_state,
                    *effect,
                    *control,
                );
                *effect = *control;
            }
        } else {
            Self::InlineApiCall(
                this,
                receiver,
                frame_state,
                value,
                effect,
                control,
                ObjectRef::AsFunctionTemplateInfo(&raw const constant),
                &FeedbackSource::new(),
            );
        }
        // Remember to rewire the IfException edge if this is inside a try-block.
        if !if_exceptions.is_null() {
            // Create the appropriate IfException/IfSuccess projections.
            let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::IfException(Self::common(this)),
                *control,
                *effect,
            );
            let if_success = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                *control,
            );
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(if_exceptions, &raw const if_exception);
            *control = if_success;
        }
    }
}

pub unsafe fn PushRegularApiCallInputs(
    jsgraph: *mut JSGraph,
    broker: *mut JSHeapBroker,
    receiver: *mut Node,
    frame_state: *mut Node,
    value: *mut Node,
    effect: *mut *mut Node,
    control: *mut *mut Node,
    function_template_info: FunctionTemplateInfoRef,
    inputs: *mut *mut Node,
    cursor: *mut i32,
) -> *mut CallDescriptor {
    // Only setters have a value.
    let argc: i32 = if value.is_null() { 0 } else { 1 };
    // The builtin always expects the receiver as the first param on the stack.
    let no_profiling = CompilationDependencies::DependOnNoProfilingProtector(JSHeapBroker::dependencies(broker));
    let call_api_callback = Builtins::CallableFor(
        JSGraph::isolate(jsgraph),
        if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
    );
    rt::local!(overloads, ZoneVector<CFunctionInfoWithDetails>);
    FunctionTemplateInfoRef::c_functions_with_signatures(overloads, &raw const function_template_info, broker);
    let overloads_count = ZoneVector::<CFunctionInfoWithDetails>::size(overloads) as u32;
    let mut c_functions = ZoneVector::<usize>::internal_new_usize_Zone_ptr_72cc5(
        overloads_count as usize,
        MachineGraph::zone(jsgraph as *const MachineGraph),
    );
    let mut c_signatures = ZoneVector::<*const CFunctionInfo>::internal_new_usize_Zone_ptr_e5e2b(
        overloads_count as usize,
        MachineGraph::zone(jsgraph as *const MachineGraph),
    );
    for i in 0..overloads_count {
        *ZoneVector::<usize>::op_index(&raw mut c_functions, i as usize) =
            (*ZoneVector::<CFunctionInfoWithDetails>::op_index_const(overloads, i as usize)).address;
        *ZoneVector::<*const CFunctionInfo>::op_index(&raw mut c_signatures, i as usize) =
            (*ZoneVector::<CFunctionInfoWithDetails>::op_index_const(overloads, i as usize)).signature;
    }
    let func_templ = JSGraph::HeapConstantNoHole(
        jsgraph,
        Handle::<HeapObject>::new_T_172::<FunctionTemplateInfo>(FunctionTemplateInfoRef::object(
            &raw const function_template_info,
        )),
    );
    let mut function = ApiFunction::new(FunctionTemplateInfoRef::callback(&raw const function_template_info, broker));
    let function_reference = TFGraph::NewNode(
        MachineGraph::graph(jsgraph as *const MachineGraph),
        CommonOperatorBuilder::ExternalConstant(
            MachineGraph::common(jsgraph as *const MachineGraph),
            &ExternalReference::Create_Isolate_ptr(
                JSGraph::isolate(jsgraph),
                &raw mut function,
                ExternalReference::DIRECT_API_CALL,
                ZoneVector::<usize>::data(&raw mut c_functions),
                ZoneVector::<*const CFunctionInfo>::data(&raw mut c_signatures),
                overloads_count,
            ),
        ),
    );
    let code = JSGraph::HeapConstantNoHole(jsgraph, Handle::<HeapObject>::new_T_172::<Code>(call_api_callback.code()));
    // Add CallApiCallbackStub's register argument as well.
    let context =
        JSGraph::ConstantNoHole_ObjectRef(jsgraph, JSHeapBroker::target_native_context(broker).base.base.base, broker);
    let v_1 = *cursor;
    *cursor = v_1.wrapping_add(1);
    *inputs.offset(v_1 as isize) = code;
    let v_2 = *cursor;
    *cursor = v_2.wrapping_add(1);
    *inputs.offset(v_2 as isize) = function_reference;
    *inputs.offset({
        let v_3 = *cursor;
        *cursor = v_3.wrapping_add(1);
        v_3
    } as isize) = JSGraph::ConstantNoHole(jsgraph, argc as f64);
    let v_4 = *cursor;
    *cursor = v_4.wrapping_add(1);
    *inputs.offset(v_4 as isize) = func_templ;
    let v_5 = *cursor;
    *cursor = v_5.wrapping_add(1);
    *inputs.offset(v_5 as isize) = receiver;
    if !value.is_null() {
        let v_6 = *cursor;
        *cursor = v_6.wrapping_add(1);
        *inputs.offset(v_6 as isize) = value;
    }
    let v_7 = *cursor;
    *cursor = v_7.wrapping_add(1);
    *inputs.offset(v_7 as isize) = context;
    let v_8 = *cursor;
    *cursor = v_8.wrapping_add(1);
    *inputs.offset(v_8 as isize) = frame_state;
    *inputs.offset({
        let v_9 = *cursor;
        *cursor = v_9.wrapping_add(1);
        v_9
    } as isize) = *effect;
    *inputs.offset({
        let v_10 = *cursor;
        *cursor = v_10.wrapping_add(1);
        v_10
    } as isize) = *control;
    let call_interface_descriptor = call_api_callback.descriptor();
    Linkage::GetStubCallDescriptor(
        MachineGraph::zone(jsgraph as *const MachineGraph),
        &raw const call_interface_descriptor,
        call_interface_descriptor.GetStackParameterCount().wrapping_add(argc).wrapping_add(1),
        Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState),
        Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
        stub_call_mode::kCallCodeObject,
    )
}

impl JSNativeContextSpecialization {
    pub unsafe fn InlineApiCall(
        this: *mut Self,
        receiver: *mut Node,
        frame_state: *mut Node,
        value: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        function_template_info: FunctionTemplateInfoRef,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        let maybe_callback_data =
            FunctionTemplateInfoRef::callback_data(&raw const function_template_info, Self::broker(this));
        // Check if the function has an associated C++ code to execute.
        if !maybe_callback_data.has_value() {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t_1, StdoutStream);
                    rt::temp!(t_2, string);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_i8_array_ref::<StdoutStream, 55>(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_d009(
                                                op_shl_i8_array_ref::<StdoutStream, 38>(
                                                    op_shl_i8_array_ref::<StdoutStream, 9>(
                                                        op_shl_StdoutStream_string_0(t_1.live(), {
                                                            JSHeapBroker::Trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        c"Missing ".as_ptr() as *const [i8; 9],
                                                    ),
                                                    c"call code for function template info ".as_ptr()
                                                        as *const [i8; 38],
                                                ),
                                                function_template_info,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        c"../../src/compiler/js-native-context-specialization.cc".as_ptr()
                                            as *const [i8; 55],
                                    ),
                                    c":".as_ptr() as *const [i8; 2],
                                ),
                                3039,
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return std::ptr::null_mut::<Node>();
        }
        // Only setters have a value.
        let argc: i32 = if value.is_null() { 0 } else { 1 };
        // Handles overloaded functions.
        let c_function = GetFastApiCallTarget(Self::broker(this), function_template_info, argc as usize);
        if c_function.address != 0 {
            rt::local!(inputs, [*mut Node; 14]);
            let mut cursor: i32 = 0;
            let v_3 = cursor;
            cursor = v_3.wrapping_add(1);
            *(inputs as *mut *mut Node).offset(v_3 as isize) = receiver;
            if !value.is_null() {
                let v_4 = cursor;
                cursor = v_4.wrapping_add(1);
                *(inputs as *mut *mut Node).offset(v_4 as isize) = value;
            }
            *(inputs as *mut *mut Node).offset({
                let v_5 = cursor;
                cursor = v_5.wrapping_add(1);
                v_5
            } as isize) = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                maybe_callback_data.compiler_value_const_89a8a(),
                Self::broker(this),
            );
            let call_descriptor = PushRegularApiCallInputs(
                Self::jsgraph(this),
                Self::broker(this),
                receiver,
                frame_state,
                value,
                effect,
                control,
                function_template_info,
                inputs as *mut *mut Node,
                &raw mut cursor,
            );
            *control = TFGraph::NewNode_i32(
                Self::graph(this),
                SimplifiedOperatorBuilder::FastApiCall(Self::simplified(this), c_function, feedback, call_descriptor),
                cursor,
                inputs as *const *mut Node,
                false,
            );
            *effect = *control;
            return *effect;
        }
        rt::local!(inputs, [*mut Node; 11]);
        let mut cursor: i32 = 0;
        let call_descriptor = PushRegularApiCallInputs(
            Self::jsgraph(this),
            Self::broker(this),
            receiver,
            frame_state,
            value,
            effect,
            control,
            function_template_info,
            inputs as *mut *mut Node,
            &raw mut cursor,
        );
        *control = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
            cursor,
            inputs as *const *mut Node,
            false,
        );
        *effect = *control;
        *effect
    }

    pub unsafe fn BuildPropertyLoad(
        this: *mut Self,
        lookup_start_object: *mut Node,
        receiver: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        name: NameRef,
        if_exceptions: *mut ZoneVector<*mut Node>,
        access_info: *const PropertyAccessInfo,
        source: *const FeedbackSource,
    ) -> __Cr_optional_15d95<JSNativeContextSpecialization_ValueEffectControl> {
        // Determine actual holder and perform prototype chain checks.
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() && !PropertyAccessInfo::HasDictionaryHolder(access_info) {
            CompilationDependencies::DependOnStablePrototypeChains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                kStartAtPrototype,
                OptionalRef::<JSObjectRef>::new_JSObjectRef(holder.compiler_value_const_7dc3a()),
            );
        }
        // Generate the actual property access.
        let value: *mut Node;
        if PropertyAccessInfo::IsNotFound(access_info) {
            value = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        } else if PropertyAccessInfo::IsFastAccessorConstant(access_info)
            || PropertyAccessInfo::IsDictionaryProtoAccessorConstant(access_info)
        {
            let receiver_mode: ConvertReceiverMode = if receiver == lookup_start_object {
                convert_receiver_mode::kNotNullOrUndefined
            } else {
                convert_receiver_mode::kAny
            };
            value = Self::InlinePropertyGetterCall(
                this,
                receiver,
                receiver_mode,
                lookup_start_object,
                context,
                frame_state,
                &raw mut effect,
                &raw mut control,
                if_exceptions,
                access_info,
            );
        } else if PropertyAccessInfo::IsModuleExport(access_info) {
            let cell = JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                ObjectRef::AsCell(&PropertyAccessInfo::constant(access_info).compiler_value_const_89a8a()).base.base,
                Self::broker(this),
            );
            {
                let mut t_1 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_1 = AccessBuilder::ForCellValue();
                        &raw const t_1
                    }),
                    cell,
                    effect,
                    control,
                );
                value = effect;
            }
        } else if PropertyAccessInfo::IsStringLength(access_info) {
            value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringLength(Self::simplified(this)),
                receiver,
            );
        } else if PropertyAccessInfo::IsStringWrapperLength(access_info) {
            value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringWrapperLength(Self::simplified(this)),
                lookup_start_object,
            );
        } else if PropertyAccessInfo::IsTypedArrayLength(access_info) {
            if receiver != lookup_start_object {
                // We're accessing the TypedArray length via a prototype (a TypedArray
                // object in the prototype chain, objects below it not having a "length"
                // property, reading via super.length). That will throw a TypeError.
                control = TFGraph::NewNode_Node_ptr_c434(
                    Self::graph(this),
                    JSOperatorBuilder::CallRuntime_usize(
                        Self::javascript(this),
                        Runtime::kThrowTypeError,
                        3,
                        Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                    ),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), message_template::kIncompatibleMethodReceiver as f64),
                    JSGraph::HeapConstantNoHole(
                        Self::jsgraph(this),
                        Handle::<HeapObject>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_TypedArrayLength_string_33a26(
                                Self::factory(this) as *mut FactoryBase<Factory>
                            ),
                        ),
                    ),
                    receiver,
                    context,
                    frame_state,
                    effect,
                    control,
                );
                effect = control;
                value = effect;
                // Remember to rewire the IfException edge if this is inside a try-block.
                if !if_exceptions.is_null() {
                    // Create the appropriate IfException/IfSuccess projections.
                    let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::IfException(Self::common(this)),
                        control,
                        effect,
                    );
                    let if_success = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfSuccess(Self::common(this)),
                        control,
                    );
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(if_exceptions, &raw const if_exception);
                    control = if_success;
                }
            } else {
                let maps = PropertyAccessInfo::lookup_start_object_maps(access_info);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::TypedArrayLength(
                        Self::simplified(this),
                        MapRef::elements_kind(ZoneVector::<MapRef>::op_index_const(maps, 0)),
                    ),
                    lookup_start_object,
                    effect,
                    control,
                );
                value = effect;
            }
        } else {
            let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
            if PropertyAccessInfo::IsDictionaryProtoDataConstant(access_info) {
                let mut maybe_value =
                    PropertyAccessBuilder::FoldLoadDictPrototypeConstant(&raw mut access_builder, access_info);
                if !maybe_value.__Cr_to_bool_const_b2e93() {
                    return __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_0c043();
                }
                value = *__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut maybe_value);
            } else if PropertyAccessInfo::IsDictionaryDataField(access_info) {
                value = PropertyAccessBuilder::BuildLoadDictionaryField(
                    &raw mut access_builder,
                    name,
                    access_info,
                    lookup_start_object,
                    receiver,
                    &raw mut effect,
                    &raw mut control,
                    source,
                    context,
                    frame_state,
                );
                if !if_exceptions.is_null() {
                    let if_exception = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::IfException(Self::common(this)),
                        effect,
                        control,
                    );
                    let if_success = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfSuccess(Self::common(this)),
                        control,
                    );
                    ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(if_exceptions, &raw const if_exception);
                    control = if_success;
                }
            } else {
                value = PropertyAccessBuilder::BuildLoadDataField(
                    &raw mut access_builder,
                    name,
                    access_info,
                    lookup_start_object,
                    &raw mut effect,
                    &raw mut control,
                );
            }
        }
        if !value.is_null() {
            return __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_T_389_566ab(
                &mut JSNativeContextSpecialization_ValueEffectControl::new(value, effect, control),
            );
        }
        __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_0c043()
    }

    pub unsafe fn BuildPropertyTest(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        access_info: *const PropertyAccessInfo,
    ) -> JSNativeContextSpecialization_ValueEffectControl {
        // Determine actual holder and perform prototype chain checks.
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() {
            CompilationDependencies::DependOnStablePrototypeChains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                kStartAtPrototype,
                OptionalRef::<JSObjectRef>::new_JSObjectRef(holder.compiler_value_const_7dc3a()),
            );
        }
        JSNativeContextSpecialization_ValueEffectControl::new(
            JSGraph::BooleanConstant(Self::jsgraph(this), !PropertyAccessInfo::IsNotFound(access_info)).to_Node_ptr(),
            effect,
            control,
        )
    }

    pub unsafe fn BuildPropertyAccess(
        this: *mut Self,
        lookup_start_object: *mut Node,
        receiver: *mut Node,
        value: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        name: NameRef,
        if_exceptions: *mut ZoneVector<*mut Node>,
        access_info: *const PropertyAccessInfo,
        access_mode: AccessMode,
        source: *const FeedbackSource,
    ) -> __Cr_optional_15d95<JSNativeContextSpecialization_ValueEffectControl> {
        match access_mode {
            access_mode::kLoad => {
                return Self::BuildPropertyLoad(
                    this,
                    lookup_start_object,
                    receiver,
                    context,
                    frame_state,
                    effect,
                    control,
                    name,
                    if_exceptions,
                    access_info,
                    source,
                );
            }
            access_mode::kStore | access_mode::kStoreInLiteral | access_mode::kDefine => {
                return Self::BuildPropertyStore(
                    this,
                    receiver,
                    value,
                    context,
                    frame_state,
                    effect,
                    control,
                    name,
                    if_exceptions,
                    access_info,
                    access_mode,
                );
            }
            access_mode::kHas => {
                return __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_T_389_566ab(
                    &mut Self::BuildPropertyTest(this, effect, control, access_info),
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn BuildPropertyStore(
        this: *mut Self,
        receiver: *mut Node,
        mut value: *mut Node,
        context: *mut Node,
        frame_state: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        name: NameRef,
        if_exceptions: *mut ZoneVector<*mut Node>,
        access_info: *const PropertyAccessInfo,
        access_mode: AccessMode,
    ) -> __Cr_optional_15d95<JSNativeContextSpecialization_ValueEffectControl> {
        // Determine actual holder and perform prototype chain checks.
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() {
            CompilationDependencies::DependOnStablePrototypeChains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                kStartAtPrototype,
                OptionalRef::<JSObjectRef>::new_JSObjectRef(holder.compiler_value_const_7dc3a()),
            );
        }
        // Generate the actual property access.
        if PropertyAccessInfo::IsFastAccessorConstant(access_info) {
            Self::InlinePropertySetterCall(
                this,
                receiver,
                value,
                context,
                frame_state,
                &raw mut effect,
                &raw mut control,
                if_exceptions,
                access_info,
            );
        } else {
            let field_index = PropertyAccessInfo::field_index(access_info);
            let field_type = PropertyAccessInfo::field_type(access_info);
            let field_representation =
                PropertyAccessBuilder::ConvertRepresentation(PropertyAccessInfo::field_representation(access_info));
            let mut storage = receiver;
            if !field_index.is_inobject() {
                {
                    let mut t_1 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                            t_1 = AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer();
                            &raw const t_1
                        }),
                        storage,
                        effect,
                        control,
                    );
                    storage = effect;
                }
            }
            // AccessMode::kStoreInLiteral (from DefineNamedOwnPropertyInLiteral and
            // DefineKeyedOwnPropertyInLiteral) may store to an existing
            // IsFastDataConstant() field without deoptimizing because the receiver is a
            // freshly created, unescaped literal object: representation and FieldType
            // checks are still emitted below, Double fields have a fresh HeapNumber box
            // per literal instance, and LoadElimination::ReduceStoreField kills any
            // previously recorded kConst value on the literal when is_store_in_literal
            // is true.
            if PropertyAccessInfo::IsFastDataConstant(access_info)
                && access_mode != access_mode::kStoreInLiteral
                && !PropertyAccessInfo::HasTransitionMap(access_info)
            {
                let deoptimize = TFGraph::NewNode_Operator_ptr_T_Node_ptr_Node_ptr_70::<False>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kStoreToConstant,
                        &FeedbackSource::new(),
                    ),
                    JSGraph::FalseConstant(Self::jsgraph(this)),
                    effect,
                    control,
                );
                return __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_T_389_566ab(
                    &mut JSNativeContextSpecialization_ValueEffectControl::new(
                        JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                        deoptimize,
                        control,
                    ),
                );
            }
            rt::local!(field_access, FieldAccess);
            FieldAccess::ctor(
                field_access,
                kTaggedBase,
                field_index.offset(),
                MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const name)),
                OptionalRef::<MapRef>::new(),
                field_type,
                MachineType::TypeForRepresentation(field_representation, true),
                kFullWriteBarrier,
                c"BuildPropertyStore".as_ptr(),
                PropertyAccessInfo::GetConstFieldInfo(access_info),
                access_mode == access_mode::kStoreInLiteral,
                kExternalPointerNullTag,
                kTrustedPointerNullTag,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
            match field_representation {
                machine_representation::kFloat64 => {
                    {
                        let mut t_2 = rt::room!(FeedbackSource);
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), {
                                t_2 = FeedbackSource::new();
                                &raw const t_2
                            }),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                    if PropertyAccessInfo::HasTransitionMap(access_info) {
                        // Allocate a HeapNumber for the new property.
                        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                        AllocationBuilder::Allocate(
                            &raw mut a,
                            size_of::<HeapNumber>() as i32,
                            allocation_type::kYoung,
                            Type::OtherInternal(),
                        );
                        AllocationBuilder::Store_ObjectRef(
                            &raw mut a,
                            &AccessBuilder::ForMap(
                                kMapWriteBarrier,
                                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                            ),
                            JSHeapBroker::heap_number_map(Self::broker(this)).base.base,
                        );
                        let mut value_field_access = AccessBuilder::ForHeapNumberValue();
                        value_field_access.const_field_info = (*field_access).const_field_info;
                        AllocationBuilder::Store(&raw mut a, &raw const value_field_access, value);
                        effect = AllocationBuilder::Finish(&raw mut a);
                        value = effect;
                        (*field_access).type_ = Type::Any();
                        (*field_access).machine_type = MachineType::TaggedPointer();
                        (*field_access).write_barrier_kind = kPointerWriteBarrier;
                    } else {
                        // We just store directly to the HeapNumber.
                        rt::local!(storage_access, FieldAccess);
                        FieldAccess::ctor(
                            storage_access,
                            kTaggedBase,
                            field_index.offset(),
                            MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const name)),
                            OptionalRef::<MapRef>::new(),
                            Type::OtherInternal(),
                            MachineType::TaggedPointer(),
                            kPointerWriteBarrier,
                            c"BuildPropertyStore".as_ptr(),
                            PropertyAccessInfo::GetConstFieldInfo(access_info),
                            access_mode == access_mode::kStoreInLiteral,
                            kExternalPointerNullTag,
                            kTrustedPointerNullTag,
                            false,
                            false,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        );
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), storage_access),
                            storage,
                            effect,
                            control,
                        );
                        storage = effect;
                        let mut value_field_access = AccessBuilder::ForHeapNumberValue();
                        value_field_access.const_field_info = (*field_access).const_field_info;
                        value_field_access.is_store_in_literal = (*field_access).is_store_in_literal;
                        *field_access = value_field_access;
                    }
                }
                machine_representation::kTaggedSigned
                | machine_representation::kTaggedPointer
                | machine_representation::kTagged => {
                    if field_representation == machine_representation::kTaggedSigned {
                        {
                            let mut t_3 = rt::room!(FeedbackSource);
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), {
                                    t_3 = FeedbackSource::new();
                                    &raw const t_3
                                }),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                        (*field_access).write_barrier_kind = kNoWriteBarrier;
                    } else if field_representation == machine_representation::kTaggedPointer {
                        let field_map = PropertyAccessInfo::field_map(access_info);
                        if field_map.has_value() {
                            // Emit a map check for the value.
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckMaps(
                                    Self::simplified(this),
                                    Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kNone),
                                    ZoneCompactSet::<MapRef>::new_MapRef(field_map.compiler_op_deref_const_071cb()),
                                    &FeedbackSource::new(),
                                ),
                                value,
                                effect,
                                control,
                            );
                        } else {
                            // Ensure that {value} is a HeapObject.
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckHeapObject(Self::simplified(this)),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                        (*field_access).write_barrier_kind = kPointerWriteBarrier;
                    }
                }
                machine_representation::kNone
                | machine_representation::kBit
                | machine_representation::kCompressedPointer
                | machine_representation::kCompressed
                | machine_representation::kProtectedPointer
                | machine_representation::kTrustedPointer
                | machine_representation::kSandboxedPointer
                | machine_representation::kWord8
                | machine_representation::kWord16
                | machine_representation::kWord32
                | machine_representation::kWord64
                | machine_representation::kFloat16
                | machine_representation::kFloat32
                | machine_representation::kSimd128
                | machine_representation::kSimd256
                | machine_representation::kMapWord
                | machine_representation::kFloat16RawBits => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            // Check if we need to perform a transitioning store.
            let transition_map = PropertyAccessInfo::transition_map(access_info);
            if transition_map.has_value() {
                // Check if we need to grow the properties backing store
                // with this transitioning store.
                let transition_map_ref = transition_map.compiler_value_const_c8d05();
                let back_pointer = MapRef::GetBackPointer(&raw const transition_map_ref, Self::broker(this));
                if !back_pointer.has_value() {
                    return __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_nullopt_t_7c9c5(nullopt);
                }
                let original_map = ObjectRef::AsMap(OptionalRef_ArrowOperatorHelper::<HeapObjectRef>::op_arrow(
                    &mut back_pointer.compiler_op_arrow_const_7a341(),
                ) as *const ObjectRef);
                if !field_index.is_inobject() {
                    // If slack tracking ends after this compilation started but before it's
                    // finished, then we could {original_map} could be out-of-sync with
                    // {transition_map_ref}. In particular, its UnusedPropertyFields could
                    // be non-zero, which would lead us to not extend the property backing
                    // store, while the underlying Map has actually zero
                    // UnusedPropertyFields. Thus, we install a dependency on {orininal_map}
                    // now, so that if such a situation happens, we'll throw away the code.
                    CompilationDependencies::DependOnNoSlackTrackingChange(Self::dependencies(this), original_map);
                }
                if MapRef::UnusedPropertyFields(&raw const original_map) == 0 {
                    // Reallocate the properties {storage}.
                    effect = Self::BuildExtendPropertiesBackingStore(this, original_map, storage, effect, control);
                    storage = effect;
                    // Perform the actual store.
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreField(Self::simplified(this), field_access, true),
                        storage,
                        value,
                        effect,
                        control,
                    );
                    // Atomically switch to the new properties below.
                    *field_access = AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer();
                    value = storage;
                    storage = receiver;
                }
                effect = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::BeginRegion(Self::common(this), region_observability::kObservable),
                    effect,
                );
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::StoreField(Self::simplified(this), field_access, true),
                    storage,
                    value,
                    effect,
                    control,
                );
                // We store the map only at the end of the transition to avoid a potential
                // race with background threads: a background thread could otherwise read
                // a map, then try to read the new field based on this map, but this field
                // hasn't been written yet.
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::StoreField(
                        Self::simplified(this),
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                        true,
                    ),
                    receiver,
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        transition_map_ref.base.base,
                        Self::broker(this),
                    ),
                    effect,
                    control,
                );
                effect = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<Undefined>(
                    Self::graph(this),
                    CommonOperatorBuilder::FinishRegion(Self::common(this)),
                    JSGraph::UndefinedConstant(Self::jsgraph(this)),
                    effect,
                );
            } else {
                // Regular non-transitioning field store.
                let maybe_initializing_store =
                    access_mode == access_mode::kStoreInLiteral || access_mode == access_mode::kDefine;
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::StoreField(Self::simplified(this), field_access, true),
                    storage,
                    value,
                    effect,
                    control,
                );
                if maybe_initializing_store && PropertyAccessInfo::field_representation(access_info).IsDouble() {
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreField(
                            Self::simplified(this),
                            &AccessBuilder::ForMap(
                                kMapWriteBarrier,
                                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                            ),
                            true,
                        ),
                        storage,
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            JSHeapBroker::heap_number_map(Self::broker(this)).base.base,
                            Self::broker(this),
                        ),
                        effect,
                        control,
                    );
                }
            }
        }
        __Cr_optional_15d95::<JSNativeContextSpecialization_ValueEffectControl>::__Cr_new_T_389_566ab(
            &mut JSNativeContextSpecialization_ValueEffectControl::new(value, effect, control),
        )
    }

    pub unsafe fn ReduceJSDefineKeyedOwnPropertyInLiteral(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSDefineKeyedOwnPropertyInLiteralNode::new(node);
        let p = n.Parameters();
        if !(*FeedbackParameter::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        let mflags = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(n.flags().to_Node_ptr());
        rt::check!(
            ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const mflags.base),
            V8_Fatal,
            c"mflags.HasResolvedValue()"
        );
        let cflags = Flags::<i32, i32>::base_new_T_8f479(rt::f64_to_i32(
            *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const mflags.base),
        ));
        if base_op_and_T_T_10d27(cflags, define_keyed_own_property_in_literal_flag::kSetFunctionName).to_i32() != 0 {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            n.name().to_Node_ptr(),
            OptionalRef::<NameRef>::new_nullopt_t(nullopt),
            n.value().to_Node_ptr(),
            &{ *FeedbackParameter::feedback(p) },
            access_mode::kStoreInLiteral,
        )
    }

    pub unsafe fn ReduceJSStoreInArrayLiteral(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSStoreInArrayLiteralNode::new(node);
        let p = n.Parameters();
        if !(*FeedbackParameter::feedback(p)).IsValid() {
            return Reducer::NoChange();
        }
        Self::ReducePropertyAccess(
            this,
            node,
            n.index().to_Node_ptr(),
            OptionalRef::<NameRef>::new_nullopt_t(nullopt),
            n.value().to_Node_ptr(),
            &{ *FeedbackParameter::feedback(p) },
            access_mode::kStoreInLiteral,
        )
    }

    pub unsafe fn ReduceJSToObject(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::GetValueInput(node, 0);
        let effect = Effect::new(NodeProperties::GetEffectInput(node, 0));
        rt::local!(inference, MapInference);
        MapInference::ctor(inference, Self::broker(this), receiver, effect);
        let _inference = rt::guard(inference);
        if !MapInference::HaveMaps(inference) || !MapInference::AllOfInstanceTypesAreJSReceiver(inference) {
            return Reducer::NoChange();
        }
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            receiver,
            effect.base.to_Node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(receiver)
    }

    pub unsafe fn BuildPrototypeProxyElementAccess(
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        mut value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        context: *mut Node,
        access_info: *const ElementAccessInfo,
        language_mode: LanguageMode,
        keyed_mode: *const KeyedAccessMode,
        if_exceptions: *mut ZoneVector<*mut Node>,
        frame_state: *mut Node,
    ) -> JSNativeContextSpecialization_ValueEffectControl {
        let call_target = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            ElementAccessInfo::accessor(access_info).compiler_value_const_89a8a(),
            Self::broker(this),
        );
        let proxy_target = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            ElementAccessInfo::target(access_info).compiler_value_const_89a8a(),
            Self::broker(this),
        );
        let feedback = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let call_receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let receiver_mode = convert_receiver_mode::kNullOrUndefined;
        // If the Wasm function takes the index as an {externref}, it can observe
        // its type, so for spec compliance we must ensure that it shows up as a
        // string. We could consider emitting a toString conversion, but deopting
        // is probably good enough in practice.
        if ElementAccessInfo::string_keys(access_info) {
            {
                let mut t_1 = rt::room!(FeedbackSource);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckString(Self::simplified(this), {
                        t_1 = FeedbackSource::new();
                        &raw const t_1
                    }),
                    index,
                    effect,
                    control,
                );
                index = effect;
            }
        } else {
            {
                let mut t_2 = rt::room!(FeedbackSource);
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        {
                            t_2 = FeedbackSource::new();
                            &raw const t_2
                        },
                        Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                    ),
                    index,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), kMaxInt as f64),
                    effect,
                    control,
                );
                index = effect;
            }
        }
        // The fast path omits trap-result checks thanks to
        // ObjectIsSuitableProxyTarget, but if the trap mutates a stable-map target
        // (or otherwise triggers a lazy deopt), the continuation must run the spec's
        // post-trap checks.
        let mut call: *mut Node = std::ptr::null_mut::<Node>();
        if KeyedAccessMode::access_mode(keyed_mode) == access_mode::kLoad {
            let mut lazy_deopt_parameters: [*mut Node; 2] = [proxy_target, index];
            let call_frame_state = CreateStubBuiltinContinuationFrameState(
                Self::jsgraph(this),
                builtin::ProxyGetPropertyTrapResultLazyDeoptContinuation,
                context,
                &raw mut lazy_deopt_parameters as *const *mut Node,
                size_of::<[i8; 2]>() as i32,
                frame_state,
                continuation_frame_state_mode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_Node_ptr();
            {
                let mut t_3 = rt::room!(CallFrequency);
                let mut t_4 = rt::room!(FeedbackSource);
                control = TFGraph::NewNode_Node_ptr_0ee0(
                    Self::graph(this),
                    JSOperatorBuilder::Call(
                        JSGraph::javascript(Self::jsgraph(this)),
                        JSCallOrConstructNode::ArityForArgc(3) as usize,
                        {
                            t_3 = CallFrequency::new();
                            &raw const t_3
                        },
                        {
                            t_4 = FeedbackSource::new();
                            &raw const t_4
                        },
                        receiver_mode,
                        speculation_mode::kDisallowSpeculation,
                        call_feedback_relation::kUnrelated,
                    ),
                    call_target,
                    call_receiver,
                    proxy_target,
                    index,
                    receiver,
                    feedback,
                    context,
                    call_frame_state,
                    effect,
                    control,
                );
                effect = control;
                value = effect;
            }
        } else {
            let language_mode_smi = JSGraph::SmiConstant(Self::jsgraph(this), language_mode as i32);
            let mut lazy_deopt_parameters: [*mut Node; 4] = [proxy_target, index, value, language_mode_smi];
            let call_frame_state = CreateStubBuiltinContinuationFrameState(
                Self::jsgraph(this),
                builtin::ProxySetPropertyTrapResultLazyDeoptContinuation,
                context,
                &raw mut lazy_deopt_parameters as *const *mut Node,
                size_of::<[i8; 4]>() as i32,
                frame_state,
                continuation_frame_state_mode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_Node_ptr();
            {
                let mut t_5 = rt::room!(CallFrequency);
                let mut t_6 = rt::room!(FeedbackSource);
                control = TFGraph::NewNode_Node_ptr_b0f1(
                    Self::graph(this),
                    JSOperatorBuilder::Call(
                        JSGraph::javascript(Self::jsgraph(this)),
                        JSCallOrConstructNode::ArityForArgc(4) as usize,
                        {
                            t_5 = CallFrequency::new();
                            &raw const t_5
                        },
                        {
                            t_6 = FeedbackSource::new();
                            &raw const t_6
                        },
                        receiver_mode,
                        speculation_mode::kDisallowSpeculation,
                        call_feedback_relation::kUnrelated,
                    ),
                    call_target,
                    call_receiver,
                    proxy_target,
                    index,
                    value,
                    receiver,
                    feedback,
                    context,
                    call_frame_state,
                    effect,
                    control,
                );
                effect = control;
                call = effect;
            }
        }
        if !if_exceptions.is_null() {
            ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                if_exceptions,
                &mut TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::IfException(Self::common(this)),
                    effect,
                    control,
                ),
            );
            control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                control,
            );
        }
        if KeyedAccessMode::access_mode(keyed_mode) == access_mode::kStore && language_mode == language_mode::kStrict {
            let to_bool = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
                call,
            );
            let check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<False>(
                Self::graph(this),
                SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                to_bool,
                JSGraph::FalseConstant(Self::jsgraph(this)),
            );
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kUnspecified),
                check,
                control,
            );
            control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            );
            let call_runtime = TFGraph::NewNode_Node_ptr_c434(
                Self::graph(this),
                JSOperatorBuilder::CallRuntime_usize(
                    Self::javascript(this),
                    Runtime::kThrowTypeError,
                    3,
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                ),
                JSGraph::ConstantNoHole(Self::jsgraph(this), message_template::kProxyTrapReturnedFalsishFor as f64),
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<InternalizedString>(
                        FactoryBase::<Factory>::internal_set_string_62e8c(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
                index,
                context,
                frame_state,
                effect,
                control,
            );
            if !if_exceptions.is_null() {
                ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
                    if_exceptions,
                    &mut TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::IfException(Self::common(this)),
                        call_runtime,
                        call_runtime,
                    ),
                );
                control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfSuccess(Self::common(this)),
                    call_runtime,
                );
            }
            let throw_node = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Throw(Self::common(this)),
                call_runtime,
                control,
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                throw_node,
            );
            control = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            );
        }
        JSNativeContextSpecialization_ValueEffectControl::new(value, effect, control)
    }

    pub unsafe fn BuildElementAccess(
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        mut value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        context: *mut Node,
        access_info: *const ElementAccessInfo,
        language_mode: LanguageMode,
        keyed_mode: *const KeyedAccessMode,
        if_exceptions: *mut ZoneVector<*mut Node>,
        frame_state: *mut Node,
    ) -> JSNativeContextSpecialization_ValueEffectControl {
        // TODO(bmeurer): We currently specialize based on elements kind. We should
        // also be able to properly support strings and other JSObjects here.
        let elements_kind = ElementAccessInfo::elements_kind(access_info);
        let receiver_maps = ElementAccessInfo::lookup_start_object_maps(access_info);
        if ElementAccessInfo::is_proxy_on_prototype(access_info) {
            return Self::BuildPrototypeProxyElementAccess(
                this,
                receiver,
                index,
                value,
                effect,
                control,
                context,
                access_info,
                language_mode,
                keyed_mode,
                if_exceptions,
                frame_state,
            );
        }
        if IsTypedArrayElementsKind(elements_kind) || IsRabGsabTypedArrayElementsKind(elements_kind) {
            return Self::BuildElementAccessForTypedArrayOrRabGsabTypedArray(
                this,
                receiver,
                index,
                value,
                effect,
                control,
                context,
                elements_kind,
                keyed_mode,
            );
        }
        // Load the elements for the {receiver}.
        let mut elements: *mut Node = {
            let mut t_1 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_1 = AccessBuilder::ForJSObjectElements();
                    &raw const t_1
                }),
                receiver,
                effect,
                control,
            );
            effect
        };
        // Don't try to store to a copy-on-write backing store (unless supported by
        // the store mode).
        if IsAnyStore(KeyedAccessMode::access_mode(keyed_mode))
            && IsSmiOrObjectElementsKind(elements_kind)
            && !StoreModeHandlesCOW(KeyedAccessMode::store_mode(keyed_mode))
        {
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckMaps(
                    Self::simplified(this),
                    Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kNone),
                    ZoneCompactSet::<MapRef>::new_MapRef(JSHeapBroker::fixed_array_map(Self::broker(this))),
                    &FeedbackSource::new(),
                ),
                elements,
                effect,
                control,
            );
        }
        // Check if the {receiver} is a JSArray.
        let receiver_is_jsarray = HasOnlyJSArrayMaps(Self::broker(this), receiver_maps);
        // Load the length of the {receiver}.
        let length: *mut Node = {
            let mut t_2 = rt::room!(FieldAccess);
            let mut t_3 = rt::room!(FieldAccess);
            effect = if receiver_is_jsarray {
                TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_2 = AccessBuilder::ForJSArrayLength_ElementsKind(elements_kind);
                        &raw const t_2
                    }),
                    receiver,
                    effect,
                    control,
                )
            } else {
                TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_3 = AccessBuilder::ForFixedArrayLengthLegacy();
                        &raw const t_3
                    }),
                    elements,
                    effect,
                    control,
                )
            };
            effect
        };
        // Check if we might need to grow the {elements} backing store.
        if !(KeyedAccessMode::IsStore(keyed_mode) && StoreModeCanGrow(KeyedAccessMode::store_mode(keyed_mode))) {
            if KeyedAccessMode::IsLoad(keyed_mode)
                && LoadModeHandlesOOB(KeyedAccessMode::load_mode(keyed_mode))
                && Self::CanTreatHoleAsUndefined(this, receiver_maps)
            {
                // Check that the {index} is a valid array index, we do the actual
                // bounds check below and just skip the store below if it's out of
                // bounds for the {receiver}.
                {
                    let mut t_4 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckBounds(
                            Self::simplified(this),
                            {
                                t_4 = FeedbackSource::new();
                                &raw const t_4
                            },
                            Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                        ),
                        index,
                        JSGraph::ConstantNoHole(Self::jsgraph(this), Smi::kMaxValue as f64),
                        effect,
                        control,
                    );
                    index = effect;
                }
            } else {
                // Check that the {index} is in the valid range for the {receiver}.
                {
                    let mut t_5 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckBounds(
                            Self::simplified(this),
                            {
                                t_5 = FeedbackSource::new();
                                &raw const t_5
                            },
                            Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                        ),
                        index,
                        length,
                        effect,
                        control,
                    );
                    index = effect;
                }
            }
        }
        // Compute the element access.
        let mut element_type = Type::NonInternal();
        let mut element_machine_type = MachineType::AnyTagged();
        if IsDoubleElementsKind(elements_kind) {
            element_type = Type::Number();
            if elements_kind == HOLEY_DOUBLE_ELEMENTS {
                element_type = Type::Union(element_type, Type::Undefined(), TFGraph::zone(Self::graph(this)));
            }
            element_machine_type = MachineType::Float64();
        } else if IsSmiElementsKind(elements_kind) {
            element_type = Type::SignedSmall();
            element_machine_type = MachineType::TaggedSigned();
        }
        let mut element_access = ElementAccess::new_BaseTaggedness(
            kTaggedBase,
            FixedArray::OffsetOfDataStart_FixedArray(),
            element_type,
            element_machine_type,
            kFullWriteBarrier,
        );
        // Access the actual element.
        if KeyedAccessMode::access_mode(keyed_mode) == access_mode::kLoad {
            // Compute the real element access type, which includes the hole in case
            // of holey backing stores.
            if IsHoleyElementsKind(elements_kind) {
                element_access.type_ = Type::Union(element_type, Type::Hole(), TFGraph::zone(Self::graph(this)));
            }
            if elements_kind == HOLEY_ELEMENTS || elements_kind == HOLEY_SMI_ELEMENTS {
                element_access.machine_type = MachineType::AnyTagged();
            }
            // Check if we can return undefined for out-of-bounds loads.
            if LoadModeHandlesOOB(KeyedAccessMode::load_mode(keyed_mode))
                && Self::CanTreatHoleAsUndefined(this, receiver_maps)
            {
                let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                    index,
                    length,
                );
                let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kTrue,
                        branch_semantics::kUnspecified,
                    ),
                    check,
                    control,
                );
                let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
                    branch,
                );
                let mut etrue = effect;
                // Do a real bounds check against {length}. This is in order to
                // protect against a potential typer bug leading to the elimination of
                // the NumberLessThan above.
                if FlagValues::turbo_typer_hardening.to_bool() {
                    {
                        let mut t_6 = rt::room!(FeedbackSource);
                        etrue = TFGraph::NewNode_Node_ptr_7d0a(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckBounds(
                                Self::simplified(this),
                                {
                                    t_6 = FeedbackSource::new();
                                    &raw const t_6
                                },
                                op_or_CheckBoundsFlag(
                                    check_bounds_flag::kConvertStringAndMinusZero,
                                    check_bounds_flag::kAbortOnOutOfBounds,
                                ),
                            ),
                            index,
                            length,
                            etrue,
                            if_true,
                        );
                        index = etrue;
                    }
                }
                // Perform the actual load
                etrue = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), &raw const element_access),
                    elements,
                    index,
                    etrue,
                    if_true,
                );
                let mut vtrue = etrue;
                // Handle loading from holey backing stores correctly by mapping
                // the hole to undefined.
                if elements_kind == HOLEY_ELEMENTS || elements_kind == HOLEY_SMI_ELEMENTS {
                    // Turn the hole into undefined.
                    vtrue = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ConvertTaggedHoleToUndefined(Self::simplified(this)),
                        vtrue,
                    );
                } else if elements_kind == HOLEY_DOUBLE_ELEMENTS {
                    // Return the signaling NaN hole directly if all uses are
                    // truncating.
                    if LoadModeHandlesHoles(KeyedAccessMode::load_mode(keyed_mode)) {
                        vtrue = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::ChangeFloat64OrUndefinedOrHoleToTagged(Self::simplified(this)),
                            vtrue,
                        );
                    } else {
                        {
                            let mut t_7 = rt::room!(FeedbackSource);
                            etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckFloat64Hole(
                                    Self::simplified(this),
                                    check_float64_hole_mode::kAllowReturnHole,
                                    {
                                        t_7 = FeedbackSource::new();
                                        &raw const t_7
                                    },
                                ),
                                vtrue,
                                etrue,
                                if_true,
                            );
                            vtrue = etrue;
                        }
                    }
                }
                let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch,
                );
                let mut efalse = effect;
                // Materialize undefined for out-of-bounds loads.
                let vfalse = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
                control = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 2),
                    if_true,
                    if_false,
                );
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    etrue,
                    efalse,
                    control,
                );
                value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                    vtrue,
                    vfalse,
                    control,
                );
            } else {
                // Perform the actual load.
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), &raw const element_access),
                    elements,
                    index,
                    effect,
                    control,
                );
                value = effect;
                // Handle loading from holey backing stores correctly, by either mapping
                // the hole to undefined if possible, or deoptimizing otherwise.
                if elements_kind == HOLEY_ELEMENTS || elements_kind == HOLEY_SMI_ELEMENTS {
                    // Check if we are allowed to turn the hole into undefined.
                    if Self::CanTreatHoleAsUndefined(this, receiver_maps) {
                        // Turn the hole into undefined.
                        value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::ConvertTaggedHoleToUndefined(Self::simplified(this)),
                            value,
                        );
                    } else {
                        // Bailout if we see the hole.
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckNotTaggedHole(Self::simplified(this)),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                } else if elements_kind == HOLEY_DOUBLE_ELEMENTS {
                    // Perform the hole check on the result.
                    // Check if we are allowed to return the hole directly.
                    if Self::CanTreatHoleAsUndefined(this, receiver_maps) {
                        if LoadModeHandlesHoles(KeyedAccessMode::load_mode(keyed_mode)) {
                            value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::ChangeFloat64OrUndefinedOrHoleToTagged(Self::simplified(
                                    this,
                                )),
                                value,
                            );
                        } else {
                            {
                                let mut t_8 = rt::room!(FeedbackSource);
                                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                    Self::graph(this),
                                    SimplifiedOperatorBuilder::CheckFloat64Hole(
                                        Self::simplified(this),
                                        check_float64_hole_mode::kAllowReturnHole,
                                        {
                                            t_8 = FeedbackSource::new();
                                            &raw const t_8
                                        },
                                    ),
                                    value,
                                    effect,
                                    control,
                                );
                                value = effect;
                            }
                        }
                    } else {
                        {
                            let mut t_9 = rt::room!(FeedbackSource);
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckFloat64Hole(
                                    Self::simplified(this),
                                    check_float64_hole_mode::kNeverReturnHole,
                                    {
                                        t_9 = FeedbackSource::new();
                                        &raw const t_9
                                    },
                                ),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                    }
                }
            }
        } else if KeyedAccessMode::access_mode(keyed_mode) == access_mode::kHas {
            // For packed arrays with NoElementsProctector valid, a bound check
            // is equivalent to HasProperty.
            effect = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::SpeculativeNumberLessThan(
                    Self::simplified(this),
                    number_operation_hint::kSignedSmall,
                ),
                index,
                length,
                effect,
                control,
            );
            value = effect;
            if IsHoleyElementsKind(elements_kind) {
                let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    value,
                    control,
                );
                let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch,
                );
                let mut efalse = effect;
                let vfalse = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
                element_access.type_ = Type::Union(element_type, Type::Hole(), TFGraph::zone(Self::graph(this)));
                if elements_kind == HOLEY_ELEMENTS || elements_kind == HOLEY_SMI_ELEMENTS {
                    element_access.machine_type = MachineType::AnyTagged();
                }
                let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
                    branch,
                );
                let mut etrue = effect;
                let checked: *mut Node = {
                    let mut t_10 = rt::room!(FeedbackSource);
                    etrue = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckBounds(
                            Self::simplified(this),
                            {
                                t_10 = FeedbackSource::new();
                                &raw const t_10
                            },
                            Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                        ),
                        index,
                        length,
                        etrue,
                        if_true,
                    );
                    etrue
                };
                etrue = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadElement(Self::simplified(this), &raw const element_access),
                    elements,
                    checked,
                    etrue,
                    if_true,
                );
                let element = etrue;
                let mut vtrue: *mut Node;
                if Self::CanTreatHoleAsUndefined(this, receiver_maps) {
                    if elements_kind == HOLEY_ELEMENTS || elements_kind == HOLEY_SMI_ELEMENTS {
                        // Check if we are allowed to turn the hole into undefined.
                        // Turn the hole into undefined.
                        vtrue = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Hole>(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                            element,
                            JSGraph::TheHoleConstant(Self::jsgraph(this)),
                        );
                    } else {
                        vtrue = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::NumberIsFloat64Hole(Self::simplified(this)),
                            element,
                        );
                    }
                    // has == !IsHole
                    vtrue = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
                        vtrue,
                    );
                } else {
                    if elements_kind == HOLEY_ELEMENTS || elements_kind == HOLEY_SMI_ELEMENTS {
                        // Bailout if we see the hole.
                        etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckNotTaggedHole(Self::simplified(this)),
                            element,
                            etrue,
                            if_true,
                        );
                    } else {
                        etrue = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckFloat64Hole(
                                Self::simplified(this),
                                check_float64_hole_mode::kNeverReturnHole,
                                &FeedbackSource::new(),
                            ),
                            element,
                            etrue,
                            if_true,
                        );
                    }
                    vtrue = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
                }
                control = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 2),
                    if_true,
                    if_false,
                );
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    etrue,
                    efalse,
                    control,
                );
                value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                    vtrue,
                    vfalse,
                    control,
                );
            }
        } else {
            if IsSmiElementsKind(elements_kind) {
                {
                    let mut t_11 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), {
                            t_11 = FeedbackSource::new();
                            &raw const t_11
                        }),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                }
            } else if IsDoubleElementsKind(elements_kind) {
                if elements_kind == HOLEY_DOUBLE_ELEMENTS {
                    {
                        let mut t_12 = rt::room!(FeedbackSource);
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckNumberOrUndefined(Self::simplified(this), {
                                t_12 = FeedbackSource::new();
                                &raw const t_12
                            }),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                    // Make sure we do not store signalling NaNs other than undefined.
                    value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberSilenceNaN(
                            Self::simplified(this),
                            silence_nan_mode::kPreserveUndefined,
                        ),
                        value,
                    );
                } else {
                    {
                        let mut t_13 = rt::room!(FeedbackSource);
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), {
                                t_13 = FeedbackSource::new();
                                &raw const t_13
                            }),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                    // Make sure we do not store signalling NaNs into double arrays.
                    value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberSilenceNaN(
                            Self::simplified(this),
                            silence_nan_mode::kSilenceUndefined,
                        ),
                        value,
                    );
                }
            }
            // Ensure that copy-on-write backing store is writable.
            if IsSmiOrObjectElementsKind(elements_kind)
                && KeyedAccessMode::store_mode(keyed_mode) == keyed_access_store_mode::kHandleCOW
            {
                effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::EnsureWritableFastElements(Self::simplified(this)),
                    receiver,
                    elements,
                    effect,
                    control,
                );
                elements = effect;
            } else if StoreModeCanGrow(KeyedAccessMode::store_mode(keyed_mode)) {
                // Determine the length of the {elements} backing store.
                let elements_length: *mut Node = {
                    let mut t_14 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                            t_14 = AccessBuilder::ForFixedArrayLengthLegacy();
                            &raw const t_14
                        }),
                        elements,
                        effect,
                        control,
                    );
                    effect
                };
                // Validate the {index} depending on holeyness:
                //
                // For HOLEY_*_ELEMENTS the {index} must not exceed the {elements}
                // backing store capacity plus the maximum allowed gap, as otherwise
                // the (potential) backing store growth would normalize and thus
                // the elements kind of the {receiver} would change to slow mode.
                //
                // For JSArray PACKED_*_ELEMENTS the {index} must be within the range
                // [0,length+1[ to be valid. In case {index} equals {length},
                // the {receiver} will be extended, but kept packed.
                //
                // Non-JSArray PACKED_*_ELEMENTS always grow by adding holes because they
                // lack the magical length property, which requires a map transition.
                // So we can assume that this did not happen if we did not see this map.
                let limit: *mut Node = if IsHoleyElementsKind(elements_kind) {
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                        elements_length,
                        JSGraph::ConstantNoHole(Self::jsgraph(this), JSObject::kMaxGap as f64),
                    )
                } else if receiver_is_jsarray {
                    TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                        length,
                        JSGraph::OneConstant(Self::jsgraph(this)),
                    )
                } else {
                    elements_length
                };
                {
                    let mut t_15 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckBounds(
                            Self::simplified(this),
                            {
                                t_15 = FeedbackSource::new();
                                &raw const t_15
                            },
                            Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                        ),
                        index,
                        limit,
                        effect,
                        control,
                    );
                    index = effect;
                }
                // Grow {elements} backing store if necessary.
                let mode: GrowFastElementsMode = if IsDoubleElementsKind(elements_kind) {
                    grow_fast_elements_mode::kDoubleElements
                } else {
                    grow_fast_elements_mode::kSmiOrObjectElements
                };
                {
                    let mut t_16 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_8d33(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::MaybeGrowFastElements(Self::simplified(this), mode, {
                            t_16 = FeedbackSource::new();
                            &raw const t_16
                        }),
                        receiver,
                        elements,
                        index,
                        elements_length,
                        effect,
                        control,
                    );
                    elements = effect;
                }
                // If we didn't grow {elements}, it might still be COW, in which case we
                // copy it now.
                if IsSmiOrObjectElementsKind(elements_kind)
                    && KeyedAccessMode::store_mode(keyed_mode) == keyed_access_store_mode::kGrowAndHandleCOW
                {
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::EnsureWritableFastElements(Self::simplified(this)),
                        receiver,
                        elements,
                        effect,
                        control,
                    );
                    elements = effect;
                }
                // Also update the "length" property if {receiver} is a JSArray.
                if receiver_is_jsarray {
                    let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                        index,
                        length,
                    );
                    let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kNone,
                            branch_semantics::kUnspecified,
                        ),
                        check,
                        control,
                    );
                    let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfTrue(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfFalse(Self::common(this)),
                        branch,
                    );
                    let mut efalse = effect;
                    // Update the JSArray::length field. Since this is observable,
                    // there must be no other check after this.
                    let new_length = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                        index,
                        JSGraph::OneConstant(Self::jsgraph(this)),
                    );
                    efalse = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreField(
                            Self::simplified(this),
                            &AccessBuilder::ForJSArrayLength_ElementsKind(elements_kind),
                            true,
                        ),
                        receiver,
                        new_length,
                        efalse,
                        if_false,
                    );
                    control = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                }
            }
            // Perform the actual element access.
            effect = TFGraph::NewNode_Node_ptr_6ece(
                Self::graph(this),
                SimplifiedOperatorBuilder::StoreElement(Self::simplified(this), &raw const element_access),
                elements,
                index,
                value,
                effect,
                control,
            );
        }
        JSNativeContextSpecialization_ValueEffectControl::new(value, effect, control)
    }

    pub unsafe fn BuildElementAccessForTypedArrayOrRabGsabTypedArray(
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        mut value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        context: *mut Node,
        elements_kind: ElementsKind,
        keyed_mode: *const KeyedAccessMode,
    ) -> JSNativeContextSpecialization_ValueEffectControl {
        let mut buffer_or_receiver = receiver;
        // Check if we can constant-fold information about the {receiver} (e.g.
        // for asm.js-like code patterns).
        let typed_array = GetTypedArrayConstant(Self::broker(this), receiver);
        let length: *mut Node;
        let base_pointer: *mut Node;
        let external_pointer: *mut Node;
        if typed_array.has_value() && !IsRabGsabTypedArrayElementsKind(elements_kind) {
            if MapRef::elements_kind(&HeapObjectRef::map(
                OptionalRef_ArrowOperatorHelper::<JSTypedArrayRef>::op_arrow(
                    &mut typed_array.compiler_op_arrow_const_bd011(),
                ) as *const HeapObjectRef,
                Self::broker(this),
            )) != elements_kind
            {
                // This case should never be reachable at runtime.
                rt::local!(assembler, JSGraphAssembler);
                {
                    let mut t_2 = rt::room!(
                        JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063
                    );
                    rt::temp!(t_1, __Cr_optional_function_fn_e5b47);
                    JSGraphAssembler::ctor(
                        assembler,
                        Self::broker(this),
                        (*this).jsgraph_,
                        Self::zone(this),
                        branch_semantics::kJS,
                        {
                            __Cr_optional_function_fn_e5b47::__Cr_ctor_Lambda_0_Lambda_ref_389_5bb82(t_1.p(), {
                                t_2 = JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063 { this_: this };
                                &raw mut t_2
                            });
                            t_1.live()
                        },
                        false,
                    );
                }
                let _assembler = rt::guard(assembler);
                GraphAssembler::InitializeEffectControl(assembler as *mut GraphAssembler, effect, control);
                GraphAssembler::Unreachable(assembler as *mut GraphAssembler);
                Self::ReleaseEffectAndControlFromAssembler(this, assembler);
                let dead = MachineGraph::Dead((*this).jsgraph_ as *mut MachineGraph);
                return JSNativeContextSpecialization_ValueEffectControl::new(dead, dead, dead);
            } else {
                length = JSGraph::ConstantNoHole(
                    Self::jsgraph(this),
                    JSTypedArrayRef::byte_length(OptionalRef_ArrowOperatorHelper::<JSTypedArrayRef>::op_arrow(
                        &mut typed_array.compiler_op_arrow_const_bd011(),
                    ))
                    .wrapping_shr(ElementsKindToShiftSize(elements_kind) as u32) as f64,
                );
                // Load the (known) data pointer for the {receiver} and set
                // {base_pointer} and {external_pointer} to the values that will allow
                // to generate typed element accesses using the known data pointer. The
                // data pointer might be invalid if the {buffer} was detached, so we
                // need to make sure that any access is properly guarded.
                base_pointer = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
                external_pointer = MachineGraph::PointerConstant_void(
                    Self::jsgraph(this) as *mut MachineGraph,
                    JSTypedArrayRef::data_ptr(OptionalRef_ArrowOperatorHelper::<JSTypedArrayRef>::op_arrow(
                        &mut typed_array.compiler_op_arrow_const_bd011(),
                    )),
                );
            }
        } else {
            // Load the {receiver}s length.
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t_4 = rt::room!(
                    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085
                );
                rt::temp!(t_3, __Cr_optional_function_fn_e5b47);
                JSGraphAssembler::ctor(
                    assembler,
                    Self::broker(this),
                    (*this).jsgraph_,
                    Self::zone(this),
                    branch_semantics::kJS,
                    {
                        __Cr_optional_function_fn_e5b47::__Cr_ctor_Lambda_0_Lambda_ref_389_2e62a(t_3.p(), {
                            t_4 = JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085 { this_: this };
                            &raw mut t_4
                        });
                        t_3.live()
                    },
                    false,
                );
            }
            let _assembler_2 = rt::guard(assembler);
            GraphAssembler::InitializeEffectControl(assembler as *mut GraphAssembler, effect, control);
            {
                let mut t_6 = rt::room!([ElementsKind; 1]);
                rt::temp!(t_5, set_u8);
                length = JSGraphAssembler::TypedArrayLength(
                    assembler,
                    TNode::<JSTypedArray>::UncheckedCast(receiver),
                    {
                        set_u8::ctor_initializer_list_ElementsKind(
                            t_5.p(),
                            initializer_list::<u8> {
                                __begin_: {
                                    t_6 = [elements_kind];
                                    &raw const t_6
                                } as *const ElementsKind,
                                __size_: 1,
                            },
                            rt::zeroed!(__Cr_less_755af<u8>),
                        );
                        t_5.live()
                    },
                    TNode::<Context>::UncheckedCast(context),
                )
                .to_Node_ptr();
            }
            let mut t_8 = Self::ReleaseEffectAndControlFromAssembler(this, assembler);
            tuple_Node_ptr_ref_Node_ptr_ref::__Cr_op_assign_Node_ptr_Node_ptr_0_pair_Node_ptr_Node_ptr_ref_924_e7b3a(
                &mut tie_Node_ptr_Node_ptr(&raw mut effect, &raw mut control),
                &raw mut t_8,
            );
            // Load the base pointer for the {receiver}. This will always be Smi
            // zero unless we allow on-heap TypedArrays, which is only the case
            // for Chrome. Node and Electron both set this limit to 0. Setting
            // the base to Smi zero here allows the MachineLoweringReducer to
            // optimize away the tricky part of the access later.
            if JSTypedArray::kMaxSizeInHeap == 0 {
                base_pointer = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
            } else {
                {
                    let mut t_9 = rt::room!(FieldAccess);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                            t_9 = AccessBuilder::ForJSTypedArrayBasePointer();
                            &raw const t_9
                        }),
                        receiver,
                        effect,
                        control,
                    );
                    base_pointer = effect;
                }
            }
            // Load the external pointer for the {receiver}.
            {
                let mut t_10 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_10 = AccessBuilder::ForJSTypedArrayExternalPointer();
                        &raw const t_10
                    }),
                    receiver,
                    effect,
                    control,
                );
                external_pointer = effect;
            }
        }
        // See if we can skip the detaching check.
        let is_store = KeyedAccessMode::IsStore(keyed_mode);
        let depend_on_detaching =
            CompilationDependencies::DependOnArrayBufferDetachingProtector(Self::dependencies(this));
        let depend_on_mutable: bool = if is_store {
            CompilationDependencies::DependOnArrayBufferMutableProtector(Self::dependencies(this))
        } else {
            true
        };
        if !depend_on_mutable || !depend_on_detaching {
            // Load the buffer for the {receiver}.
            let buffer: *mut Node = {
                let mut t_11 = rt::room!(FieldAccess);
                if typed_array.has_value() {
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        JSTypedArrayRef::buffer(
                            OptionalRef_ArrowOperatorHelper::<JSTypedArrayRef>::op_arrow(
                                &mut typed_array.compiler_op_arrow_const_bd011(),
                            ),
                            Self::broker(this),
                        )
                        .base,
                        Self::broker(this),
                    )
                } else {
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                            t_11 = AccessBuilder::ForJSArrayBufferViewBuffer();
                            &raw const t_11
                        }),
                        receiver,
                        effect,
                        control,
                    );
                    effect
                }
            };
            // Deopt if the {buffer} was detached or immutable.
            // Note: A detached buffer leads to megamorphic feedback.
            let buffer_bit_field: *mut Node = {
                let mut t_12 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_12 = AccessBuilder::ForJSArrayBufferBitField();
                        &raw const t_12
                    }),
                    buffer,
                    effect,
                    control,
                );
                effect
            };
            let mut check = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                    buffer_bit_field,
                    JSGraph::ConstantNoHole(
                        Self::jsgraph(this),
                        JSArrayBuffer::NotValidMask(if is_store {
                            typed_array_access_mode::kWrite
                        } else {
                            typed_array_access_mode::kRead
                        }) as f64,
                    ),
                ),
                JSGraph::ZeroConstant(Self::jsgraph(this)),
            );
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kArrayBufferWasDetached,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
            // Retain the {buffer} instead of {receiver} to reduce live ranges, unless
            // {receiver} is a constant JSTypedArray (which must stay retained too).
            if !typed_array.has_value() {
                buffer_or_receiver = buffer;
            }
        }
        let mut check = TNode::<BoolT>::new();
        let situation: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Situation =
            if (KeyedAccessMode::IsLoad(keyed_mode) && LoadModeHandlesOOB(KeyedAccessMode::load_mode(keyed_mode)))
                || (KeyedAccessMode::IsStore(keyed_mode)
                    && StoreModeIgnoresTypeArrayOOB(KeyedAccessMode::store_mode(keyed_mode)))
            {
                // Only check that the {index} is in SignedSmall range. We do the actual
                // bounds check below and just skip the property access if it's out of
                // bounds for the {receiver}.
                {
                    let mut t_13 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), {
                            t_13 = FeedbackSource::new();
                            &raw const t_13
                        }),
                        index,
                        effect,
                        control,
                    );
                    index = effect;
                }
                let compare_length = TNode::<Boolean>::UncheckedCast(TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                    index,
                    length,
                ));
                rt::local!(assembler, JSGraphAssembler);
                {
                    let mut t_15 = rt::room!(
                        JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169
                    );
                    rt::temp!(t_14, __Cr_optional_function_fn_e5b47);
                    JSGraphAssembler::ctor(
                        assembler,
                        Self::broker(this),
                        (*this).jsgraph_,
                        Self::zone(this),
                        branch_semantics::kJS,
                        {
                            __Cr_optional_function_fn_e5b47::__Cr_ctor_Lambda_0_Lambda_ref_389_da5a4(t_14.p(), {
                                t_15 = JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169 { this_: this };
                                &raw mut t_15
                            });
                            t_14.live()
                        },
                        false,
                    );
                }
                let _assembler_3 = rt::guard(assembler);
                GraphAssembler::InitializeEffectControl(assembler as *mut GraphAssembler, effect, control);
                let check_less_than_length =
                    JSGraphAssembler::EnterMachineGraph::<Boolean, BoolT>(assembler, compare_length, UseInfo::Bool());
                let index_int32 = JSGraphAssembler::EnterMachineGraph::<Smi, Int32T>(
                    assembler,
                    TNode::<Smi>::UncheckedCast(index),
                    UseInfo::TruncatingWord32(),
                );
                let check_non_negative = GraphAssembler::Int32LessThanOrEqual(
                    assembler as *mut GraphAssembler,
                    SloppyTNode::<Int32T>::new(GraphAssembler::Int32Constant(assembler as *mut GraphAssembler, 0)),
                    SloppyTNode::<Int32T>::internal_new_T_456_79adf(index_int32),
                );
                check = TNode::<BoolT>::UncheckedCast(
                    GraphAssembler::Word32And(
                        assembler as *mut GraphAssembler,
                        SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(check_less_than_length),
                        SloppyTNode::<Word32T>::internal_new_T_456_7f2cd::<BoolT>(check_non_negative),
                    )
                    .to_Node_ptr(),
                );
                let mut t_17 = Self::ReleaseEffectAndControlFromAssembler(this, assembler);
                tuple_Node_ptr_ref_Node_ptr_ref::__Cr_op_assign_Node_ptr_Node_ptr_0_pair_Node_ptr_Node_ptr_ref_924_e7b3a(&mut tie_Node_ptr_Node_ptr(&raw mut effect, &raw mut control), &raw mut t_17);
                kHandleOOB_SmiAndRangeCheckComputed
            } else {
                // Check that the {index} is in the valid range for the {receiver}.
                {
                    let mut t_18 = rt::room!(FeedbackSource);
                    effect = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckBounds(
                            Self::simplified(this),
                            {
                                t_18 = FeedbackSource::new();
                                &raw const t_18
                            },
                            op_or_CheckBoundsFlag(
                                check_bounds_flag::kConvertStringAndMinusZero,
                                check_bounds_flag::kAllow64BitBounds,
                            ),
                        ),
                        index,
                        length,
                        effect,
                        control,
                    );
                    index = effect;
                }
                kBoundsCheckDone
            };
        // Access the actual element.
        let external_array_type = GetArrayTypeFromElementsKind(elements_kind);
        match KeyedAccessMode::access_mode(keyed_mode) {
            access_mode::kLoad => {
                // Check if we can return undefined for out-of-bounds loads.
                if situation == kHandleOOB_SmiAndRangeCheckComputed {
                    let branch = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<BoolT>(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kTrue,
                            branch_semantics::kMachine,
                        ),
                        check,
                        control,
                    );
                    let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfTrue(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the NumberLessThan above.
                    if FlagValues::turbo_typer_hardening.to_bool() {
                        {
                            let mut t_19 = rt::room!(FeedbackSource);
                            etrue = TFGraph::NewNode_Node_ptr_7d0a(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckBounds(
                                    Self::simplified(this),
                                    {
                                        t_19 = FeedbackSource::new();
                                        &raw const t_19
                                    },
                                    base_op_or_T_T_62dcf(
                                        op_or_CheckBoundsFlag(
                                            check_bounds_flag::kConvertStringAndMinusZero,
                                            check_bounds_flag::kAbortOnOutOfBounds,
                                        ),
                                        check_bounds_flag::kAllow64BitBounds,
                                    ),
                                ),
                                index,
                                length,
                                etrue,
                                if_true,
                            );
                            index = etrue;
                        }
                    }
                    // Perform the actual load
                    etrue = TFGraph::NewNode_Node_ptr_8d33(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadTypedElement(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        etrue,
                        if_true,
                    );
                    let vtrue = etrue;
                    let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfFalse(Self::common(this)),
                        branch,
                    );
                    let efalse = effect;
                    // Materialize undefined for out-of-bounds loads.
                    let vfalse = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
                    control = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                    value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                        vtrue,
                        vfalse,
                        control,
                    );
                } else {
                    effect = TFGraph::NewNode_Node_ptr_8d33(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadTypedElement(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        effect,
                        control,
                    );
                    value = effect;
                }
            }
            access_mode::kStoreInLiteral | access_mode::kDefine => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            access_mode::kStore => {
                if external_array_type == kExternalBigInt64Array || external_array_type == kExternalBigUint64Array {
                    {
                        let mut t_20 = rt::room!(FeedbackSource);
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::SpeculativeToBigInt(
                                Self::simplified(this),
                                big_int_operation_hint::kBigInt,
                                {
                                    t_20 = FeedbackSource::new();
                                    &raw const t_20
                                },
                            ),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                } else {
                    // Ensure that the {value} is actually a Number or an Oddball,
                    // and truncate it to a Number appropriately.
                    // TODO(panq): Eliminate the deopt loop introduced by the speculation.
                    {
                        let mut t_21 = rt::room!(FeedbackSource);
                        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::SpeculativeToNumber(
                                Self::simplified(this),
                                number_operation_hint::kNumberOrOddball,
                                {
                                    t_21 = FeedbackSource::new();
                                    &raw const t_21
                                },
                            ),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                }
                // Introduce the appropriate truncation for {value}. Currently we
                // only need to do this for ClamedUint8Array {receiver}s, as the
                // other truncations are implicit in the StoreTypedElement, but we
                // might want to change that at some point.
                if external_array_type == kExternalUint8ClampedArray {
                    value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberToUint8Clamped(Self::simplified(this)),
                        value,
                    );
                }
                if situation == kHandleOOB_SmiAndRangeCheckComputed {
                    let branch = TFGraph::NewNode_Operator_ptr_T_Node_ptr_70::<BoolT>(
                        Self::graph(this),
                        CommonOperatorBuilder::Branch(
                            Self::common(this),
                            branch_hint::kTrue,
                            branch_semantics::kMachine,
                        ),
                        check,
                        control,
                    );
                    let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfTrue(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the NumberLessThan above.
                    if FlagValues::turbo_typer_hardening.to_bool() {
                        {
                            let mut t_22 = rt::room!(FeedbackSource);
                            etrue = TFGraph::NewNode_Node_ptr_7d0a(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::CheckBounds(
                                    Self::simplified(this),
                                    {
                                        t_22 = FeedbackSource::new();
                                        &raw const t_22
                                    },
                                    base_op_or_T_T_62dcf(
                                        op_or_CheckBoundsFlag(
                                            check_bounds_flag::kConvertStringAndMinusZero,
                                            check_bounds_flag::kAbortOnOutOfBounds,
                                        ),
                                        check_bounds_flag::kAllow64BitBounds,
                                    ),
                                ),
                                index,
                                length,
                                etrue,
                                if_true,
                            );
                            index = etrue;
                        }
                    }
                    // Perform the actual store.
                    etrue = TFGraph::NewNode_Node_ptr_c434(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreTypedElement(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        value,
                        etrue,
                        if_true,
                    );
                    let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        CommonOperatorBuilder::IfFalse(Self::common(this)),
                        branch,
                    );
                    let efalse = effect;
                    control = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                } else {
                    effect = TFGraph::NewNode_Node_ptr_c434(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::StoreTypedElement(
                            Self::simplified(this),
                            &raw const external_array_type,
                        ),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        value,
                        effect,
                        control,
                    );
                }
            }
            access_mode::kHas => {
                if situation == kHandleOOB_SmiAndRangeCheckComputed {
                    rt::local!(assembler, JSGraphAssembler);
                    {
                        let mut t_24 = rt::room!(JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336);
                        rt::temp!(t_23, __Cr_optional_function_fn_e5b47);
                        JSGraphAssembler::ctor(
                            assembler,
                            Self::broker(this),
                            (*this).jsgraph_,
                            Self::zone(this),
                            branch_semantics::kJS,
                            {
                                __Cr_optional_function_fn_e5b47::__Cr_ctor_Lambda_0_Lambda_ref_389_55f60(t_23.p(), {
                                    t_24 = JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336 { this_: this };
                                    &raw mut t_24
                                });
                                t_23.live()
                            },
                            false,
                        );
                    }
                    let _assembler_4 = rt::guard(assembler);
                    GraphAssembler::InitializeEffectControl(assembler as *mut GraphAssembler, effect, control);
                    {
                        rt::temp!(t_25, JSGraphAssembler_IfBuilder1<Boolean, Word32T>);
                        rt::temp!(t_26, __Cr_function_7c2b3<TNode<Boolean>>);
                        rt::temp!(t_27, __Cr_function_7c2b3<TNode<Boolean>>);
                        JSGraphAssembler::MachineSelectIf_Boolean(
                            t_25.p(),
                            assembler,
                            TNode::<Word32T>::new_T::<BoolT>(check),
                        );
                        value = JSGraphAssembler_IfBuilder1::<Boolean, Word32T>::compiler_Value_74523::<{ PhiMachineRepresentationOf_Boolean }>(JSGraphAssembler_IfBuilder1::<Boolean, Word32T>::ExpectTrue(JSGraphAssembler_IfBuilder1::<Boolean, Word32T>::compiler_Else_function_fn_ref_de61a(JSGraphAssembler_IfBuilder1::<Boolean, Word32T>::compiler_Then_function_fn_ref_22d94(t_25.live(), {
                            __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_ctor_Lambda_void_Lambda_647_615c8(t_26.p(), JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339 { assembler });
                            t_26.live()
                        }), {
                            __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_ctor_Lambda_void_Lambda_647_b8e5d(t_27.p(), JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340 { assembler });
                            t_27.live()
                        }))).to_Node_ptr();
                    }
                    let mut t_29 = Self::ReleaseEffectAndControlFromAssembler(this, assembler);
                    tuple_Node_ptr_ref_Node_ptr_ref::__Cr_op_assign_Node_ptr_Node_ptr_0_pair_Node_ptr_Node_ptr_ref_924_e7b3a(&mut tie_Node_ptr_Node_ptr(&raw mut effect, &raw mut control), &raw mut t_29);
                } else {
                    // For has-property on a typed array, all we need is a bounds check.
                    value = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
                }
            }
            _ => {}
        }
        JSNativeContextSpecialization_ValueEffectControl::new(value, effect, control)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063 {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::Revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085 {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::Revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

pub type JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Situation = u32;
pub const kBoundsCheckDone: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Situation =
    0;
pub const kHandleOOB_SmiAndRangeCheckComputed:
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Situation = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169 {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::Revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336 {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::Revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339 {
    pub assembler: *mut JSGraphAssembler,
}

impl JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Boolean> { JSGraphAssembler::TrueConstant((*this).assembler) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340 {
    pub assembler: *mut JSGraphAssembler,
}

impl JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Boolean> { JSGraphAssembler::FalseConstant((*this).assembler) }
}

impl JSNativeContextSpecialization {
    pub unsafe fn BuildIndexedStringLoad(
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        length: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        load_mode: KeyedAccessLoadMode,
    ) -> *mut Node {
        if LoadModeHandlesOOB(load_mode)
            && CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this))
        {
            // Ensure that the {index} is a valid String length.
            {
                let mut t_1 = rt::room!(FeedbackSource);
                *effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        {
                            t_1 = FeedbackSource::new();
                            &raw const t_1
                        },
                        Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                    ),
                    index,
                    JSGraph::ConstantNoHole(Self::jsgraph(this), String_::kMaxLength as f64),
                    *effect,
                    *control,
                );
                index = *effect;
            }
            // Load the single character string from {receiver} or yield
            // undefined if the {index} is not within the valid bounds.
            let check = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                index,
                length,
            );
            let branch = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kUnspecified),
                check,
                *control,
            );
            let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfTrue(Self::common(this)),
                branch,
            );
            // Do a real bounds check against {length}. This is in order to protect
            // against a potential typer bug leading to the elimination of the
            // NumberLessThan above.
            let mut etrue = *effect;
            if FlagValues::turbo_typer_hardening.to_bool() {
                {
                    let mut t_2 = rt::room!(FeedbackSource);
                    index = TFGraph::NewNode_Node_ptr_7d0a(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckBounds(
                            Self::simplified(this),
                            {
                                t_2 = FeedbackSource::new();
                                &raw const t_2
                            },
                            op_or_CheckBoundsFlag(
                                check_bounds_flag::kConvertStringAndMinusZero,
                                check_bounds_flag::kAbortOnOutOfBounds,
                            ),
                        ),
                        index,
                        length,
                        etrue,
                        if_true,
                    );
                    etrue = index;
                }
            }
            etrue = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringCharCodeAt(Self::simplified(this)),
                receiver,
                index,
                etrue,
                if_true,
            );
            let mut vtrue = etrue;
            vtrue = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringFromSingleCharCode(Self::simplified(this)),
                vtrue,
            );
            let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfFalse(Self::common(this)),
                branch,
            );
            let vfalse = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            *control = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Merge(Self::common(this), 2),
                if_true,
                if_false,
            );
            *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                etrue,
                *effect,
                *control,
            );
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, 2),
                vtrue,
                vfalse,
                *control,
            )
        } else {
            // Ensure that {index} is less than {receiver} length.
            {
                let mut t_3 = rt::room!(FeedbackSource);
                *effect = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        {
                            t_3 = FeedbackSource::new();
                            &raw const t_3
                        },
                        Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                    ),
                    index,
                    length,
                    *effect,
                    *control,
                );
                index = *effect;
            }
            // Return the character from the {receiver} as single character string.
            *effect = TFGraph::NewNode_Node_ptr_7d0a(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringCharCodeAt(Self::simplified(this)),
                receiver,
                index,
                *effect,
                *control,
            );
            let mut value = *effect;
            value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::StringFromSingleCharCode(Self::simplified(this)),
                value,
            );
            value
        }
    }

    pub unsafe fn BuildExtendPropertiesBackingStore(
        this: *mut Self,
        map: MapRef,
        properties: *mut Node,
        mut effect: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let offset = MapRef::NextFreeFieldStorageLocation(&raw const map);
        let length =
            (offset.offset_in_words as i32).wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray() / kTaggedSize);
        let _cmp = CmpGEImpl_i32_i32(length, 0);
        rt::check!(_cmp, V8_Fatal, c"length >= 0");
        let new_length = length.wrapping_add(JSObject::kFieldsAdded);
        // Find the descriptor index corresponding to the first out-of-object
        // property.
        let descs = MapRef::instance_descriptors(&raw const map, Self::broker(this));
        let mut first_out_of_object_descriptor =
            InternalIndex::new(MapRef::GetInObjectProperties(&raw const map) as usize);
        let number_of_descriptors = InternalIndex::new(DescriptorArray::number_of_descriptors(
            DescriptorArrayRef::object(&raw const descs).internal_op_arrow_const_e867b().op_arrow(),
        ) as usize);
        let mut i = first_out_of_object_descriptor;
        'outer: while i.op_lt(number_of_descriptors) {
            'next: {
                let mut details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, i);
                // Skip over non-field properties.
                if details.location() != property_location::kField {
                    break 'next;
                }
                // Skip over in-object fields.
                // TODO(leszeks): We could make this smarter, like a binary search.
                if details.is_in_object() {
                    break 'next;
                }
                first_out_of_object_descriptor = i;
                break 'outer;
            }
            InternalIndex::op_inc(&raw mut i);
        }
        // Collect the field values from the {properties}.
        let mut values = ZoneVector_pair_Node_ptr_Representation::new(Self::zone(this));
        ZoneVector_pair_Node_ptr_Representation::internal_reserve_usize_6018d(&raw mut values, new_length as usize);
        // Walk the property descriptors alongside the property values, to make
        // sure to get and store them with the right machine type.
        let mut descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < length {
            let mut details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, descriptor);
            while details.location() != property_location::kField {
                InternalIndex::op_inc(&raw mut descriptor);
                details = DescriptorArrayRef::GetPropertyDetails(&raw const descs, descriptor);
            }
            let repr = details.representation();
            let field_owner_map = MapRef::FindFieldOwner(&raw const map, Self::broker(this), descriptor);
            CompilationDependencies::DependOnFieldRepresentation(
                Self::dependencies(this),
                map,
                field_owner_map,
                descriptor,
                repr,
            );
            let value: *mut Node = {
                let mut t_1 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_1 = AccessBuilder::ForPropertyArraySlot(i, repr, false);
                        &raw const t_1
                    }),
                    properties,
                    effect,
                    control,
                );
                effect
            };
            ZoneVector_pair_Node_ptr_Representation::internal_push_back_T_687cb(
                &raw mut values,
                &mut pair::<*mut Node, Representation>::__Cr_new_T_T_155_a811d(value, repr),
            );
            i = i.wrapping_add(1);
            InternalIndex::op_inc(&raw mut descriptor);
        }
        // Initialize the new fields to undefined.
        for _ in 0..JSObject::kFieldsAdded {
            ZoneVector_pair_Node_ptr_Representation::internal_push_back_T_687cb(
                &raw mut values,
                &mut pair::<*mut Node, Representation>::new_TNode_Undefined_Representation_0(
                    JSGraph::UndefinedConstant(Self::jsgraph(this)),
                    Representation::Tagged(),
                ),
            );
        }
        // Compute new length and hash.
        let mut hash: *mut Node;
        if length == 0 {
            hash = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kTaggedSigned,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
                    properties,
                ),
                properties,
                JSGraph::SmiConstant(Self::jsgraph(this), PropertyArray::kNoHashSentinel),
            );
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), Type::SignedSmall()),
                hash,
                effect,
                control,
            );
            hash = effect;
            hash = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberShiftLeft(Self::simplified(this)),
                hash,
                JSGraph::ConstantNoHole(Self::jsgraph(this), base_kShift_f0bc7 as f64),
            );
        } else {
            {
                let mut t_2 = rt::room!(FieldAccess);
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_2 = AccessBuilder::ForPropertyArrayLengthAndHash();
                        &raw const t_2
                    }),
                    properties,
                    effect,
                    control,
                );
                hash = effect;
            }
            hash = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                hash,
                JSGraph::ConstantNoHole(Self::jsgraph(this), BitField_i32_10_20::base_kMask_7f76e as f64),
            );
        }
        let mut new_length_and_hash = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NumberBitwiseOr(Self::simplified(this)),
            JSGraph::ConstantNoHole(Self::jsgraph(this), new_length as f64),
            hash,
        );
        // TDOO(jarin): Fix the typer to infer tighter bound for NumberBitwiseOr.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::SignedSmall()),
            new_length_and_hash,
            effect,
            control,
        );
        new_length_and_hash = effect;
        // Allocate and initialize the new properties.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            PropertyArray::SizeFor(new_length),
            allocation_type::kYoung,
            Type::OtherInternal(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            JSGraph::PropertyArrayMapConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForPropertyArrayLengthAndHash(), new_length_and_hash);
        for i in 0..new_length {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForPropertyArraySlot(
                    i,
                    (*ZoneVector_pair_Node_ptr_Representation::op_index(&raw mut values, i as usize)).second,
                    false,
                ),
                (*ZoneVector_pair_Node_ptr_Representation::op_index(&raw mut values, i as usize)).first,
            );
        }
        AllocationBuilder::Finish(&raw mut a)
    }

    pub unsafe fn BuildCheckEqualsName(
        this: *mut Self,
        name: NameRef,
        value: *mut Node,
        mut effect: *mut Node,
        control: *mut Control,
    ) -> *mut Node {
        if ObjectRef::IsSymbol(&raw const name.base.base) {
            // CheckEqualsSymbol is really just a TaggedEqual and will just return false
            // if {value} is not a Symbol.
            TFGraph::NewNode_Node_ptr_5eb4(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckEqualsSymbol(Self::simplified(this)),
                JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), name.base.base, Self::broker(this)),
                value,
                effect,
                *control,
            )
        } else {
            let b = Self::broker(this);
            let mut expected_primitive: *mut Node = std::ptr::null_mut::<Node>();
            if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::undefined_string(b).base.base.base.base) {
                expected_primitive = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            } else if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::null_string(b).base.base.base.base) {
                expected_primitive = JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr();
            } else if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::true_string(b).base.base.base.base) {
                expected_primitive = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
            } else if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::false_string(b).base.base.base.base) {
                expected_primitive = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            }
            if !expected_primitive.is_null() {
                let cond = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    value,
                    expected_primitive,
                );
                let branch = TFGraph::NewNode_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::Branch(
                        Self::common(this),
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    cond,
                    *control,
                );
                let if_true = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfTrue(Self::common(this)),
                    branch,
                );
                let etrue = effect;
                let if_false = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::IfFalse(Self::common(this)),
                    branch,
                );
                let mut efalse = effect;
                efalse = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckString(Self::simplified(this), &FeedbackSource::new()),
                    value,
                    efalse,
                    if_false,
                );
                let check_false = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckEqualsInternalizedString(Self::simplified(this)),
                    JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), name.base.base, Self::broker(this)),
                    value,
                    efalse,
                    if_false,
                );
                *control = Control::new(TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Merge(Self::common(this), 2),
                    if_true,
                    if_false,
                ));
                TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                    Self::graph(this),
                    CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
                    etrue,
                    check_false,
                    *control,
                )
            } else {
                effect = TFGraph::NewNode_Node_ptr_Node_ptr_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckString(Self::simplified(this), &FeedbackSource::new()),
                    value,
                    effect,
                    *control,
                );
                TFGraph::NewNode_Node_ptr_5eb4(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckEqualsInternalizedString(Self::simplified(this)),
                    JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), name.base.base, Self::broker(this)),
                    value,
                    effect,
                    *control,
                )
            }
        }
    }

    pub unsafe fn CanTreatHoleAsUndefined(this: *mut Self, receiver_maps: *const ZoneVector<MapRef>) -> bool {
        // Check if all {receiver_maps} have one of the initial Array.prototype
        // or Object.prototype objects as their prototype (in any of the current
        // native contexts, as the global Array protector works isolate-wide).
        for receiver_map in
            rt::values(ZoneVector::<MapRef>::begin_const(receiver_maps), ZoneVector::<MapRef>::end_const(receiver_maps))
        {
            let receiver_prototype = MapRef::prototype(&raw const receiver_map, Self::broker(this)).base;
            if !ObjectRef::IsJSObject(&raw const receiver_prototype)
                || !JSObjectRef::IsArrayOrObjectPrototype(
                    &ObjectRef::AsJSObject(&raw const receiver_prototype),
                    Self::broker(this),
                )
            {
                return false;
            }
        }
        // Check if the array prototype chain is intact.
        CompilationDependencies::DependOnNoElementsProtector(Self::dependencies(this))
    }

    pub unsafe fn InferMaps(
        this: *const Self,
        object: *mut Node,
        effect: Effect,
        maps: *mut ZoneVector<MapRef>,
    ) -> bool {
        let mut map_set = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::InferMapsUnsafe(Self::broker(this), object, effect, &raw mut map_set);
        if result == NodeProperties::kReliableMaps {
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const map_set);
            let end_1 = ZoneCompactSet::<MapRef>::end(&raw const map_set);
            while begin_1.op_ne(end_1) {
                let map = begin_1.op_deref();
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(maps, &raw const map);
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            return true;
        } else if result == NodeProperties::kUnreliableMaps {
            // For untrusted maps, we can still use the information
            // if the maps are stable.
            let mut begin_2 = ZoneCompactSet::<MapRef>::begin(&raw const map_set);
            let end_2 = ZoneCompactSet::<MapRef>::end(&raw const map_set);
            while begin_2.op_ne(end_2) {
                let map = begin_2.op_deref();
                if !MapRef::is_stable(&raw const map) {
                    return false;
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_2);
            }
            let mut begin_3 = ZoneCompactSet::<MapRef>::begin(&raw const map_set);
            let end_3 = ZoneCompactSet::<MapRef>::end(&raw const map_set);
            while begin_3.op_ne(end_3) {
                let map = begin_3.op_deref();
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(maps, &raw const map);
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_3);
            }
            return true;
        }
        false
    }

    pub unsafe fn InferRootMap(this: *const Self, object: *mut Node) -> OptionalRef<MapRef> {
        let m = HeapObjectMatcher::new(object);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let map = HeapObjectRef::map(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)), Self::broker(this));
            return OptionalRef::<MapRef>::new_MapRef(MapRef::FindRootMap(&raw const map, Self::broker(this)));
        } else if m.base.base.IsJSCreate() {
            let initial_map = NodeProperties::GetJSCreateMap(Self::broker(this), object);
            if initial_map.has_value() {
                return OptionalRef::<MapRef>::new_MapRef(initial_map.compiler_op_deref_const_071cb());
            }
        }
        OptionalRef::<MapRef>::new_nullopt_t(nullopt)
    }

    pub unsafe fn BuildLoadPrototypeFromObject(
        this: *mut Self,
        object: *mut Node,
        mut effect: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let map: *mut Node = {
            let mut t_1 = rt::room!(FieldAccess);
            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                    t_1 = AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    );
                    &raw const t_1
                }),
                object,
                effect,
                control,
            );
            effect
        };
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForMapPrototype()),
            map,
            effect,
            control,
        )
    }

    pub unsafe fn ReleaseEffectAndControlFromAssembler(
        this: *mut Self,
        gasm: *mut JSGraphAssembler,
    ) -> pair<*mut Node, *mut Node> {
        let catch_scope = JSGraphAssembler::catch_scope(gasm);
        if JSGraphAssembler_CatchScope::has_handler(catch_scope)
            && JSGraphAssembler_CatchScope::has_exceptional_control_flow(catch_scope)
        {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
            let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
            JSGraphAssembler_CatchScope::MergeExceptionalPaths(
                JSGraphAssembler::catch_scope(gasm),
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                JSGraphAssembler::outermost_handler(gasm),
                handler_exception.to_Node_ptr(),
                handler_effect.base.to_Node_ptr(),
                handler_control.base.to_Node_ptr(),
            );
        }
        pair::<*mut Node, *mut Node>::new_Effect_Control_0(
            GraphAssembler::effect(gasm as *const GraphAssembler),
            GraphAssembler::control(gasm as *const GraphAssembler),
        )
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(Self::isolate(this)) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript(Self::jsgraph(this)) }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

// Specializes a given JSGraph to a given native context, potentially constant
// folding some {LoadGlobal} nodes or strength reducing some {StoreGlobal}
// nodes.  And also specializes {LoadNamed} and {SetNamedProperty} nodes
// according to type feedback (if available).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub flags_: Flags<u32, u32>,
    pub global_object_: Handle<JSGlobalObject>,
    pub global_proxy_: Handle<JSGlobalProxy>,
    pub zone_: *mut Zone,
    pub shared_zone_: *mut Zone,
    pub type_cache_: *const TypeCache,
    pub created_strings_: ZoneUnorderedSet_Handle_String__hash_equal_to,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_vtable {
    pub destroy: unsafe fn(*mut JSNativeContextSpecialization),
    pub delete: unsafe fn(*mut JSNativeContextSpecialization),
    pub reducer_name: unsafe fn(*const JSNativeContextSpecialization) -> *const i8,
    pub Finalize: unsafe fn(*mut JSNativeContextSpecialization),
    pub Reduce: unsafe fn(*mut JSNativeContextSpecialization, *mut Node) -> Reduction,
}

impl rt::Destroy for JSNativeContextSpecialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSNativeContextSpecialization) { JSNativeContextSpecialization::dtor(this) }
}

pub static JSNativeContextSpecialization_VTABLE: rt::Const<(rt::VTable<JSNativeContextSpecialization_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSNativeContextSpecialization_vtable {
            destroy: JSNativeContextSpecialization::dtor,
            delete: |p0| unsafe {
                JSNativeContextSpecialization::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSNativeContextSpecialization::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: JSNativeContextSpecialization::Reduce,
        },
    },));

impl JSNativeContextSpecialization {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedSet_Handle_String__hash_equal_to::dtor(&raw mut (*this).created_strings_);
        AdvancedReducer::dtor(this as *mut AdvancedReducer);
    }
}

// Flags that control the mode of operation.
pub type JSNativeContextSpecialization_Flag = u32;
impl JSNativeContextSpecialization {
    pub const kNoFlags: JSNativeContextSpecialization_Flag = 0;
    pub const kBailoutOnUninitialized: JSNativeContextSpecialization_Flag = 1 << 0;

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSNativeContextSpecialization".as_ptr() }
}

// A triple of nodes that represents a continuation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization_ValueEffectControl {
    pub value_: *mut Node,
    pub effect_: *mut Node,
    pub control_: *mut Node,
}

impl JSNativeContextSpecialization_ValueEffectControl {
    #[inline]
    pub unsafe fn new(value: *mut Node, effect: *mut Node, control: *mut Node) -> Self {
        Self { value_: value, effect_: effect, control_: control }
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut Node { (*this).value_ }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> *mut Node { (*this).effect_ }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut Node { (*this).control_ }
}

// Checks if we know at compile time that the {receiver} either definitely
// has the {prototype} in it's prototype chain, or the {receiver} definitely
// doesn't have the {prototype} in it's prototype chain.
pub type JSNativeContextSpecialization_InferHasInPrototypeChainResult = u32;
impl JSNativeContextSpecialization {
    pub const kIsInPrototypeChain: JSNativeContextSpecialization_InferHasInPrototypeChainResult = 0;
    pub const kIsNotInPrototypeChain: JSNativeContextSpecialization_InferHasInPrototypeChainResult = 1;
    pub const kMayBeInPrototypeChain: JSNativeContextSpecialization_InferHasInPrototypeChainResult = 2;

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<u32, u32> { (*this).flags_ }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(Self::broker(this))
    }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}
