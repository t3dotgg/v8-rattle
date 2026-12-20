// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-create-lowering.cc, src/compiler/js-create-lowering.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::include::v8_promise::{Promise, PromiseState};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::flags::BytecodeGraphBuilderFlags;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::{JSDispatchHandle, SharedFlag};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{
    AllocationType, BranchHint, CollectionKind, CreateArgumentsType, EMBEDDER_DATA_SLOT_SIZE, IterationKind,
    MAX_REGULAR_HEAP_OBJECT_SIZE, RELAXED_LOAD, ScopeType, SilenceNanMode, TAGGED_SIZE,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, SlackTrackingPrediction};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, FrameStateType};
use crate::src::compiler::globals::{BaseTaggedness, MAX_FAST_LITERAL_DEPTH, MAX_FAST_LITERAL_PROPERTIES};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ArrowOperatorHelper, FixedArrayBaseRef, FixedArrayRef, FixedDoubleArrayRef, HeapNumberRef,
    HeapObjectRef, JSArrayRef, JSFunctionRef, JSObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef, OddballType,
    OptionalMapRef, RegExpBoilerplateDescriptionRef, ScopeInfoRef, SharedFunctionInfoRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{BoilerplateMigrationGuardIfNeeded, JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    CreateArrayParameters, CreateLiteralParameters, FeedbackParameter, GetTemplateObjectParameters,
    JSCreateClosureNode, JSCreateEmptyLiteralArrayNode, JSCreateLiteralOpNode, JSGetTemplateObjectNode,
    create_arguments_type_of, create_array_iterator_parameters_of, create_array_parameters_of,
    create_bound_function_parameters_of, create_collection_iterator_parameters_of,
    create_function_context_parameters_of, create_generator_object_parameters_of, register_count_of, scope_info_of,
};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Effect, Node};
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccessIterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::utility::make_pair_field_access;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, get_more_general_elements_kind, is_double_elements_kind,
    is_holey_elements_kind, is_smi_elements_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::function_kind::is_class_constructor;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_js_function_with_prototype;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::{JSBoundFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSPrimitiveWrapper, JSStringIterator};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, PropertyLocation};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{
    src::base::bits::is_power_of_two_i32, src::objects::elements_kind::is_fast_elements_kind,
    src::objects::property_details::PropertyKind,
};

/// Lowers JSCreate-level operators to fast (inline) allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLowering {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub zone: *mut Zone,
}

impl JSCreateLowering {
    #[inline]
    pub unsafe fn new(
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), jsgraph, broker, zone };
        this.base.base.vptr = rt::table!(JS_CREATE_LOWERING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSCreateLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLoweringVtable {
    pub destroy: unsafe fn(*mut JSCreateLowering),
    pub delete: unsafe fn(*mut JSCreateLowering),
    pub reducer_name: unsafe fn(*const JSCreateLowering) -> *const i8,
    pub finalize: unsafe fn(*mut JSCreateLowering),
    pub reduce: unsafe fn(*mut JSCreateLowering, *mut Node) -> Reduction,
}

pub static JS_CREATE_LOWERING_VTABLE: rt::Const<(rt::VTable<JSCreateLoweringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCreateLoweringVtable {
        destroy: JSCreateLowering::destroy,
        delete: |p0| unsafe {
            JSCreateLowering::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSCreateLowering::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: JSCreateLowering::reduce,
    },
},));

/// Retrieves the frame state holding actual argument values.
pub unsafe fn get_arguments_frame_state(mut frame_state: FrameState) -> FrameState {
    let mut outer_state = FrameState::new(NodeProperties::get_frame_state_input(frame_state.base.base.to_node_ptr()));
    *if matches!(FrameStateInfo::type_(outer_state.frame_state_info()), FrameStateType::InlinedExtraArguments) {
        &raw mut outer_state
    } else {
        &raw mut frame_state
    }
}

/// When initializing arrays, we'll unfold the loop if the number of
/// elements is known to be of this type.
pub const ELEMENT_LOOP_UNROLL_LIMIT: i32 = 16;

/// Limits up to which context allocations are inlined.
pub const FUNCTION_CONTEXT_ALLOCATION_LIMIT: i32 = 16;

pub const BLOCK_CONTEXT_ALLOCATION_LIMIT: i32 = 16;

impl JSCreateLowering {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::JSCreate => return Self::reduce_js_create(this, node),
            IrOpcodeValue::JSCreateArguments => return Self::reduce_js_create_arguments(this, node),
            IrOpcodeValue::JSCreateArray => return Self::reduce_js_create_array(this, node),
            IrOpcodeValue::JSCreateArrayIterator => return Self::reduce_js_create_array_iterator(this, node),
            IrOpcodeValue::JSCreateAsyncFunctionObject => {
                return Self::reduce_js_create_async_function_object(this, node);
            }
            IrOpcodeValue::JSCreateBoundFunction => return Self::reduce_js_create_bound_function(this, node),
            IrOpcodeValue::JSCreateClosure => return Self::reduce_js_create_closure(this, node),
            IrOpcodeValue::JSCreateCollectionIterator => return Self::reduce_js_create_collection_iterator(this, node),
            IrOpcodeValue::JSCreateIterResultObject => return Self::reduce_js_create_iter_result_object(this, node),
            IrOpcodeValue::JSCreateStringIterator => return Self::reduce_js_create_string_iterator(this, node),
            IrOpcodeValue::JSCreateKeyValueArray => return Self::reduce_js_create_key_value_array(this, node),
            IrOpcodeValue::JSCreatePromise => return Self::reduce_js_create_promise(this, node),
            IrOpcodeValue::JSCreateLiteralArray | IrOpcodeValue::JSCreateLiteralObject => {
                return Self::reduce_js_create_literal_array_or_object(this, node);
            }
            IrOpcodeValue::JSCreateLiteralRegExp => return Self::reduce_js_create_literal_regexp(this, node),
            IrOpcodeValue::JSGetTemplateObject => return Self::reduce_js_get_template_object(this, node),
            IrOpcodeValue::JSCreateEmptyLiteralArray => return Self::reduce_js_create_empty_literal_array(this, node),
            IrOpcodeValue::JSCreateEmptyLiteralObject => {
                return Self::reduce_js_create_empty_literal_object(this, node);
            }
            IrOpcodeValue::JSCreateFunctionContext => return Self::reduce_js_create_function_context(this, node),
            IrOpcodeValue::JSCreateWithContext => return Self::reduce_js_create_with_context(this, node),
            IrOpcodeValue::JSCreateCatchContext => return Self::reduce_js_create_catch_context(this, node),
            IrOpcodeValue::JSCreateBlockContext => return Self::reduce_js_create_block_context(this, node),
            IrOpcodeValue::JSCreateGeneratorObject => return Self::reduce_js_create_generator_object(this, node),
            IrOpcodeValue::JSCreateObject => return Self::reduce_js_create_object(this, node),
            IrOpcodeValue::JSCreateStringWrapper => return Self::reduce_js_create_string_wrapper(this, node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreate));
        let new_target = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let initial_map = NodeProperties::get_js_create_map(Self::broker(this), node);
        if !initial_map.has_value() {
            return Reducer::no_change();
        }
        let original_constructor = ObjectRef::as_js_function(
            &HeapObjectMatcher::ref_(&HeapObjectMatcher::new(new_target), Self::broker(this)).base,
        );
        let slack_tracking_prediction = CompilationDependencies::depend_on_initial_map_instance_size_prediction(
            Self::dependencies(this),
            original_constructor,
        );
        // Emit code to allocate the JSObject instance for the
        // {original_constructor}.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            slack_tracking_prediction.instance_size(),
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            initial_map.deref().base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        for i in 0..slack_tracking_prediction.inobject_property_count() {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_in_object_property(initial_map.deref(), i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_arguments(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateArguments));
        let type_ = *create_arguments_type_of(Node::op(node));
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let control = TFGraph::start(Self::graph(this));
        let state_info = *frame_state.frame_state_info();
        let shared = make_ref_handle::<_, SharedFunctionInfoRef>(
            Self::broker(this),
            FrameStateInfo::shared_info(&raw const state_info).to_handle_checked(),
        );
        // Use the ArgumentsAccessStub for materializing both mapped and unmapped
        // arguments object, but only for non-inlined (i.e. outermost) frames.
        if !matches!(Node::opcode(frame_state.outer_frame_state()), IrOpcodeValue::FrameState) {
            match type_ {
                CreateArgumentsType::MappedArguments => {
                    // TODO(turbofan): Duplicate parameters are not handled yet.
                    if SharedFunctionInfoRef::has_duplicate_parameters(&raw const shared) {
                        return Reducer::no_change();
                    }
                    let callee = NodeProperties::get_value_input(node, 0);
                    let context = NodeProperties::get_context_input(node);
                    let mut effect = NodeProperties::get_effect_input(node, 0);
                    let arguments_length = TFGraph::new_node_2(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::arguments_length(Self::simplified(this)),
                    );
                    // Allocate the elements backing store.
                    let mut has_aliased_arguments = false;
                    effect = Self::try_allocate_aliased_arguments_node(
                        this,
                        effect,
                        control,
                        context,
                        arguments_length,
                        FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        shared,
                        &raw mut has_aliased_arguments,
                    );
                    let elements = effect;
                    if elements.is_null() {
                        return Reducer::no_change();
                    }
                    // Load the arguments object map.
                    let arguments_map: *mut Node = {
                        let mut t = rt::room!(NativeContextRef);
                        let mut t_2 = rt::room!(NativeContextRef);
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            (if has_aliased_arguments {
                                t = Self::native_context(this);
                                NativeContextRef::fast_aliased_arguments_map(&raw const t, Self::broker(this))
                            } else {
                                t_2 = Self::native_context(this);
                                NativeContextRef::sloppy_arguments_map(&raw const t_2, Self::broker(this))
                            })
                            .base
                            .base,
                            Self::broker(this),
                        )
                    };
                    // Actually allocate and initialize the arguments object.
                    let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    const { assert!(JSSloppyArgumentsObject::SIZE == 5 * TAGGED_SIZE) };
                    AllocationBuilder::allocate(
                        &raw mut a,
                        JSSloppyArgumentsObject::SIZE,
                        AllocationType::Young,
                        Type::any(),
                    );
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                        arguments_map,
                    );
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                        JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
                    );
                    AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
                    AllocationBuilder::store(&raw mut a, &AccessBuilder::for_arguments_length(), arguments_length);
                    AllocationBuilder::store(&raw mut a, &AccessBuilder::for_arguments_callee(), callee);
                    AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
                    AllocationBuilder::finish_and_change(&raw mut a, node);
                    return Reducer::changed(node);
                }
                CreateArgumentsType::UnmappedArguments => {
                    let mut effect = NodeProperties::get_effect_input(node, 0);
                    let arguments_length = TFGraph::new_node_2(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::arguments_length(Self::simplified(this)),
                    );
                    // Allocate the elements backing store.
                    effect = TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::new_arguments_elements(
                            Self::simplified(this),
                            CreateArgumentsType::UnmappedArguments,
                            FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        ),
                        arguments_length,
                        effect,
                    );
                    let elements = effect;
                    // Load the arguments object map.
                    let arguments_map = JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        NativeContextRef::strict_arguments_map(&Self::native_context(this), Self::broker(this))
                            .base
                            .base,
                        Self::broker(this),
                    );
                    // Actually allocate and initialize the arguments object.
                    let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    const { assert!(JSStrictArgumentsObject::SIZE == 4 * TAGGED_SIZE) };
                    AllocationBuilder::allocate(
                        &raw mut a,
                        JSStrictArgumentsObject::SIZE,
                        AllocationType::Young,
                        Type::any(),
                    );
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                        arguments_map,
                    );
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                        JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
                    );
                    AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
                    AllocationBuilder::store(&raw mut a, &AccessBuilder::for_arguments_length(), arguments_length);
                    AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
                    AllocationBuilder::finish_and_change(&raw mut a, node);
                    return Reducer::changed(node);
                }
                CreateArgumentsType::RestParameter => {
                    let mut effect = NodeProperties::get_effect_input(node, 0);
                    let arguments_length = TFGraph::new_node_2(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::arguments_length(Self::simplified(this)),
                    );
                    let rest_length = TFGraph::new_node_2(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::rest_length(
                            Self::simplified(this),
                            FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        ),
                    );
                    // Allocate the elements backing store.
                    effect = TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::new_arguments_elements(
                            Self::simplified(this),
                            CreateArgumentsType::RestParameter,
                            FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        ),
                        arguments_length,
                        effect,
                    );
                    let elements = effect;
                    // Load the JSArray object map.
                    let jsarray_map = JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        NativeContextRef::js_array_packed_elements_map(&Self::native_context(this), Self::broker(this))
                            .base
                            .base,
                        Self::broker(this),
                    );
                    // Actually allocate and initialize the jsarray.
                    let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    const { assert!(JSArray::HEADER_SIZE == 4 * TAGGED_SIZE) };
                    AllocationBuilder::allocate(&raw mut a, JSArray::HEADER_SIZE, AllocationType::Young, Type::any());
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                        jsarray_map,
                    );
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                        JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
                    );
                    AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
                    AllocationBuilder::store(
                        &raw mut a,
                        &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_ELEMENTS),
                        rest_length,
                    );
                    AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
                    AllocationBuilder::finish_and_change(&raw mut a, node);
                    return Reducer::changed(node);
                }
            }
        }
        // Use inline allocation for all mapped arguments objects within inlined
        // (i.e. non-outermost) frames, independent of the object size.
        rt::dcheck!(matches!(Node::opcode(frame_state.outer_frame_state()), IrOpcodeValue::FrameState));
        match type_ {
            CreateArgumentsType::MappedArguments => {
                let callee = NodeProperties::get_value_input(node, 0);
                let context = NodeProperties::get_context_input(node);
                let mut effect = NodeProperties::get_effect_input(node, 0);
                // TODO(turbofan): Duplicate parameters are not handled yet.
                if SharedFunctionInfoRef::has_duplicate_parameters(&raw const shared) {
                    return Reducer::no_change();
                }
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = get_arguments_frame_state(frame_state);
                if matches!(Node::opcode(args_state.parameters()), IrOpcodeValue::DeadValue) {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::no_change();
                }
                let args_state_info = *args_state.frame_state_info();
                let length = FrameStateInfo::parameter_count_without_receiver(&raw const args_state_info) as i32;
                // Prepare element backing store to be used by arguments object.
                let mut has_aliased_arguments = false;
                let elements = Self::try_allocate_aliased_arguments(
                    this,
                    effect,
                    control,
                    args_state,
                    FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                    context,
                    shared,
                    &raw mut has_aliased_arguments,
                );
                if elements.is_null() {
                    return Reducer::no_change();
                }
                effect = if Operator::effect_output_count(Node::op(elements)) > 0 { elements } else { effect };
                // Load the arguments object map.
                let arguments_map: *mut Node = {
                    let mut t = rt::room!(NativeContextRef);
                    let mut t_2 = rt::room!(NativeContextRef);
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        (if has_aliased_arguments {
                            t = Self::native_context(this);
                            NativeContextRef::fast_aliased_arguments_map(&raw const t, Self::broker(this))
                        } else {
                            t_2 = Self::native_context(this);
                            NativeContextRef::sloppy_arguments_map(&raw const t_2, Self::broker(this))
                        })
                        .base
                        .base,
                        Self::broker(this),
                    )
                };
                // Actually allocate and initialize the arguments object.
                let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                const { assert!(JSSloppyArgumentsObject::SIZE == 5 * TAGGED_SIZE) };
                AllocationBuilder::allocate(
                    &raw mut a,
                    JSSloppyArgumentsObject::SIZE,
                    AllocationType::Young,
                    Type::any(),
                );
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                    arguments_map,
                );
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                    JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
                );
                AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_arguments_length(),
                    JSGraph::constant_no_hole(Self::jsgraph(this), length as f64),
                );
                AllocationBuilder::store(&raw mut a, &AccessBuilder::for_arguments_callee(), callee);
                AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
                AllocationBuilder::finish_and_change(&raw mut a, node);
                Reducer::changed(node)
            }
            CreateArgumentsType::UnmappedArguments => {
                // Use inline allocation for all unmapped arguments objects within inlined
                // (i.e. non-outermost) frames, independent of the object size.
                let mut effect = NodeProperties::get_effect_input(node, 0);
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = get_arguments_frame_state(frame_state);
                if matches!(Node::opcode(args_state.parameters()), IrOpcodeValue::DeadValue) {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::no_change();
                }
                let args_state_info = *args_state.frame_state_info();
                let length = FrameStateInfo::parameter_count_without_receiver(&raw const args_state_info) as i32;
                // Prepare element backing store to be used by arguments object.
                let elements = Self::try_allocate_arguments(this, effect, control, args_state);
                if elements.is_null() {
                    return Reducer::no_change();
                }
                effect = if Operator::effect_output_count(Node::op(elements)) > 0 { elements } else { effect };
                // Load the arguments object map.
                let arguments_map = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NativeContextRef::strict_arguments_map(&Self::native_context(this), Self::broker(this)).base.base,
                    Self::broker(this),
                );
                // Actually allocate and initialize the arguments object.
                let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                const { assert!(JSStrictArgumentsObject::SIZE == 4 * TAGGED_SIZE) };
                AllocationBuilder::allocate(
                    &raw mut a,
                    JSStrictArgumentsObject::SIZE,
                    AllocationType::Young,
                    Type::any(),
                );
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                    arguments_map,
                );
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                    JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
                );
                AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_arguments_length(),
                    JSGraph::constant_no_hole(Self::jsgraph(this), length as f64),
                );
                AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
                AllocationBuilder::finish_and_change(&raw mut a, node);
                Reducer::changed(node)
            }
            CreateArgumentsType::RestParameter => {
                let start_index = FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32;
                // Use inline allocation for all unmapped arguments objects within inlined
                // (i.e. non-outermost) frames, independent of the object size.
                let mut effect = NodeProperties::get_effect_input(node, 0);
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = get_arguments_frame_state(frame_state);
                if matches!(Node::opcode(args_state.parameters()), IrOpcodeValue::DeadValue) {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::no_change();
                }
                let args_state_info = *args_state.frame_state_info();
                // Prepare element backing store to be used by the rest array.
                let elements = Self::try_allocate_rest_arguments(this, effect, control, args_state, start_index);
                if elements.is_null() {
                    return Reducer::no_change();
                }
                effect = if Operator::effect_output_count(Node::op(elements)) > 0 { elements } else { effect };
                // Load the JSArray object map.
                let jsarray_map = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    NativeContextRef::js_array_packed_elements_map(&Self::native_context(this), Self::broker(this))
                        .base
                        .base,
                    Self::broker(this),
                );
                // Actually allocate and initialize the jsarray.
                let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                let argument_count =
                    FrameStateInfo::parameter_count_without_receiver(&raw const args_state_info) as i32;
                let length = (argument_count - start_index).max(0);
                const { assert!(JSArray::HEADER_SIZE == 4 * TAGGED_SIZE) };
                AllocationBuilder::allocate(&raw mut a, JSArray::HEADER_SIZE, AllocationType::Young, Type::any());
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                    jsarray_map,
                );
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                    JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
                );
                AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_ELEMENTS),
                    JSGraph::constant_no_hole(Self::jsgraph(this), length as f64),
                );
                AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
                AllocationBuilder::finish_and_change(&raw mut a, node);
                Reducer::changed(node)
            }
        }
    }

    pub unsafe fn reduce_js_create_generator_object(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateGeneratorObject));
        let p = create_generator_object_parameters_of(Node::op(node));
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let closure_type = NodeProperties::get_type(closure);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if closure_type.is_heap_constant() {
            rt::dcheck!(ObjectRef::is_js_function(
                &HeapConstantType::ref_(Type::as_heap_constant(&raw const closure_type)).base
            ));
            let js_function = ObjectRef::as_js_function(
                &HeapConstantType::ref_(Type::as_heap_constant(&raw const closure_type)).base,
            );
            if !JSFunctionRef::has_initial_map(&raw const js_function, Self::broker(this)) {
                return Reducer::no_change();
            }
            let slack_tracking_prediction = CompilationDependencies::depend_on_initial_map_instance_size_prediction(
                Self::dependencies(this),
                js_function,
            );
            let initial_map = JSFunctionRef::initial_map(&raw const js_function, Self::broker(this));
            rt::dcheck!(
                MapRef::instance_type(&raw const initial_map) == instance_types::JS_GENERATOR_OBJECT_TYPE
                    || MapRef::instance_type(&raw const initial_map) == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            );
            // Allocate a register file.
            let parameter_count_no_receiver =
                BytecodeArray::parameter_count_without_receiver((*p).bytecode_array.arrow().arrow()) as i32;
            let length = parameter_count_no_receiver
                .wrapping_add(BytecodeArray::register_count((*p).bytecode_array.arrow().arrow()));
            let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
            let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            if !AllocationBuilder::can_allocate_array(&raw mut ab, length, fixed_array_map, AllocationType::Young) {
                return Reducer::no_change();
            }
            AllocationBuilder::allocate_array(&raw mut ab, length, fixed_array_map, AllocationType::Young);
            for i in 0..length {
                AllocationBuilder::store(
                    &raw mut ab,
                    &AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier),
                    JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                );
            }
            effect = AllocationBuilder::finish(&raw mut ab);
            let parameters_and_registers = effect;
            // Emit code to allocate the JS[Async]GeneratorObject instance.
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            AllocationBuilder::allocate(
                &raw mut a,
                slack_tracking_prediction.instance_size(),
                AllocationType::Young,
                Type::any(),
            );
            let undefined = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            AllocationBuilder::store_object_ref(
                &raw mut a,
                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                initial_map.base.base,
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_elements(),
                JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_generator_object_context(), context);
            AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_generator_object_function(), closure);
            AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_generator_object_receiver(), receiver);
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_generator_object_input_or_debug_pos(),
                undefined,
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_generator_object_resume_mode(),
                JSGraph::constant_no_hole(Self::jsgraph(this), ResumeMode::Next as u32 as f64),
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_generator_object_continuation(),
                JSGraph::constant_no_hole(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING as f64),
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_generator_object_parameters_and_registers(),
                parameters_and_registers,
            );
            if MapRef::instance_type(&raw const initial_map) == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE {
                AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_async_generator_object_queue(), undefined);
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_js_async_generator_object_is_awaiting(),
                    JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
                );
            }
            // Handle in-object properties, too.
            for i in 0..slack_tracking_prediction.inobject_property_count() {
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged()),
                    undefined,
                );
            }
            AllocationBuilder::finish_and_change(&raw mut a, node);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    /// Constructs an array with a variable {length} when no upper bound
    /// is known for the capacity.
    pub unsafe fn reduce_new_array(
        this: *mut Self,
        node: *mut Node,
        mut length: *mut Node,
        mut initial_map: MapRef,
        elements_kind: ElementsKind,
        slack_tracking_prediction: *const SlackTrackingPrediction,
        feedback: *const FeedbackSource,
    ) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateArray));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Constructing an Array via new Array(N) where N is an unsigned
        // integer, always creates a holey backing store.
        let maybe_initial_map = MapRef::as_elements_kind(
            &raw const initial_map,
            Self::broker(this),
            get_holey_elements_kind(elements_kind),
        );
        if !maybe_initial_map.has_value() {
            return Reducer::no_change();
        }
        initial_map = maybe_initial_map.value();
        // Because CheckBounds performs implicit conversion from string to number, an
        // additional CheckNumber is required to behave correctly for calls with a
        // single string argument.
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_number(Self::simplified(this), feedback),
            length,
            effect,
            control,
        );
        length = effect;
        // Check that the {limit} is an unsigned integer in the valid range.
        // This has to be kept in sync with src/runtime/runtime-array.cc,
        // where this limit is protected.
        effect = TFGraph::new_node_with_4_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_bounds(Self::simplified(this), feedback, BytecodeGraphBuilderFlags::new()),
            length,
            JSGraph::constant_no_hole(Self::jsgraph(this), JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY as f64),
            effect,
            control,
        );
        length = effect;
        // Construct elements and properties for the resulting JSArray.
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            if is_double_elements_kind(MapRef::elements_kind(&raw const initial_map)) {
                SimplifiedOperatorBuilder::new_double_elements(Self::simplified(this))
            } else {
                SimplifiedOperatorBuilder::new_smi_or_object_elements(Self::simplified(this))
            },
            length,
            effect,
            control,
        );
        let elements = effect;
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            (*slack_tracking_prediction).instance_size(),
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            initial_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_array_length_with_elements_kind(MapRef::elements_kind(&raw const initial_map)),
            length,
        );
        let mut i: i32 = 0;
        while i < (*slack_tracking_prediction).inobject_property_count() {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            i += 1;
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    /// Constructs an array with a variable {length} when an actual
    /// upper bound is known for the {capacity}.
    pub unsafe fn reduce_new_array_i32(
        this: *mut Self,
        node: *mut Node,
        length: *mut Node,
        capacity: i32,
        mut initial_map: MapRef,
        mut elements_kind: ElementsKind,
        slack_tracking_prediction: *const SlackTrackingPrediction,
        feedback: *const FeedbackSource,
    ) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::JSCreateArray)
                || matches!(Node::opcode(node), IrOpcodeValue::JSCreateEmptyLiteralArray)
        );
        rt::dcheck!(Type::is(&NodeProperties::get_type(length), Type::number()));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Determine the appropriate elements kind.
        if Type::max(&NodeProperties::get_type(length)) > 0.0 {
            elements_kind = get_holey_elements_kind(elements_kind);
        }
        let maybe_initial_map = MapRef::as_elements_kind(&raw const initial_map, Self::broker(this), elements_kind);
        if !maybe_initial_map.has_value() {
            return Reducer::no_change();
        }
        initial_map = maybe_initial_map.value();
        rt::dcheck!(is_fast_elements_kind(elements_kind));
        // Setup elements and properties.
        let elements: *mut Node = if capacity == 0 {
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr()
        } else {
            effect = Self::allocate_elements(this, effect, control, elements_kind, capacity);
            effect
        };
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            (*slack_tracking_prediction).instance_size(),
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            initial_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_array_length_with_elements_kind(elements_kind),
            length,
        );
        let mut i: i32 = 0;
        while i < (*slack_tracking_prediction).inobject_property_count() {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            i += 1;
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_new_array_vector(
        this: *mut Self,
        node: *mut Node,
        values: *mut vector<*mut Node, allocator<*mut Node>>,
        mut initial_map: MapRef,
        elements_kind: ElementsKind,
        slack_tracking_prediction: *const SlackTrackingPrediction,
        feedback: *const FeedbackSource,
    ) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateArray));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Determine the appropriate elements kind.
        rt::dcheck!(is_fast_elements_kind(elements_kind));
        let maybe_initial_map = MapRef::as_elements_kind(&raw const initial_map, Self::broker(this), elements_kind);
        if !maybe_initial_map.has_value() {
            return Reducer::no_change();
        }
        initial_map = maybe_initial_map.value();
        // Check {values} based on the {elements_kind}. These checks are guarded
        // by the {elements_kind} feedback on the {site}, so it's safe to just
        // deoptimize in this case.
        if is_smi_elements_kind(elements_kind) {
            for value in rt::each(vector::begin_mut(values).__i, vector::end_mut(values).__i) {
                if !Type::is(&NodeProperties::get_type(*value), Type::signed_small()) {
                    effect = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_smi(Self::simplified(this), feedback),
                        *value,
                        effect,
                        control,
                    );
                    *value = effect;
                }
            }
        } else if is_double_elements_kind(elements_kind) {
            for value in rt::each(vector::begin_mut(values).__i, vector::end_mut(values).__i) {
                if !Type::is(&NodeProperties::get_type(*value), Type::number()) {
                    effect = TFGraph::new_node_with_3_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_number(Self::simplified(this), feedback),
                        *value,
                        effect,
                        control,
                    );
                    *value = effect;
                }
                // Make sure we do not store signaling NaNs into double arrays.
                *value = TFGraph::new_node_with_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_silence_nan(
                        Self::simplified(this),
                        SilenceNanMode::SilenceUndefined,
                    ),
                    *value,
                );
            }
        }
        // Setup elements, properties and length.
        effect = Self::allocate_elements_node(this, effect, control, elements_kind, values);
        let elements = effect;
        let length = JSGraph::constant_no_hole(Self::jsgraph(this), vector::size(values) as i32 as f64);
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            (*slack_tracking_prediction).instance_size(),
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            initial_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_array_length_with_elements_kind(elements_kind),
            length,
        );
        let mut i: i32 = 0;
        while i < (*slack_tracking_prediction).inobject_property_count() {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            i += 1;
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_array(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateArray));
        let p = create_array_parameters_of(Node::op(node));
        let arity = CreateArrayParameters::arity(p) as i32;
        let site_ref = CreateArrayParameters::site(p);
        let initial_map = NodeProperties::get_js_create_map(Self::broker(this), node);
        if !initial_map.has_value() {
            return Reducer::no_change();
        }
        let new_target = NodeProperties::get_value_input(node, 1);
        let original_constructor = ObjectRef::as_js_function(
            &HeapObjectMatcher::ref_(&HeapObjectMatcher::new(new_target), Self::broker(this)).base,
        );
        let slack_tracking_prediction = CompilationDependencies::depend_on_initial_map_instance_size_prediction(
            Self::dependencies(this),
            original_constructor,
        );
        // Tells whether we are protected by either the {site} or a protector cell to
        // do certain speculative optimizations. This mechanism protects against
        // deopt loops.
        // Check if we have a feedback {site} on the {node}.
        let mut elements_kind = MapRef::elements_kind(ArrowOperatorHelper::arrow(&mut initial_map.arrow()));
        let can_speculate_call: bool;
        if site_ref.to_bool() {
            elements_kind = AllocationSiteRef::get_elements_kind(ArrowOperatorHelper::arrow(&mut site_ref.arrow()));
            can_speculate_call =
                !AllocationSiteRef::is_speculation_disabled(ArrowOperatorHelper::arrow(&mut site_ref.arrow()));
            CompilationDependencies::depend_on_elements_kind(Self::dependencies(this), site_ref.deref());
        } else {
            // If there is no allocation site, only inline the constructor when there is
            // overall speculation feedback that can be disabled on a deopt.
            can_speculate_call = (*CreateArrayParameters::call_feedback(p)).is_valid();
        }
        if arity == 0 {
            let mut length = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
            let capacity = JSArray::PREALLOCATED_ARRAY_ELEMENTS;
            return Self::reduce_new_array_i32(
                this,
                node,
                length,
                capacity,
                initial_map.deref(),
                elements_kind,
                &raw const slack_tracking_prediction,
                CreateArrayParameters::call_feedback(p),
            );
        } else if arity == 1 {
            let mut length = NodeProperties::get_value_input(node, 2);
            let length_type = NodeProperties::get_type(length);
            if !Type::maybe(&raw const length_type, Type::number()) {
                // Handle the single argument case, where we know that the value
                // cannot be a valid Array length.
                elements_kind = get_more_general_elements_kind(
                    elements_kind,
                    if is_holey_elements_kind(elements_kind) {
                        ElementsKind::HOLEY_ELEMENTS
                    } else {
                        ElementsKind::PACKED_ELEMENTS
                    },
                );
                return Self::reduce_new_array_vector(
                    this,
                    node,
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[length]))).0,
                    initial_map.deref(),
                    elements_kind,
                    &raw const slack_tracking_prediction,
                    CreateArrayParameters::call_feedback(p),
                );
            }
            if Type::is(&raw const length_type, Type::signed_small())
                && Type::min(&raw const length_type) >= 0.0
                && Type::max(&raw const length_type) <= ELEMENT_LOOP_UNROLL_LIMIT as f64
                && Type::min(&raw const length_type) == Type::max(&raw const length_type)
            {
                let capacity: i32 = rt::f64_to_i32(Type::max(&raw const length_type));
                // Replace length with a constant in order to protect against a potential
                // typer bug leading to length > capacity.
                length = JSGraph::constant_no_hole(Self::jsgraph(this), capacity as f64);
                return Self::reduce_new_array_i32(
                    this,
                    node,
                    length,
                    capacity,
                    initial_map.deref(),
                    elements_kind,
                    &raw const slack_tracking_prediction,
                    CreateArrayParameters::call_feedback(p),
                );
            }
            if Type::maybe(&raw const length_type, Type::unsigned_small()) && can_speculate_call {
                return Self::reduce_new_array(
                    this,
                    node,
                    length,
                    initial_map.deref(),
                    elements_kind,
                    &raw const slack_tracking_prediction,
                    CreateArrayParameters::call_feedback(p),
                );
            }
        } else if arity <= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY {
            // Gather the values to store into the newly created array.
            let mut values_all_smis = true;
            let mut values_all_numbers = true;
            let mut values_any_nonnumber = false;
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                values = vector::<*mut Node, allocator<*mut Node>>::new()
            );
            vector::reserve(&raw mut values, CreateArrayParameters::arity(p));
            for i in 0..arity {
                let value = NodeProperties::get_value_input(node, 2 + i);
                let value_type = NodeProperties::get_type(value);
                if !Type::is(&raw const value_type, Type::signed_small()) {
                    values_all_smis = false;
                }
                if !Type::is(&raw const value_type, Type::number()) {
                    values_all_numbers = false;
                }
                if !Type::maybe(&raw const value_type, Type::number()) {
                    values_any_nonnumber = true;
                }
                vector::push_back_copy(&raw mut values, value);
            }
            // Try to figure out the ideal elements kind statically.
            if values_all_smis {
                // Smis can be stored with any elements kind.
            } else if values_all_numbers {
                elements_kind = get_more_general_elements_kind(
                    elements_kind,
                    if is_holey_elements_kind(elements_kind) {
                        ElementsKind::HOLEY_DOUBLE_ELEMENTS
                    } else {
                        ElementsKind::PACKED_DOUBLE_ELEMENTS
                    },
                );
            } else if values_any_nonnumber {
                elements_kind = get_more_general_elements_kind(
                    elements_kind,
                    if is_holey_elements_kind(elements_kind) {
                        ElementsKind::HOLEY_ELEMENTS
                    } else {
                        ElementsKind::PACKED_ELEMENTS
                    },
                );
            } else if !can_speculate_call {
                // We have some crazy combination of types for the {values} where
                // there's no clear decision on the elements kind statically. And
                // we don't have a protection against deoptimization loops for the
                // checks that are introduced in the call to ReduceNewArray, so
                // we cannot inline this invocation of the Array constructor here.
                return Reducer::no_change();
            }
            return Self::reduce_new_array_vector(
                this,
                node,
                &mut rt::scoped(vector::new_copy(&raw const values)).0,
                initial_map.deref(),
                elements_kind,
                &raw const slack_tracking_prediction,
                CreateArrayParameters::call_feedback(p),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_array_iterator(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateArrayIterator));
        let p = create_array_iterator_parameters_of(Node::op(node));
        let iterated_object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Create the JSArrayIterator result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            size_of::<JSArrayIterator>() as i32,
            AllocationType::Young,
            Type::other_object(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            NativeContextRef::initial_array_iterator_map(&Self::native_context(this), Self::broker(this)).base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_array_iterator_iterated_object(), iterated_object);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_array_iterator_next_index(),
            JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_array_iterator_kind(),
            JSGraph::constant_no_hole(Self::jsgraph(this), (*p).kind() as i32 as f64),
        );
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_async_function_object(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateAsyncFunctionObject));
        let register_count = register_count_of(Node::op(node));
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let promise = NodeProperties::get_value_input(node, 2);
        let context = NodeProperties::get_context_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Create the register file.
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        check!(
            AllocationBuilder::can_allocate_array(&raw mut ab, register_count, fixed_array_map, AllocationType::Young),
            c"ab.CanAllocateArray(register_count, fixed_array_map)"
        );
        AllocationBuilder::allocate_array(&raw mut ab, register_count, fixed_array_map, AllocationType::Young);
        for i in 0..register_count {
            AllocationBuilder::store(
                &raw mut ab,
                &AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
        }
        effect = AllocationBuilder::finish(&raw mut ab);
        let parameters_and_registers = effect;
        // Create the JSAsyncFunctionObject result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            size_of::<JSAsyncFunctionObject>() as i32,
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            NativeContextRef::async_function_object_map(&Self::native_context(this), Self::broker(this)).base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_generator_object_context(), context);
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_generator_object_function(), closure);
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_generator_object_receiver(), receiver);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_generator_object_input_or_debug_pos(),
            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_generator_object_resume_mode(),
            JSGraph::constant_no_hole(Self::jsgraph(this), ResumeMode::Next as u32 as f64),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_generator_object_continuation(),
            JSGraph::constant_no_hole(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING as f64),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_generator_object_parameters_and_registers(),
            parameters_and_registers,
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_async_function_object_promise(), promise);
        // Initialize await closure fields to undefined. Closures are lazily
        // allocated on first await in await_with_reusable_closures.
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_async_function_object_await_resolve_closure(),
            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_async_function_object_await_reject_closure(),
            JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }
}

pub unsafe fn map_for_collection_iteration_kind(
    broker: *mut JSHeapBroker,
    native_context: NativeContextRef,
    collection_kind: CollectionKind,
    iteration_kind: IterationKind,
) -> MapRef {
    match collection_kind {
        CollectionKind::Set => match iteration_kind {
            IterationKind::Keys => unreachable!(),
            IterationKind::Values => NativeContextRef::set_value_iterator_map(&raw const native_context, broker),
            IterationKind::Entries => NativeContextRef::set_key_value_iterator_map(&raw const native_context, broker),
        },
        CollectionKind::Map => match iteration_kind {
            IterationKind::Keys => NativeContextRef::map_key_iterator_map(&raw const native_context, broker),
            IterationKind::Values => NativeContextRef::map_value_iterator_map(&raw const native_context, broker),
            IterationKind::Entries => NativeContextRef::map_key_value_iterator_map(&raw const native_context, broker),
        },
    }
}

impl JSCreateLowering {
    pub unsafe fn reduce_js_create_collection_iterator(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateCollectionIterator));
        let p = create_collection_iterator_parameters_of(Node::op(node));
        let iterated_object = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Load the OrderedHashTable from the {receiver}.
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_collection_table()),
            iterated_object,
            effect,
            control,
        );
        let table = effect;
        // Create the JSCollectionIterator result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            JSCollectionIterator::HEADER_SIZE,
            AllocationType::Young,
            Type::other_object(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map_for_collection_iteration_kind(
                Self::broker(this),
                Self::native_context(this),
                (*p).collection_kind(),
                (*p).iteration_kind(),
            )
            .base
            .base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_collection_iterator_table(), table);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_collection_iterator_index(),
            JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_bound_function(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateBoundFunction));
        let p = create_bound_function_parameters_of(Node::op(node));
        let arity = (*p).arity() as i32;
        let map = (*p).map();
        let bound_target_function = NodeProperties::get_value_input(node, 0);
        let bound_this = NodeProperties::get_value_input(node, 1);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Create the [[BoundArguments]] for the result.
        let mut bound_arguments = JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr();
        if arity > 0 {
            let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
            let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            check!(
                AllocationBuilder::can_allocate_array(&raw mut ab, arity, fixed_array_map, AllocationType::Young),
                c"ab.CanAllocateArray(arity, fixed_array_map)"
            );
            AllocationBuilder::allocate_array(&raw mut ab, arity, fixed_array_map, AllocationType::Young);
            for i in 0..arity {
                AllocationBuilder::store(
                    &raw mut ab,
                    &AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier),
                    NodeProperties::get_value_input(node, 2i32.wrapping_add(i)),
                );
            }
            effect = AllocationBuilder::finish(&raw mut ab);
            bound_arguments = effect;
        }
        // Create the JSBoundFunction result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            JSBoundFunction::HEADER_SIZE,
            AllocationType::Young,
            Type::bound_function(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_bound_function_bound_target_function(),
            bound_target_function,
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_bound_function_bound_this(), bound_this);
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_bound_function_bound_arguments(), bound_arguments);
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_closure(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateClosureNode::new(node);
        let shared = n.shared_info();
        let feedback_cell = JSCreateClosureNode::get_feedback_cell_ref_checked(&raw const n, Self::broker(this));
        let mut effect = n.base.effect();
        let control = n.base.control();
        let context = n.base.context().to_node_ptr();
        // Use inline allocation of closures only for instantiation sites that have
        // seen more than one instantiation, this simplifies the generated code and
        // also serves as a heuristic of which allocation sites benefit from it.
        if !ObjectRef::equals(
            &HeapObjectRef::map(&raw const feedback_cell.base, Self::broker(this)).base.base,
            JSHeapBroker::many_closures_cell_map(Self::broker(this)).base.base,
        ) {
            return Reducer::no_change();
        }
        // Don't inline anything for class constructors.
        if is_class_constructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            return Reducer::no_change();
        }
        let function_map = NativeContextRef::get_function_map_from_index(
            &Self::native_context(this),
            Self::broker(this),
            SharedFunctionInfoRef::function_map_index(&raw const shared),
        );
        rt::dcheck!(!MapRef::is_inobject_slack_tracking_in_progress(&raw const function_map));
        rt::dcheck!(!MapRef::is_dictionary_map(&raw const function_map));
        // TODO(saelo): we should embed the dispatch handle directly into the
        // generated code instead of loading it at runtime from the FeedbackCell.
        // This will likely first require GC support though.
        let feedback_cell_node =
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), feedback_cell.base.base, Self::broker(this));
        let dispatch_handle: *mut Node = if SharedFunctionInfoRef::has_builtin_id(&raw const shared) {
            // This uses a smi constant to store the static dispatch handle, since
            // currently we expect dispatch handles to be encoded as numbers in the
            // deopt metadata.
            // TODO(olivf): Dispatch handles should be supported in deopt metadata.
            JSGraph::smi_constant(
                Self::jsgraph(this),
                *JSDispatchHandle::value_move(&mut Isolate::builtin_dispatch_handle_builtin(
                    JSGraph::isolate(Self::jsgraph(this)),
                    SharedFunctionInfoRef::builtin_id(&raw const shared),
                )) as i32,
            )
        } else {
            Effect::assign(
                &raw mut effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_feedback_cell_dispatch_handle_no_write_barrier(),
                    ),
                    feedback_cell_node,
                    effect,
                    control,
                ),
            )
        };
        // Emit code to allocate the JSFunction instance.
        const { assert!(JSFunctionWithoutPrototype::HEADER_SIZE == 7 * TAGGED_SIZE) };
        let mut a = AllocationBuilder::new(
            Self::jsgraph(this),
            Self::broker(this),
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AllocationBuilder::allocate(
            &raw mut a,
            MapRef::instance_size(&raw const function_map),
            AllocationType::Young,
            Type::callable_function(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            function_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_js_function_shared_function_info(),
            shared.base.base,
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_function_context(), context);
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_js_function_feedback_cell(),
            feedback_cell.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_function_dispatch_handle_no_write_barrier(),
            dispatch_handle,
        );
        const { assert!(JSFunctionWithoutPrototype::HEADER_SIZE == 7 * TAGGED_SIZE) };
        if is_js_function_with_prototype(MapRef::instance_type(&raw const function_map)) {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_function_prototype_or_initial_map(),
                JSGraph::the_hole_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            const { assert!(JSFunctionWithPrototype::HEADER_SIZE == 8 * TAGGED_SIZE) };
        }
        let mut i: i32 = 0;
        while i < MapRef::get_in_object_properties(&raw const function_map) {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_in_object_property(function_map, i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            i += 1;
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_iter_result_object(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateIterResultObject));
        let value = NodeProperties::get_value_input(node, 0);
        let done = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let iterator_result_map = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::iterator_result_map(&Self::native_context(this), Self::broker(this)).base.base,
            Self::broker(this),
        );
        // Emit code to allocate the JSIteratorResult instance.
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::allocate(&raw mut a, JSIteratorResult::SIZE as i32, AllocationType::Young, Type::any());
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            iterator_result_map,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_iterator_result_value(), value);
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_iterator_result_done(), done);
        const { assert!(JSIteratorResult::SIZE as i32 == 5 * TAGGED_SIZE) };
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_string_iterator(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateStringIterator));
        let string = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let map = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::initial_string_iterator_map(&Self::native_context(this), Self::broker(this)).base.base,
            Self::broker(this),
        );
        // Allocate new iterator and attach the iterator to this string.
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::allocate(
            &raw mut a,
            size_of::<JSStringIterator>() as i32,
            AllocationType::Young,
            Type::other_object(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_string_iterator_string(), string);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_string_iterator_index(),
            JSGraph::smi_constant(Self::jsgraph(this), 0),
        );
        const { assert!(JSIteratorResult::SIZE as i32 == 5 * TAGGED_SIZE) };
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_key_value_array(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateKeyValueArray));
        let key = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let array_map = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            NativeContextRef::js_array_packed_elements_map(&Self::native_context(this), Self::broker(this)).base.base,
            Self::broker(this),
        );
        let length = JSGraph::constant_no_hole(Self::jsgraph(this), 2.0);
        let mut aa =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::allocate_array(
            &raw mut aa,
            2,
            JSHeapBroker::fixed_array_map(Self::broker(this)),
            AllocationType::Young,
        );
        AllocationBuilder::store_element_access(
            &raw mut aa,
            &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::PACKED_ELEMENTS),
            JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
            key,
        );
        AllocationBuilder::store_element_access(
            &raw mut aa,
            &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::PACKED_ELEMENTS),
            JSGraph::one_constant(Self::jsgraph(this)).to_node_ptr(),
            value,
        );
        let elements = AllocationBuilder::finish(&raw mut aa);
        let mut a = AllocationBuilder::new(
            Self::jsgraph(this),
            Self::broker(this),
            elements,
            TFGraph::start(Self::graph(this)),
        );
        AllocationBuilder::allocate(&raw mut a, JSArray::HEADER_SIZE, AllocationType::Young, Type::any());
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            array_map,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_ELEMENTS),
            length,
        );
        const { assert!(JSArray::HEADER_SIZE == 4 * TAGGED_SIZE) };
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_promise(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreatePromise));
        let effect = NodeProperties::get_effect_input(node, 0);
        let promise_map = JSFunctionRef::initial_map(
            &NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::allocate(
            &raw mut a,
            MapRef::instance_size(&raw const promise_map),
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            promise_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_offset(
                offset_of!(JSPromise, reactions_or_result) as i32,
                WriteBarrierKind::FullWriteBarrier,
            ),
            JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        const { assert!(PromiseState::Pending as i32 == 0) };
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_offset(
                offset_of!(JSPromise, flags) as i32,
                WriteBarrierKind::FullWriteBarrier,
            ),
            JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        const { assert!(size_of::<JSPromise>() == (5 * TAGGED_SIZE) as usize) };
        let mut offset = size_of::<JSPromise>() as i32;
        while offset < size_of::<JSPromise>() as i32 + Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_offset(offset, WriteBarrierKind::FullWriteBarrier),
                JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            offset += TAGGED_SIZE;
        }
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_literal_array_or_object(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::JSCreateLiteralArray)
                || matches!(Node::opcode(node), IrOpcodeValue::JSCreateLiteralObject)
        );
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        let mut effect = n.base.effect();
        let control = n.base.control();
        let feedback = JSHeapBroker::get_feedback_for_array_or_object_literal(
            Self::broker(this),
            CreateLiteralParameters::feedback(p),
        );
        if !(*feedback).is_insufficient() {
            let site = (*ProcessedFeedback::as_literal(feedback)).base.value();
            if !AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).has_value() {
                return Reducer::no_change();
            }
            let mut max_properties = MAX_FAST_LITERAL_PROPERTIES;
            let mut maybe_value = Self::try_allocate_fast_literal(
                this,
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
                AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).deref(),
                MAX_FAST_LITERAL_DEPTH,
                &raw mut max_properties,
            );
            if !maybe_value.base.base.base.base.base.has_value() {
                return Reducer::no_change();
            }
            CompilationDependencies::depend_on_elements_kinds(Self::dependencies(this), site);
            let value = Effect::assign(&raw mut effect, *optional::value_mut(&raw mut maybe_value));
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_empty_literal_array(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateEmptyLiteralArrayNode::new(node);
        let p = n.parameters();
        let feedback =
            JSHeapBroker::get_feedback_for_array_or_object_literal(Self::broker(this), FeedbackParameter::feedback(p));
        if !(*feedback).is_insufficient() {
            let site = (*ProcessedFeedback::as_literal(feedback)).base.value();
            rt::dcheck!(!AllocationSiteRef::points_to_literal(&raw const site));
            let initial_map = NativeContextRef::get_initial_js_array_map(
                &Self::native_context(this),
                Self::broker(this),
                AllocationSiteRef::get_elements_kind(&raw const site),
            );
            CompilationDependencies::depend_on_elements_kind(Self::dependencies(this), site);
            let length = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
            rt::dcheck!(!MapRef::is_inobject_slack_tracking_in_progress(&raw const initial_map));
            rt::local!(
                slack_tracking_prediction =
                    SlackTrackingPrediction::construct(initial_map, MapRef::instance_size(&raw const initial_map))
            );
            return Self::reduce_new_array_i32(
                this,
                node,
                length,
                0,
                initial_map,
                MapRef::elements_kind(&raw const initial_map),
                slack_tracking_prediction,
                &FeedbackSource::new(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_empty_literal_object(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateEmptyLiteralObject));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Retrieve the initial map for the object.
        let map = JSFunctionRef::initial_map(
            &NativeContextRef::object_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        rt::dcheck!(!MapRef::is_dictionary_map(&raw const map));
        rt::dcheck!(!MapRef::is_inobject_slack_tracking_in_progress(&raw const map));
        let js_object_map =
            JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), map.base.base, Self::broker(this));
        // Setup elements and properties.
        let elements = JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr();
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            MapRef::instance_size(&raw const map),
            AllocationType::Young,
            Type::any(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            js_object_map,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_elements(), elements);
        let mut i: i32 = 0;
        while i < MapRef::get_in_object_properties(&raw const map) {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_in_object_property(map, i, MachineType::AnyTagged()),
                JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
            );
            i += 1;
        }
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_literal_regexp(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        let mut effect = n.base.effect();
        let control = n.base.control();
        let feedback =
            JSHeapBroker::get_feedback_for_regexp_literal(Self::broker(this), CreateLiteralParameters::feedback(p));
        if !(*feedback).is_insufficient() {
            let literal = (*ProcessedFeedback::as_regexp_literal(feedback)).base.value();
            let value = Effect::assign(
                &raw mut effect,
                Self::allocate_literal_regexp(this, effect.base.to_node_ptr(), control.base.to_node_ptr(), literal),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_get_template_object(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSGetTemplateObjectNode::new(node);
        let parameters = n.parameters();
        let feedback = JSHeapBroker::get_feedback_for_template_object(
            Self::broker(this),
            GetTemplateObjectParameters::feedback(parameters),
        );
        // TODO(v8:7790): Consider not generating JSGetTemplateObject operator
        // in the BytecodeGraphBuilder in the first place, if template_object is not
        // available.
        if (*feedback).is_insufficient() {
            return Reducer::no_change();
        }
        let template_object = (*ProcessedFeedback::as_template_object(feedback)).base.value();
        let value = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            template_object.base.base.base.base,
            Self::broker(this),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_create_function_context(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateFunctionContext));
        let parameters = create_function_context_parameters_of(Node::op(node));
        let scope_info = (*parameters).scope_info();
        let slot_count = (*parameters).slot_count();
        let scope_type = (*parameters).scope_type();
        // Use inline allocation for function contexts up to a size limit.
        if slot_count < FUNCTION_CONTEXT_ALLOCATION_LIMIT {
            // JSCreateFunctionContext[slot_count < limit]](fun)
            let effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            let context = NodeProperties::get_context_input(node);
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            // Ensure fully covered.
            const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2) };
            let context_length = slot_count + ContextField::MIN_CONTEXT_SLOTS as i32;
            match scope_type {
                ScopeType::EVAL_SCOPE => {
                    AllocationBuilder::allocate_context(
                        &raw mut a,
                        context_length,
                        NativeContextRef::eval_context_map(&Self::native_context(this), Self::broker(this)),
                    );
                }
                ScopeType::FUNCTION_SCOPE => {
                    AllocationBuilder::allocate_context(
                        &raw mut a,
                        context_length,
                        NativeContextRef::function_context_map(&Self::native_context(this), Self::broker(this)),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            AllocationBuilder::store_object_ref(
                &raw mut a,
                &AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
                scope_info.base.base,
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize),
                context,
            );
            for i in ContextField::MIN_CONTEXT_SLOTS as i32..context_length {
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_context_slot(i as usize),
                    JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                );
            }
            AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
            AllocationBuilder::finish_and_change(&raw mut a, node);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_with_context(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateWithContext));
        let scope_info = scope_info_of(Node::op(node));
        let extension = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let context = NodeProperties::get_context_input(node);
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        // Ensure fully covered.
        const { assert!(ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 == 3) };
        AllocationBuilder::allocate_context(
            &raw mut a,
            ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32,
            NativeContextRef::with_context_map(&Self::native_context(this), Self::broker(this)),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
            scope_info.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize),
            context,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_context_slot(ContextField::EXTENSION_INDEX as usize),
            extension,
        );
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_catch_context(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateCatchContext));
        let scope_info = scope_info_of(Node::op(node));
        let exception = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let context = NodeProperties::get_context_input(node);
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        // Ensure fully covered.
        const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2) };
        AllocationBuilder::allocate_context(
            &raw mut a,
            ContextField::MIN_CONTEXT_SLOTS as i32 + 1,
            NativeContextRef::catch_context_map(&Self::native_context(this), Self::broker(this)),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
            scope_info.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize),
            context,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_context_slot(ContextField::THROWN_OBJECT_INDEX as usize),
            exception,
        );
        AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_block_context(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateBlockContext));
        let scope_info = scope_info_of(Node::op(node));
        let context_length = ScopeInfoRef::context_length(&raw const scope_info);
        // Use inline allocation for block contexts up to a size limit.
        if context_length < BLOCK_CONTEXT_ALLOCATION_LIMIT {
            // JSCreateBlockContext[scope[length < limit]](fun)
            let effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            let context = NodeProperties::get_context_input(node);
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            // Ensure fully covered.
            const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2) };
            AllocationBuilder::allocate_context(
                &raw mut a,
                context_length,
                NativeContextRef::block_context_map(&Self::native_context(this), Self::broker(this)),
            );
            AllocationBuilder::store_object_ref(
                &raw mut a,
                &AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize),
                scope_info.base.base,
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize),
                context,
            );
            for i in ContextField::MIN_CONTEXT_SLOTS as i32..context_length {
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_context_slot(i as usize),
                    JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                );
            }
            AdvancedReducer::relax_controls(this as *mut AdvancedReducer, node, ptr::null_mut());
            AllocationBuilder::finish_and_change(&raw mut a, node);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }
}

pub unsafe fn get_object_create_map(broker: *mut JSHeapBroker, prototype: HeapObjectRef) -> OptionalMapRef {
    let standard_map = JSFunctionRef::initial_map(
        &NativeContextRef::object_function(&JSHeapBroker::target_native_context(broker), broker),
        broker,
    );
    if ObjectRef::equals(&raw const prototype.base, MapRef::prototype(&raw const standard_map, broker).base) {
        return OptionalMapRef::from_ref_map_ref(standard_map);
    }
    if matches!(MapRef::oddball_type(&HeapObjectRef::map(&raw const prototype, broker), broker), OddballType::Null) {
        return OptionalMapRef::from_ref_map_ref(NativeContextRef::slow_object_with_null_prototype_map(
            &JSHeapBroker::target_native_context(broker),
            broker,
        ));
    }
    if ObjectRef::is_js_object(&raw const prototype.base) {
        return JSObjectRef::get_object_create_map(&ObjectRef::as_js_object(&raw const prototype.base), broker);
    }
    OptionalMapRef::new()
}

impl JSCreateLowering {
    pub unsafe fn reduce_js_create_object(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateObject));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let prototype = NodeProperties::get_value_input(node, 0);
        let prototype_type = NodeProperties::get_type(prototype);
        if !prototype_type.is_heap_constant() {
            return Reducer::no_change();
        }
        let prototype_const = HeapConstantType::ref_(Type::as_heap_constant(&raw const prototype_type));
        let maybe_instance_map = get_object_create_map(Self::broker(this), prototype_const);
        if !maybe_instance_map.to_bool() {
            return Reducer::no_change();
        }
        let instance_map = maybe_instance_map.value();
        let mut properties = JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr();
        if MapRef::is_dictionary_map(&raw const instance_map) {
            rt::dcheck!(matches!(
                MapRef::oddball_type(
                    &HeapObjectRef::map(&raw const prototype_const, Self::broker(this)),
                    Self::broker(this)
                ),
                OddballType::Null
            ));
            // Allocate an empty NameDictionary as backing store for the properties.
            let map = JSHeapBroker::name_dictionary_map(Self::broker(this));
            let capacity = HashTableBase::compute_capacity(NameDictionary::INITIAL_CAPACITY as u32) as i32;
            rt::dcheck!(is_power_of_two_i32(capacity));
            let length = HashTable::<NameDictionary, NameDictionaryShape>::entry_to_index::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            >(InternalIndex::new(capacity as usize));
            let size = <TaggedArrayBase<FixedArray, Object>>::size_for(length);
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            AllocationBuilder::allocate(&raw mut a, size, AllocationType::Young, Type::any());
            AllocationBuilder::store_object_ref(
                &raw mut a,
                &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                map.base.base,
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_fixed_array_length_legacy(),
                MachineGraph::uint32_constant(Self::jsgraph(this) as *mut MachineGraph, length as u32),
            );
            // Initialize HashTable fields.
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_hash_table_base_number_of_elements(),
                JSGraph::smi_constant(Self::jsgraph(this), 0),
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_hash_table_base_number_of_deleted_element(),
                JSGraph::smi_constant(Self::jsgraph(this), 0),
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_hash_table_base_capacity(),
                JSGraph::smi_constant(Self::jsgraph(this), capacity),
            );
            // Initialize Dictionary fields.
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_dictionary_next_enumeration_index(),
                JSGraph::smi_constant(Self::jsgraph(this), PropertyDetails::INITIAL_INDEX),
            );
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_dictionary_object_hash_index(),
                JSGraph::smi_constant(Self::jsgraph(this), PropertyArray::NO_HASH_SENTINEL),
            );
            // Initialize NameDictionary fields.
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_name_dictionary_flags_index(),
                JSGraph::smi_constant(Self::jsgraph(this), NameDictionary::FLAGS_DEFAULT),
            );
            // Initialize the Properties fields.
            let undefined = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            const {
                assert!(
                    HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX
                        == NameDictionary::FLAGS_INDEX + 1
                )
            };
            for index in HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX..length {
                AllocationBuilder::store(
                    &raw mut a,
                    &AccessBuilder::for_fixed_array_slot(index as usize, WriteBarrierKind::NoWriteBarrier),
                    undefined,
                );
            }
            effect = AllocationBuilder::finish(&raw mut a);
            properties = effect;
        }
        let instance_size = MapRef::instance_size(&raw const instance_map);
        if instance_size > MAX_REGULAR_HEAP_OBJECT_SIZE {
            return Reducer::no_change();
        }
        check!(
            !MapRef::is_inobject_slack_tracking_in_progress(&raw const instance_map),
            c"!instance_map.IsInobjectSlackTrackingInProgress()"
        );
        // Emit code to allocate the JSObject instance for the given
        // {instance_map}.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(&raw mut a, instance_size, AllocationType::Young, Type::any());
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            instance_map.base.base,
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_object_properties_or_hash(), properties);
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        // Initialize Object fields.
        let undefined = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let mut offset = JSObject::HEADER_SIZE;
        while offset < instance_size {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_js_object_offset(offset, WriteBarrierKind::NoWriteBarrier),
                undefined,
            );
            offset += TAGGED_SIZE;
        }
        effect = AllocationBuilder::finish(&raw mut a);
        let value = effect;
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_create_string_wrapper(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSCreateStringWrapper));
        let effect = NodeProperties::get_effect_input(node, 0);
        let primitive_value = NodeProperties::get_value_input(node, 0);
        let map = JSFunctionRef::initial_map(
            &NativeContextRef::string_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        rt::dcheck!(MapRef::instance_size(&raw const map) as i128 == size_of::<JSPrimitiveWrapper>() as i128);
        check!(
            !MapRef::is_inobject_slack_tracking_in_progress(&raw const map),
            c"!map.IsInobjectSlackTrackingInProgress()"
        );
        // Emit code to allocate the JSPrimitiveWrapper instance for the given {map}.
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::allocate(
            &raw mut a,
            size_of::<JSPrimitiveWrapper>() as i32,
            AllocationType::Young,
            Type::string_wrapper(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut a,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            map.base.base,
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_properties_or_hash(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_js_primitive_wrapper_value(), primitive_value);
        AllocationBuilder::finish_and_change(&raw mut a, node);
        Reducer::changed(node)
    }

    /// The following functions all return nullptr iff there are too many arguments
    /// for inline allocation.
    /// Helper that allocates a FixedArray holding argument values recorded in the
    /// given {frame_state}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_arguments(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        frame_state: FrameState,
    ) -> *mut Node {
        let state_info = *frame_state.frame_state_info();
        let argument_count = FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32;
        if argument_count == 0 {
            return JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let parameters_access = StateValuesAccess::new(parameters);
        let mut parameters_it = parameters_access.begin_without_receiver();
        // Actually allocate the backing store.
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::can_allocate_array(&raw mut ab, argument_count, fixed_array_map, AllocationType::Young) {
            return ptr::null_mut();
        }
        AllocationBuilder::allocate_array(&raw mut ab, argument_count, fixed_array_map, AllocationType::Young);
        let mut i: i32 = 0;
        while i < argument_count {
            rt::dcheck!(!StateValuesAccessIterator::node(&raw mut parameters_it).is_null());
            AllocationBuilder::store_element_access(
                &raw mut ab,
                &AccessBuilder::for_fixed_array_element(),
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                StateValuesAccessIterator::node(&raw mut parameters_it),
            );
            i += 1;
            StateValuesAccessIterator::inc(&raw mut parameters_it);
        }
        AllocationBuilder::finish(&raw mut ab)
    }

    /// Helper that allocates a FixedArray holding argument values recorded in the
    /// given {frame_state}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_rest_arguments(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        frame_state: FrameState,
        start_index: i32,
    ) -> *mut Node {
        let state_info = *frame_state.frame_state_info();
        let argument_count = FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32;
        let num_elements = argument_count.wrapping_sub(start_index).max(0);
        if num_elements == 0 {
            return JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let mut parameters_access = StateValuesAccess::new(parameters);
        let mut parameters_it =
            StateValuesAccess::begin_without_receiver_and_skip(&raw mut parameters_access, start_index);
        // Actually allocate the backing store.
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::can_allocate_array(&raw mut ab, num_elements, fixed_array_map, AllocationType::Young) {
            return ptr::null_mut();
        }
        AllocationBuilder::allocate_array(&raw mut ab, num_elements, fixed_array_map, AllocationType::Young);
        let mut i: i32 = 0;
        while i < num_elements {
            rt::dcheck!(!StateValuesAccessIterator::node(&raw mut parameters_it).is_null());
            AllocationBuilder::store_element_access(
                &raw mut ab,
                &AccessBuilder::for_fixed_array_element(),
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                StateValuesAccessIterator::node(&raw mut parameters_it),
            );
            i += 1;
            StateValuesAccessIterator::inc(&raw mut parameters_it);
        }
        AllocationBuilder::finish(&raw mut ab)
    }

    /// Helper that allocates a FixedArray serving as a parameter map for values
    /// recorded in the given {frame_state}. Some elements map to slots within the
    /// given {context}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_aliased_arguments(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        frame_state: FrameState,
        parameter_count_without_receiver: i32,
        context: *mut Node,
        shared: SharedFunctionInfoRef,
        has_aliased_arguments: *mut bool,
    ) -> *mut Node {
        let state_info = *frame_state.frame_state_info();
        let argument_count = FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32;
        if argument_count == 0 {
            return JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr();
        }
        // If there is no aliasing, the arguments object elements are not special in
        // any way, we can just return an unmapped backing store instead.
        if parameter_count_without_receiver == 0 {
            return Self::try_allocate_arguments(this, effect, control, frame_state);
        }
        // Calculate number of argument values being aliased/mapped.
        let mapped_count = argument_count.min(parameter_count_without_receiver);
        *has_aliased_arguments = true;
        let sloppy_arguments_elements_map = JSHeapBroker::sloppy_arguments_elements_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::can_allocate_sloppy_argument_elements(
            &raw mut ab,
            mapped_count,
            sloppy_arguments_elements_map,
            AllocationType::Young,
        ) {
            return ptr::null_mut();
        }
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        if !AllocationBuilder::can_allocate_array(&raw mut ab, argument_count, fixed_array_map, AllocationType::Young) {
            return ptr::null_mut();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let mut parameters_access = StateValuesAccess::new(parameters);
        let mut parameters_it =
            StateValuesAccess::begin_without_receiver_and_skip(&raw mut parameters_access, mapped_count);
        // The unmapped argument values recorded in the frame state are stored yet
        // another indirection away and then linked into the parameter map below,
        // whereas mapped argument values are replaced with a hole instead.
        AllocationBuilder::allocate_array(&raw mut ab, argument_count, fixed_array_map, AllocationType::Young);
        for i in 0..mapped_count {
            AllocationBuilder::store_element_access(
                &raw mut ab,
                &AccessBuilder::for_fixed_array_element(),
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                JSGraph::the_hole_constant(Self::jsgraph(this)).to_node_ptr(),
            );
        }
        let mut i = mapped_count;
        while i < argument_count {
            rt::dcheck!(!StateValuesAccessIterator::node(&raw mut parameters_it).is_null());
            AllocationBuilder::store_element_access(
                &raw mut ab,
                &AccessBuilder::for_fixed_array_element(),
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                StateValuesAccessIterator::node(&raw mut parameters_it),
            );
            i += 1;
            StateValuesAccessIterator::inc(&raw mut parameters_it);
        }
        let arguments = AllocationBuilder::finish(&raw mut ab);
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), arguments, control);
        AllocationBuilder::allocate_sloppy_argument_elements(
            &raw mut a,
            mapped_count,
            sloppy_arguments_elements_map,
            AllocationType::Young,
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_sloppy_arguments_elements_context(), context);
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_sloppy_arguments_elements_arguments(), arguments);
        for i in 0..mapped_count {
            let idx = SharedFunctionInfoRef::context_parameters_start(&raw const shared)
                .wrapping_add(parameter_count_without_receiver)
                .wrapping_sub(1)
                .wrapping_sub(i);
            AllocationBuilder::store_element_access(
                &raw mut a,
                &AccessBuilder::for_sloppy_arguments_elements_mapped_entry(),
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                JSGraph::constant_no_hole(Self::jsgraph(this), idx as f64),
            );
        }
        AllocationBuilder::finish(&raw mut a)
    }

    /// Helper that allocates a FixedArray serving as a parameter map for values
    /// unknown at compile-time, the true {arguments_length} and {arguments_frame}
    /// values can only be determined dynamically at run-time and are provided.
    /// Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_aliased_arguments_node(
        this: *mut Self,
        mut effect: *mut Node,
        control: *mut Node,
        context: *mut Node,
        arguments_length: *mut Node,
        parameter_count_without_receiver: i32,
        shared: SharedFunctionInfoRef,
        has_aliased_arguments: *mut bool,
    ) -> *mut Node {
        // If there is no aliasing, the arguments object elements are not
        // special in any way, we can just return an unmapped backing store.
        if parameter_count_without_receiver == 0 {
            return TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::new_arguments_elements(
                    Self::simplified(this),
                    CreateArgumentsType::UnmappedArguments,
                    parameter_count_without_receiver,
                ),
                arguments_length,
                effect,
            );
        }
        let mapped_count = parameter_count_without_receiver;
        let sloppy_arguments_elements_map = JSHeapBroker::sloppy_arguments_elements_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::can_allocate_sloppy_argument_elements(
            &raw mut ab,
            mapped_count,
            sloppy_arguments_elements_map,
            AllocationType::Young,
        ) {
            return ptr::null_mut();
        }
        // From here on we are going to allocate a mapped (aka. aliased) elements
        // backing store. We do not statically know how many arguments exist, but
        // dynamically selecting the hole for some of the "mapped" elements allows
        // using a static shape for the parameter map.
        *has_aliased_arguments = true;
        // The unmapped argument values are stored yet another indirection away and
        // then linked into the parameter map below, whereas mapped argument values
        // (i.e. the first {mapped_count} elements) are replaced with a hole instead.
        effect = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::new_arguments_elements(
                Self::simplified(this),
                CreateArgumentsType::MappedArguments,
                mapped_count,
            ),
            arguments_length,
            effect,
        );
        let arguments = effect;
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate_sloppy_argument_elements(
            &raw mut a,
            mapped_count,
            sloppy_arguments_elements_map,
            AllocationType::Young,
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_sloppy_arguments_elements_context(), context);
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_sloppy_arguments_elements_arguments(), arguments);
        for i in 0..mapped_count {
            let idx = SharedFunctionInfoRef::context_parameters_start(&raw const shared)
                .wrapping_add(parameter_count_without_receiver)
                .wrapping_sub(1)
                .wrapping_sub(i);
            let value = TFGraph::new_node_node_t_node_operator(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Tagged,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                    JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                    arguments_length,
                ),
                JSGraph::constant_no_hole(Self::jsgraph(this), idx as f64),
                JSGraph::the_hole_constant(Self::jsgraph(this)),
            );
            AllocationBuilder::store_element_access(
                &raw mut a,
                &AccessBuilder::for_sloppy_arguments_elements_mapped_entry(),
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                value,
            );
        }
        AllocationBuilder::finish(&raw mut a)
    }

    pub unsafe fn allocate_elements(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        elements_kind: ElementsKind,
        capacity: i32,
    ) -> *mut Node {
        rt::dcheck!(1 <= capacity);
        rt::dcheck!(capacity <= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY);
        let elements_map: Handle<Map> = if is_double_elements_kind(elements_kind) {
            FactoryBase::fixed_double_array_map::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>)
        } else {
            FactoryBase::<Factory>::fixed_array_map(Self::factory(this) as *mut FactoryBase<Factory>)
        };
        let access: ElementAccess = if is_double_elements_kind(elements_kind) {
            AccessBuilder::for_fixed_double_array_element()
        } else {
            AccessBuilder::for_fixed_array_element()
        };
        let value = JSGraph::the_hole_constant(Self::jsgraph(this)).to_node_ptr();
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate_array(
            &raw mut a,
            capacity,
            make_ref_handle(Self::broker(this), elements_map),
            AllocationType::Young,
        );
        for i in 0..capacity {
            let index = JSGraph::constant_no_hole(Self::jsgraph(this), i as f64);
            AllocationBuilder::store_element_access(&raw mut a, &raw const access, index, value);
        }
        AllocationBuilder::finish(&raw mut a)
    }

    pub unsafe fn allocate_elements_node(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        elements_kind: ElementsKind,
        values: *const vector<*mut Node, allocator<*mut Node>>,
    ) -> *mut Node {
        let capacity = vector::size(values) as i32;
        rt::dcheck!(1 <= capacity);
        rt::dcheck!(capacity <= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY);
        let elements_map: Handle<Map> = if is_double_elements_kind(elements_kind) {
            FactoryBase::fixed_double_array_map::<Isolate>(Self::factory(this) as *mut FactoryBase<Factory>)
        } else {
            FactoryBase::<Factory>::fixed_array_map(Self::factory(this) as *mut FactoryBase<Factory>)
        };
        let access: ElementAccess = if is_double_elements_kind(elements_kind) {
            AccessBuilder::for_fixed_double_array_element()
        } else {
            AccessBuilder::for_fixed_array_element()
        };
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate_array(
            &raw mut a,
            capacity,
            make_ref_handle(Self::broker(this), elements_map),
            AllocationType::Young,
        );
        for i in 0..capacity {
            let index = JSGraph::constant_no_hole(Self::jsgraph(this), i as f64);
            AllocationBuilder::store_element_access(
                &raw mut a,
                &raw const access,
                index,
                *vector::index(values, i as usize),
            );
        }
        AllocationBuilder::finish(&raw mut a)
    }

    pub unsafe fn try_allocate_fast_literal(
        this: *mut Self,
        mut effect: *mut Node,
        control: *mut Node,
        boilerplate: JSObjectRef,
        max_depth: i32,
        max_properties: *mut i32,
    ) -> optional<*mut Node> {
        rt::dcheck!(max_depth >= 0);
        rt::dcheck!(*max_properties >= 0);
        if max_depth == 0 {
            return optional::<*mut Node>::new_2();
        }
        // Prevent concurrent migrations of boilerplate objects.
        rt::object!(boilerplate_access_guard = BoilerplateMigrationGuardIfNeeded::construct(Self::broker(this)));
        // Now that we hold the migration lock, get the current map.
        let boilerplate_map = HeapObjectRef::map(&raw const boilerplate.base.base, Self::broker(this));
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        CompilationDependencies::depend_on_object_slot_value(
            Self::dependencies(this),
            boilerplate.base.base,
            offset_of!(HeapObject, map) as i32,
            boilerplate_map.base.base,
        );
        let current_boilerplate_map =
            HeapObjectRef::map_direct_read(&raw const boilerplate.base.base, Self::broker(this));
        if !current_boilerplate_map.has_value()
            || !ObjectRef::equals(
                ArrowOperatorHelper::arrow(&mut current_boilerplate_map.arrow()) as *const ObjectRef,
                boilerplate_map.base.base,
            )
        {
            return optional::<*mut Node>::new_2();
        }
        // Bail out if the boilerplate map has been deprecated.  The map could of
        // course be deprecated at some point after the line below, but it's not a
        // correctness issue -- it only means the literal won't be created with the
        // most up to date map(s).
        if MapRef::is_deprecated(&raw const boilerplate_map) {
            return optional::<*mut Node>::new_2();
        }
        // We currently only support in-object properties.
        if matches!(
            MapRef::elements_kind(&HeapObjectRef::map(&raw const boilerplate.base.base, Self::broker(this))),
            ElementsKind::DICTIONARY_ELEMENTS
        ) || MapRef::is_dictionary_map(&HeapObjectRef::map(&raw const boilerplate.base.base, Self::broker(this)))
            || !JSObjectRef::raw_properties_or_hash(&raw const boilerplate, Self::broker(this)).has_value()
        {
            return optional::<*mut Node>::new_2();
        }
        let properties =
            JSObjectRef::raw_properties_or_hash(&raw const boilerplate, Self::broker(this)).deref_object_ref();
        let empty = ObjectRef::is_smi(&raw const properties)
            || ObjectRef::equals(
                &raw const properties,
                JSHeapBroker::empty_fixed_array(Self::broker(this)).base.base.base,
            )
            || ObjectRef::equals(&raw const properties, JSHeapBroker::empty_property_array(Self::broker(this)).base);
        if !empty {
            return optional::<*mut Node>::new_2();
        }
        // Compute the in-object properties to store first (might have effects).
        let mut inobject_fields = ZoneVector::<pair<FieldAccess, *mut Node>>::new(Self::zone(this));
        ZoneVector::reserve_usize_2(
            &raw mut inobject_fields,
            MapRef::get_in_object_properties(&raw const boilerplate_map) as usize,
        );
        let boilerplate_nof = MapRef::number_of_own_descriptors(&raw const boilerplate_map);
        let mut range = InternalIndexRange::new(boilerplate_nof as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let property_details = MapRef::get_property_details(&raw const boilerplate_map, Self::broker(this), i);
                if !matches!(property_details.location(), PropertyLocation::Field) {
                    break 'next;
                }
                rt::dcheck!(matches!(property_details.kind(), PropertyKind::Data));
                let v = *max_properties;
                *max_properties = v.wrapping_sub(1);
                if v == 0 {
                    return optional::<*mut Node>::new_2();
                }
                let property_name = MapRef::get_property_key(&raw const boilerplate_map, Self::broker(this), i);
                let mut index =
                    FieldIndex::for_details(MapRef::object(&raw const boilerplate_map).deref(), property_details);
                let const_field_info = ConstFieldInfo::with_owner_map(boilerplate_map);
                rt::local!(
                    access = FieldAccess::construct(
                        BaseTaggedness::TaggedBase,
                        index.offset(),
                        MaybeHandle::<Name>::from_handle(NameRef::object(&raw const property_name)),
                        OptionalMapRef::new(),
                        Type::any(),
                        MachineType::AnyTagged(),
                        WriteBarrierKind::FullWriteBarrier,
                        c"TryAllocateFastLiteral".as_ptr(),
                        const_field_info,
                        false,
                        EXTERNAL_POINTER_NULL_TAG,
                        TRUSTED_POINTER_NULL_TAG,
                        false,
                        false,
                        SharedFlag::new(false)
                    )
                );
                // Note: the use of raw_inobject_property_at (vs. the higher-level
                // get_own_fast_constant_data_property) here is necessary, since the underlying
                // value may be `uninitialized`, which the latter explicitly does not
                // support.
                let maybe_boilerplate_value =
                    JSObjectRef::raw_inobject_property_at(&raw const boilerplate, Self::broker(this), index);
                if !maybe_boilerplate_value.has_value() {
                    return optional::<*mut Node>::new_2();
                }
                // Note: We don't need to take a compilation dependency verifying the value
                // of `boilerplate_value`, since boilerplate properties are constant after
                // initialization modulo map migration. We protect against concurrent map
                // migrations (other than elements kind transition, which don't affect us)
                // via the boilerplate_migration_access lock.
                let boilerplate_value = maybe_boilerplate_value.value_object_ref();
                // Uninitialized fields are marked through the `uninitialized_value` marker
                // (even for Smi representation!), or in the case of Double representation
                // through an UninitializedHeapNumber. Since Double-to-Tagged
                // representation changes are done in-place, we may even encounter these
                // UninitializedHeapNumbers in Tagged representation.
                // Note that although we create nodes to write `uninitialized_value` into
                // the object, the field should be overwritten immediately with a real
                // value, and `uninitialized_value` should never be exposed to JS.
                let uninitialized_marker = JSHeapBroker::uninitialized_value(Self::broker(this)).base;
                if ObjectRef::equals(&raw const boilerplate_value, uninitialized_marker)
                    || ObjectRef::is_uninitialized_heap_number(&raw const boilerplate_value)
                {
                    (*access).const_field_info = ConstFieldInfo::none();
                }
                let value: *mut Node = if ObjectRef::is_js_object(&raw const boilerplate_value) {
                    let boilerplate_object = ObjectRef::as_js_object(&raw const boilerplate_value);
                    let mut maybe_value = Self::try_allocate_fast_literal(
                        this,
                        effect,
                        control,
                        boilerplate_object,
                        max_depth.wrapping_sub(1),
                        max_properties,
                    );
                    if !maybe_value.base.base.base.base.base.has_value() {
                        return optional::<*mut Node>::new_2();
                    }
                    effect = *optional::value_mut(&raw mut maybe_value);
                    effect
                } else if property_details.representation().is_double() {
                    // Allocate a mutable or uninitialized HeapNumber and store the value
                    // into it.
                    let is_uninitialized = ObjectRef::is_uninitialized_heap_number(&raw const boilerplate_value);
                    let map: MapRef = if is_uninitialized {
                        JSHeapBroker::uninitialized_heap_number_map(Self::broker(this))
                    } else {
                        JSHeapBroker::heap_number_map(Self::broker(this))
                    };
                    let number: f64 = if is_uninitialized {
                        0.0
                    } else {
                        HeapNumberRef::value(&ObjectRef::as_heap_number(&raw const boilerplate_value))
                    };
                    let mut builder = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    AllocationBuilder::allocate(
                        &raw mut builder,
                        size_of::<HeapNumber>() as i32,
                        AllocationType::Young,
                        Type::any(),
                    );
                    AllocationBuilder::store_object_ref(
                        &raw mut builder,
                        &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
                        map.base.base,
                    );
                    AllocationBuilder::store(
                        &raw mut builder,
                        &AccessBuilder::for_heap_number_value(),
                        JSGraph::constant_no_hole(Self::jsgraph(this), number),
                    );
                    effect = AllocationBuilder::finish(&raw mut builder);
                    effect
                } else {
                    // It's fine to store the 'uninitialized' marker into a Smi field since
                    // it will get overwritten anyways and the store's MachineType (any_tagged)
                    // is compatible with it.
                    rt::dcheck!(
                        !(property_details.representation().is_smi()
                            && !ObjectRef::is_smi(&raw const boilerplate_value))
                            || ObjectRef::equals(&raw const boilerplate_value, uninitialized_marker)
                    );
                    JSGraph::constant_maybe_hole(Self::jsgraph(this), boilerplate_value, Self::broker(this))
                };
                ZoneVector::push_back_2(&raw mut inobject_fields, &mut make_pair_field_access(access, value));
            }
            InternalIndex::inc(&raw mut begin);
        }
        // Fill slack at the end of the boilerplate object with filler maps.
        let boilerplate_length = MapRef::get_in_object_properties(&raw const boilerplate_map);
        let mut index = ZoneVector::size(&raw const inobject_fields) as i32;
        while index < boilerplate_length {
            rt::dcheck!(!false);
            // TODO(wenyuzhao): Fix incorrect MachineType when V8_MAP_PACKING is
            // enabled.
            let mut access =
                AccessBuilder::for_js_object_in_object_property(boilerplate_map, index, MachineType::AnyTagged());
            let value = JSGraph::heap_constant_no_hole(
                Self::jsgraph(this),
                Handle::from_handle(FactoryBase::one_pointer_filler_map::<Isolate>(
                    Self::factory(this) as *mut FactoryBase<Factory>
                )),
            );
            ZoneVector::push_back_2(&raw mut inobject_fields, &mut make_pair_field_access(&raw mut access, value));
            index += 1;
        }
        // Setup the elements backing store.
        let mut maybe_elements =
            Self::try_allocate_fast_literal_elements(this, effect, control, boilerplate, max_depth, max_properties);
        if !maybe_elements.base.base.base.base.base.has_value() {
            return optional::<*mut Node>::new_2();
        }
        let elements = *optional::value_mut(&raw mut maybe_elements);
        if Operator::effect_output_count(Node::op(elements)) > 0 {
            effect = elements;
        }
        // Actually allocate and initialize the object.
        let mut builder = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut builder,
            MapRef::instance_size(&raw const boilerplate_map),
            AllocationType::Young,
            Type::for_(boilerplate_map, Self::broker(this)),
        );
        AllocationBuilder::store_object_ref(
            &raw mut builder,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            boilerplate_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut builder,
            &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut builder, &AccessBuilder::for_js_object_elements(), elements);
        if ObjectRef::is_js_array(&raw const boilerplate.base.base.base) {
            let boilerplate_array = ObjectRef::as_js_array(&raw const boilerplate.base.base.base);
            AllocationBuilder::store_object_ref(
                &raw mut builder,
                &AccessBuilder::for_js_array_length_with_elements_kind(MapRef::elements_kind(&HeapObjectRef::map(
                    &raw const boilerplate_array.base.base.base,
                    Self::broker(this),
                ))),
                JSArrayRef::get_boilerplate_length(&raw const boilerplate_array, Self::broker(this)),
            );
        }
        for inobject_field in
            rt::each(ZoneVector::begin_mut(&raw mut inobject_fields), ZoneVector::end_mut(&raw mut inobject_fields))
        {
            AllocationBuilder::store(&raw mut builder, &raw const (*inobject_field).first, (*inobject_field).second);
        }
        optional::from_value(AllocationBuilder::finish(&raw mut builder))
    }

    pub unsafe fn try_allocate_fast_literal_elements(
        this: *mut Self,
        mut effect: *mut Node,
        control: *mut Node,
        boilerplate: JSObjectRef,
        max_depth: i32,
        max_properties: *mut i32,
    ) -> optional<*mut Node> {
        rt::dcheck!(max_depth > 0);
        rt::dcheck!(*max_properties >= 0);
        let maybe_boilerplate_elements =
            JSObjectRef::elements(&raw const boilerplate, Self::broker(this), RELAXED_LOAD);
        if !maybe_boilerplate_elements.has_value() {
            return optional::<*mut Node>::new_2();
        }
        let boilerplate_elements = maybe_boilerplate_elements.value();
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        CompilationDependencies::depend_on_object_slot_value(
            Self::dependencies(this),
            boilerplate.base.base,
            offset_of!(JSObject, elements) as i32,
            boilerplate_elements.base.base,
        );
        // Empty or copy-on-write elements just store a constant.
        let elements_length = FixedArrayBaseRef::length(&raw const boilerplate_elements);
        let elements_map = HeapObjectRef::map(&raw const boilerplate_elements.base, Self::broker(this));
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        CompilationDependencies::depend_on_object_slot_value(
            Self::dependencies(this),
            boilerplate_elements.base,
            offset_of!(HeapObject, map) as i32,
            elements_map.base.base,
        );
        if FixedArrayBaseRef::length(&raw const boilerplate_elements) == 0
            || MapRef::is_fixed_cow_array_map(&raw const elements_map, Self::broker(this))
        {
            return optional::from_value(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                boilerplate_elements.base.base,
                Self::broker(this),
            ));
        }
        // Compute the elements to store first (might have effects).
        let mut elements_values = NodeVector::with_size_usize_zone(elements_length as usize, Self::zone(this));
        if ObjectRef::is_fixed_double_array(&raw const boilerplate_elements.base.base) {
            let size = <PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(FixedArrayBaseRef::length(
                &raw const boilerplate_elements,
            ) as i32) as u32;
            if size > MAX_REGULAR_HEAP_OBJECT_SIZE as u32 {
                return optional::<*mut Node>::new_2();
            }
            let elements = ObjectRef::as_fixed_double_array(&raw const boilerplate_elements.base.base);
            for i in 0..elements_length {
                let value = FixedDoubleArrayRef::get_from_immutable_fixed_double_array(&raw const elements, i as i32);
                *NodeVector::index_mut(&raw mut elements_values, i as usize) = if value.is_hole_nan() {
                    JSGraph::the_hole_constant(Self::jsgraph(this)).to_node_ptr()
                } else {
                    JSGraph::constant_no_hole(Self::jsgraph(this), Float64::get_scalar(&raw const value))
                };
            }
        } else {
            let elements = ObjectRef::as_fixed_array(&raw const boilerplate_elements.base.base);
            for i in 0..elements_length {
                let v = *max_properties;
                *max_properties = v.wrapping_sub(1);
                if v == 0 {
                    return optional::<*mut Node>::new_2();
                }
                let element_value = FixedArrayRef::try_get(&raw const elements, Self::broker(this), i);
                if !element_value.has_value() {
                    return optional::<*mut Node>::new_2();
                }
                if ObjectRef::is_js_object(ArrowOperatorHelper::arrow(&mut element_value.arrow_object_ref())) {
                    let mut object = Self::try_allocate_fast_literal(
                        this,
                        effect,
                        control,
                        ObjectRef::as_js_object(ArrowOperatorHelper::arrow(&mut element_value.arrow_object_ref())),
                        max_depth.wrapping_sub(1),
                        max_properties,
                    );
                    if !object.base.base.base.base.base.has_value() {
                        return optional::<*mut Node>::new_2();
                    }
                    effect = *optional::deref_mut(&raw mut object);
                    *NodeVector::index_mut(&raw mut elements_values, i as usize) = effect;
                } else {
                    *NodeVector::index_mut(&raw mut elements_values, i as usize) = JSGraph::constant_maybe_hole(
                        Self::jsgraph(this),
                        element_value.deref_object_ref(),
                        Self::broker(this),
                    );
                }
            }
        }
        // Allocate the backing store array and store the elements.
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        check!(
            AllocationBuilder::can_allocate_array(
                &raw mut ab,
                elements_length as i32,
                elements_map,
                AllocationType::Young
            ),
            c"ab.CanAllocateArray(elements_length, elements_map, AllocationType::kYoung)"
        );
        AllocationBuilder::allocate_array(&raw mut ab, elements_length as i32, elements_map, AllocationType::Young);
        let access: ElementAccess = if ObjectRef::is_fixed_double_array(&raw const boilerplate_elements.base.base) {
            AccessBuilder::for_fixed_double_array_element()
        } else {
            AccessBuilder::for_fixed_array_element()
        };
        for i in 0..elements_length {
            AllocationBuilder::store_element_access(
                &raw mut ab,
                &raw const access,
                JSGraph::constant_no_hole(Self::jsgraph(this), i as f64),
                *NodeVector::index_mut(&raw mut elements_values, i as usize),
            );
        }
        optional::from_value(AllocationBuilder::finish(&raw mut ab))
    }

    pub unsafe fn allocate_literal_regexp(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        boilerplate: RegExpBoilerplateDescriptionRef,
    ) -> *mut Node {
        let initial_map = JSFunctionRef::initial_map(
            &NativeContextRef::regexp_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        // Sanity check that JSRegExp object layout hasn't changed.
        const { assert!(offset_of!(JSRegExp, data) == JSObject::HEADER_SIZE as usize) };
        const { assert!(offset_of!(JSRegExp, flags) == offset_of!(JSRegExp, data) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::HEADER_SIZE as usize == offset_of!(JSRegExp, flags) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::LAST_INDEX_OFFSET == JSRegExp::HEADER_SIZE) };
        rt::dcheck!(JSRegExp::size() == JSRegExp::LAST_INDEX_OFFSET + TAGGED_SIZE);
        let mut builder = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut builder,
            JSRegExp::size(),
            AllocationType::Young,
            Type::for_(initial_map, Self::broker(this)),
        );
        AllocationBuilder::store_object_ref(
            &raw mut builder,
            &AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false)),
            initial_map.base.base,
        );
        AllocationBuilder::store(
            &raw mut builder,
            &AccessBuilder::for_js_object_properties_or_hash(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(
            &raw mut builder,
            &AccessBuilder::for_js_object_elements(),
            JSGraph::empty_fixed_array_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store_object_ref(
            &raw mut builder,
            &AccessBuilder::for_js_regexp_data(),
            RegExpBoilerplateDescriptionRef::data(&raw const boilerplate, Self::broker(this)).base,
        );
        AllocationBuilder::store(
            &raw mut builder,
            &AccessBuilder::for_js_regexp_flags(),
            JSGraph::smi_constant(Self::jsgraph(this), RegExpBoilerplateDescriptionRef::flags(&raw const boilerplate)),
        );
        AllocationBuilder::store(
            &raw mut builder,
            &AccessBuilder::for_js_regexp_last_index(),
            JSGraph::smi_constant(Self::jsgraph(this), JSRegExp::INITIAL_LAST_INDEX_VALUE),
        );
        AllocationBuilder::finish(&raw mut builder)
    }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(JSGraph::isolate(Self::jsgraph(this))) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }

    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(Self::broker(this))
    }
}
