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
use crate::lib::optional::optional_2;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::flags::BytecodeGraphBuilderFlags;
use crate::src::base::logging::{check, unreachable};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{
    AllocationType, BranchHint, CreateArgumentsType, EMBEDDER_DATA_SLOT_SIZE, MAX_REGULAR_HEAP_OBJECT_SIZE,
    RELAXED_LOAD, ScopeType, SilenceNanMode, TAGGED_SIZE,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, FrameState};
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, SlackTrackingPrediction};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateType;
use crate::src::compiler::globals::{BaseTaggedness, MAX_FAST_LITERAL_DEPTH, MAX_FAST_LITERAL_PROPERTIES};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    HeapObjectRef, JSObjectRef, MapRef, NativeContextRef, OddballType, OptionalMapRef, RegExpBoilerplateDescriptionRef,
    SharedFunctionInfoRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{BoilerplateMigrationGuardIfNeeded, JSHeapBroker, make_ref_handle};
use crate::src::compiler::js_operator::{
    JSCreateClosureNode, JSCreateEmptyLiteralArrayNode, JSCreateLiteralOpNode, JSGetTemplateObjectNode,
    create_arguments_type_of, create_array_iterator_parameters_of, create_array_parameters_of,
    create_bound_function_parameters_of, create_collection_iterator_parameters_of,
    create_function_context_parameters_of, create_generator_object_parameters_of, register_count_of, scope_info_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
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
use crate::src::objects::objects::Object;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, PropertyLocation};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::bits::is_power_of_two_i32, src::compiler::heap_refs::ObjectRef,
    src::objects::elements_kind::is_fast_elements_kind, src::objects::property_details::PropertyKind,
};

/// Lowers JSCreate-level operators to fast (inline) allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLowering {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub zone: Ptr<Zone>,
}

rt::derives!(JSCreateLowering, base: AdvancedReducer);

impl JSCreateLowering {
    #[inline]
    pub unsafe fn new(
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        zone: Ptr<Zone>,
    ) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), jsgraph, broker, zone };
        this.vptr = Ptr::new(rt::table!(JS_CREATE_LOWERING_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSCreateLowering".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Retrieves the frame state holding actual argument values.
pub unsafe fn get_arguments_frame_state(mut frame_state: FrameState) -> FrameState {
    let mut outer_state = FrameState::new(NodeProperties::get_frame_state_input(frame_state.to_node_ptr()));
    *if matches!(outer_state.frame_state_info().type_(), FrameStateType::InlinedExtraArguments) {
        outer_state.p()
    } else {
        frame_state.p()
    }
}

/// When initializing arrays, we'll unfold the loop if the number of
/// elements is known to be of this type.
pub const ELEMENT_LOOP_UNROLL_LIMIT: i32 = 16;

/// Limits up to which context allocations are inlined.
pub const FUNCTION_CONTEXT_ALLOCATION_LIMIT: i32 = 16;

pub const BLOCK_CONTEXT_ALLOCATION_LIMIT: i32 = 16;

impl JSCreateLowering {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::JSCreate => return self.reduce_js_create(node),
            IrOpcodeValue::JSCreateArguments => return self.reduce_js_create_arguments(node),
            IrOpcodeValue::JSCreateArray => return self.reduce_js_create_array(node),
            IrOpcodeValue::JSCreateArrayIterator => return self.reduce_js_create_array_iterator(node),
            IrOpcodeValue::JSCreateAsyncFunctionObject => return self.reduce_js_create_async_function_object(node),
            IrOpcodeValue::JSCreateBoundFunction => return self.reduce_js_create_bound_function(node),
            IrOpcodeValue::JSCreateClosure => return self.reduce_js_create_closure(node),
            IrOpcodeValue::JSCreateCollectionIterator => return self.reduce_js_create_collection_iterator(node),
            IrOpcodeValue::JSCreateIterResultObject => return self.reduce_js_create_iter_result_object(node),
            IrOpcodeValue::JSCreateStringIterator => return self.reduce_js_create_string_iterator(node),
            IrOpcodeValue::JSCreateKeyValueArray => return self.reduce_js_create_key_value_array(node),
            IrOpcodeValue::JSCreatePromise => return self.reduce_js_create_promise(node),
            IrOpcodeValue::JSCreateLiteralArray | IrOpcodeValue::JSCreateLiteralObject => {
                return self.reduce_js_create_literal_array_or_object(node);
            }
            IrOpcodeValue::JSCreateLiteralRegExp => return self.reduce_js_create_literal_regexp(node),
            IrOpcodeValue::JSGetTemplateObject => return self.reduce_js_get_template_object(node),
            IrOpcodeValue::JSCreateEmptyLiteralArray => return self.reduce_js_create_empty_literal_array(node),
            IrOpcodeValue::JSCreateEmptyLiteralObject => return self.reduce_js_create_empty_literal_object(node),
            IrOpcodeValue::JSCreateFunctionContext => return self.reduce_js_create_function_context(node),
            IrOpcodeValue::JSCreateWithContext => return self.reduce_js_create_with_context(node),
            IrOpcodeValue::JSCreateCatchContext => return self.reduce_js_create_catch_context(node),
            IrOpcodeValue::JSCreateBlockContext => return self.reduce_js_create_block_context(node),
            IrOpcodeValue::JSCreateGeneratorObject => return self.reduce_js_create_generator_object(node),
            IrOpcodeValue::JSCreateObject => return self.reduce_js_create_object(node),
            IrOpcodeValue::JSCreateStringWrapper => return self.reduce_js_create_string_wrapper(node),
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreate));
        let new_target = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let initial_map = NodeProperties::get_js_create_map(self.broker(), node);
        if !initial_map.has_value() {
            return Reducer::no_change();
        }
        let original_constructor = HeapObjectMatcher::new(new_target).ref_(self.broker()).as_js_function();
        let slack_tracking_prediction =
            self.dependencies().depend_on_initial_map_instance_size_prediction(original_constructor);
        // Emit code to allocate the JSObject instance for the
        // {original_constructor}.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(slack_tracking_prediction.instance_size(), AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            initial_map.deref().base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        for i in 0..slack_tracking_prediction.inobject_property_count() {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(
                    initial_map.deref(),
                    i,
                    MachineType::AnyTagged(),
                )),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
        }
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_arguments(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateArguments));
        let type_ = *create_arguments_type_of(node.op());
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let control = self.graph().start();
        let state_info = *frame_state.frame_state_info();
        let shared =
            make_ref_handle::<_, SharedFunctionInfoRef>(self.broker(), state_info.shared_info().to_handle_checked());
        // Use the ArgumentsAccessStub for materializing both mapped and unmapped
        // arguments object, but only for non-inlined (i.e. outermost) frames.
        if !matches!(frame_state.outer_frame_state().opcode(), IrOpcodeValue::FrameState) {
            match type_ {
                CreateArgumentsType::MappedArguments => {
                    // TODO(turbofan): Duplicate parameters are not handled yet.
                    if shared.has_duplicate_parameters() {
                        return Reducer::no_change();
                    }
                    let callee = NodeProperties::get_value_input(node, 0);
                    let context = NodeProperties::get_context_input(node);
                    let mut effect = NodeProperties::get_effect_input(node, 0);
                    let arguments_length = self.graph().new_node_2(self.simplified().arguments_length());
                    // Allocate the elements backing store.
                    let mut has_aliased_arguments = false;
                    effect = self.try_allocate_aliased_arguments_node(
                        effect,
                        control,
                        context,
                        arguments_length,
                        state_info.parameter_count_without_receiver() as i32,
                        shared,
                        has_aliased_arguments.p(),
                    );
                    let elements = effect;
                    if elements.is_null() {
                        return Reducer::no_change();
                    }
                    // Load the arguments object map.
                    let arguments_map = self.jsgraph().constant_no_hole_object_ref(
                        (if has_aliased_arguments {
                            self.native_context().fast_aliased_arguments_map(self.broker())
                        } else {
                            self.native_context().sloppy_arguments_map(self.broker())
                        })
                        .base
                        .base,
                        self.broker(),
                    );
                    // Actually allocate and initialize the arguments object.
                    let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                    const { assert!(JSSloppyArgumentsObject::SIZE == 5 * TAGGED_SIZE) };
                    a.allocate(JSSloppyArgumentsObject::SIZE, AllocationType::Young, Type::any());
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                        arguments_map,
                    );
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                        self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
                    );
                    a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
                    a.store(Ptr::to(&mut AccessBuilder::for_arguments_length()), arguments_length);
                    a.store(Ptr::to(&mut AccessBuilder::for_arguments_callee()), callee);
                    self.relax_controls(node, Ptr::null());
                    a.finish_and_change(node);
                    return Reducer::changed(node);
                }
                CreateArgumentsType::UnmappedArguments => {
                    let mut effect = NodeProperties::get_effect_input(node, 0);
                    let arguments_length = self.graph().new_node_2(self.simplified().arguments_length());
                    // Allocate the elements backing store.
                    effect = self.graph().new_node_with_2_nodes(
                        self.simplified().new_arguments_elements(
                            CreateArgumentsType::UnmappedArguments,
                            state_info.parameter_count_without_receiver() as i32,
                        ),
                        arguments_length,
                        effect,
                    );
                    let elements = effect;
                    // Load the arguments object map.
                    let arguments_map = self.jsgraph().constant_no_hole_object_ref(
                        self.native_context().strict_arguments_map(self.broker()).base.base,
                        self.broker(),
                    );
                    // Actually allocate and initialize the arguments object.
                    let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                    const { assert!(JSStrictArgumentsObject::SIZE == 4 * TAGGED_SIZE) };
                    a.allocate(JSStrictArgumentsObject::SIZE, AllocationType::Young, Type::any());
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                        arguments_map,
                    );
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                        self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
                    );
                    a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
                    a.store(Ptr::to(&mut AccessBuilder::for_arguments_length()), arguments_length);
                    self.relax_controls(node, Ptr::null());
                    a.finish_and_change(node);
                    return Reducer::changed(node);
                }
                CreateArgumentsType::RestParameter => {
                    let mut effect = NodeProperties::get_effect_input(node, 0);
                    let arguments_length = self.graph().new_node_2(self.simplified().arguments_length());
                    let rest_length = self.graph().new_node_2(
                        self.simplified().rest_length(state_info.parameter_count_without_receiver() as i32),
                    );
                    // Allocate the elements backing store.
                    effect = self.graph().new_node_with_2_nodes(
                        self.simplified().new_arguments_elements(
                            CreateArgumentsType::RestParameter,
                            state_info.parameter_count_without_receiver() as i32,
                        ),
                        arguments_length,
                        effect,
                    );
                    let elements = effect;
                    // Load the JSArray object map.
                    let jsarray_map = self.jsgraph().constant_no_hole_object_ref(
                        self.native_context().js_array_packed_elements_map(self.broker()).base.base,
                        self.broker(),
                    );
                    // Actually allocate and initialize the jsarray.
                    let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                    const { assert!(JSArray::HEADER_SIZE == 4 * TAGGED_SIZE) };
                    a.allocate(JSArray::HEADER_SIZE, AllocationType::Young, Type::any());
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                        jsarray_map,
                    );
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                        self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
                    );
                    a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
                    a.store(
                        Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(
                            ElementsKind::PACKED_ELEMENTS,
                        )),
                        rest_length,
                    );
                    self.relax_controls(node, Ptr::null());
                    a.finish_and_change(node);
                    return Reducer::changed(node);
                }
            }
        }
        // Use inline allocation for all mapped arguments objects within inlined
        // (i.e. non-outermost) frames, independent of the object size.
        rt::dcheck!(matches!(frame_state.outer_frame_state().opcode(), IrOpcodeValue::FrameState));
        match type_ {
            CreateArgumentsType::MappedArguments => {
                let callee = NodeProperties::get_value_input(node, 0);
                let context = NodeProperties::get_context_input(node);
                let mut effect = NodeProperties::get_effect_input(node, 0);
                // TODO(turbofan): Duplicate parameters are not handled yet.
                if shared.has_duplicate_parameters() {
                    return Reducer::no_change();
                }
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = get_arguments_frame_state(frame_state);
                if matches!(args_state.parameters().opcode(), IrOpcodeValue::DeadValue) {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::no_change();
                }
                let args_state_info = *args_state.frame_state_info();
                let length = args_state_info.parameter_count_without_receiver() as i32;
                // Prepare element backing store to be used by arguments object.
                let mut has_aliased_arguments = false;
                let elements = self.try_allocate_aliased_arguments(
                    effect,
                    control,
                    args_state,
                    state_info.parameter_count_without_receiver() as i32,
                    context,
                    shared,
                    has_aliased_arguments.p(),
                );
                if elements.is_null() {
                    return Reducer::no_change();
                }
                effect = if elements.op().effect_output_count() > 0 { elements } else { effect };
                // Load the arguments object map.
                let arguments_map = self.jsgraph().constant_no_hole_object_ref(
                    (if has_aliased_arguments {
                        self.native_context().fast_aliased_arguments_map(self.broker())
                    } else {
                        self.native_context().sloppy_arguments_map(self.broker())
                    })
                    .base
                    .base,
                    self.broker(),
                );
                // Actually allocate and initialize the arguments object.
                let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                const { assert!(JSSloppyArgumentsObject::SIZE == 5 * TAGGED_SIZE) };
                a.allocate(JSSloppyArgumentsObject::SIZE, AllocationType::Young, Type::any());
                a.store(
                    Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                    arguments_map,
                );
                a.store(
                    Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                    self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
                );
                a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
                a.store(
                    Ptr::to(&mut AccessBuilder::for_arguments_length()),
                    self.jsgraph().constant_no_hole(length as f64),
                );
                a.store(Ptr::to(&mut AccessBuilder::for_arguments_callee()), callee);
                self.relax_controls(node, Ptr::null());
                a.finish_and_change(node);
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
                if matches!(args_state.parameters().opcode(), IrOpcodeValue::DeadValue) {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::no_change();
                }
                let args_state_info = *args_state.frame_state_info();
                let length = args_state_info.parameter_count_without_receiver() as i32;
                // Prepare element backing store to be used by arguments object.
                let elements = self.try_allocate_arguments(effect, control, args_state);
                if elements.is_null() {
                    return Reducer::no_change();
                }
                effect = if elements.op().effect_output_count() > 0 { elements } else { effect };
                // Load the arguments object map.
                let arguments_map = self.jsgraph().constant_no_hole_object_ref(
                    self.native_context().strict_arguments_map(self.broker()).base.base,
                    self.broker(),
                );
                // Actually allocate and initialize the arguments object.
                let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                const { assert!(JSStrictArgumentsObject::SIZE == 4 * TAGGED_SIZE) };
                a.allocate(JSStrictArgumentsObject::SIZE, AllocationType::Young, Type::any());
                a.store(
                    Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                    arguments_map,
                );
                a.store(
                    Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                    self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
                );
                a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
                a.store(
                    Ptr::to(&mut AccessBuilder::for_arguments_length()),
                    self.jsgraph().constant_no_hole(length as f64),
                );
                self.relax_controls(node, Ptr::null());
                a.finish_and_change(node);
                Reducer::changed(node)
            }
            CreateArgumentsType::RestParameter => {
                let start_index = state_info.parameter_count_without_receiver() as i32;
                // Use inline allocation for all unmapped arguments objects within inlined
                // (i.e. non-outermost) frames, independent of the object size.
                let mut effect = NodeProperties::get_effect_input(node, 0);
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = get_arguments_frame_state(frame_state);
                if matches!(args_state.parameters().opcode(), IrOpcodeValue::DeadValue) {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::no_change();
                }
                let args_state_info = *args_state.frame_state_info();
                // Prepare element backing store to be used by the rest array.
                let elements = self.try_allocate_rest_arguments(effect, control, args_state, start_index);
                if elements.is_null() {
                    return Reducer::no_change();
                }
                effect = if elements.op().effect_output_count() > 0 { elements } else { effect };
                // Load the JSArray object map.
                let jsarray_map = self.jsgraph().constant_no_hole_object_ref(
                    self.native_context().js_array_packed_elements_map(self.broker()).base.base,
                    self.broker(),
                );
                // Actually allocate and initialize the jsarray.
                let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                let argument_count = args_state_info.parameter_count_without_receiver() as i32;
                let length = (argument_count - start_index).max(0);
                const { assert!(JSArray::HEADER_SIZE == 4 * TAGGED_SIZE) };
                a.allocate(JSArray::HEADER_SIZE, AllocationType::Young, Type::any());
                a.store(
                    Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                    jsarray_map,
                );
                a.store(
                    Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                    self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
                );
                a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
                a.store(
                    Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_ELEMENTS)),
                    self.jsgraph().constant_no_hole(length as f64),
                );
                self.relax_controls(node, Ptr::null());
                a.finish_and_change(node);
                Reducer::changed(node)
            }
        }
    }

    pub unsafe fn reduce_js_create_generator_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateGeneratorObject));
        let p = create_generator_object_parameters_of(node.op());
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let closure_type = NodeProperties::get_type(closure);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if closure_type.is_heap_constant() {
            rt::dcheck!(ObjectRef::is_js_function(&closure_type.as_heap_constant().ref_()));
            let js_function = closure_type.as_heap_constant().ref_().as_js_function();
            if !js_function.has_initial_map(self.broker()) {
                return Reducer::no_change();
            }
            let slack_tracking_prediction =
                self.dependencies().depend_on_initial_map_instance_size_prediction(js_function);
            let initial_map = js_function.initial_map(self.broker());
            rt::dcheck!(
                initial_map.instance_type() == instance_types::JS_GENERATOR_OBJECT_TYPE
                    || initial_map.instance_type() == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            );
            // Allocate a register file.
            let parameter_count_no_receiver = p.bytecode_array.parameter_count_without_receiver() as i32;
            let length = parameter_count_no_receiver.wrapping_add(p.bytecode_array.register_count());
            let fixed_array_map = self.broker().fixed_array_map();
            let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
            if !ab.can_allocate_array(length, fixed_array_map, AllocationType::Young) {
                return Reducer::no_change();
            }
            ab.allocate_array(length, fixed_array_map, AllocationType::Young);
            for i in 0..length {
                ab.store(
                    Ptr::to(&mut AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier)),
                    self.jsgraph().undefined_constant().to_node_ptr(),
                );
            }
            effect = ab.finish();
            let parameters_and_registers = effect;
            // Emit code to allocate the JS[Async]GeneratorObject instance.
            let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
            a.allocate(slack_tracking_prediction.instance_size(), AllocationType::Young, Type::any());
            let undefined = self.jsgraph().undefined_constant().to_node_ptr();
            a.store_object_ref(
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                initial_map.base.base,
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
                self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_elements()),
                self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
            );
            a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_context()), context);
            a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_function()), closure);
            a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_receiver()), receiver);
            a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_input_or_debug_pos()), undefined);
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_generator_object_resume_mode()),
                self.jsgraph().constant_no_hole(ResumeMode::Next as u32 as f64),
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation()),
                self.jsgraph().constant_no_hole(JSGeneratorObject::GENERATOR_EXECUTING as f64),
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_generator_object_parameters_and_registers()),
                parameters_and_registers,
            );
            if initial_map.instance_type() == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE {
                a.store(Ptr::to(&mut AccessBuilder::for_js_async_generator_object_queue()), undefined);
                a.store(
                    Ptr::to(&mut AccessBuilder::for_js_async_generator_object_is_awaiting()),
                    self.jsgraph().zero_constant().to_node_ptr(),
                );
            }
            // Handle in-object properties, too.
            for i in 0..slack_tracking_prediction.inobject_property_count() {
                a.store(
                    Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(
                        initial_map,
                        i,
                        MachineType::AnyTagged(),
                    )),
                    undefined,
                );
            }
            a.finish_and_change(node);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    /// Constructs an array with a variable {length} when no upper bound
    /// is known for the capacity.
    pub unsafe fn reduce_new_array(
        &self,
        node: Ptr<Node>,
        mut length: Ptr<Node>,
        mut initial_map: MapRef,
        elements_kind: ElementsKind,
        slack_tracking_prediction: Ptr<SlackTrackingPrediction>,
        feedback: Ptr<FeedbackSource>,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateArray));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Constructing an Array via new Array(N) where N is an unsigned
        // integer, always creates a holey backing store.
        let maybe_initial_map = initial_map.as_elements_kind(self.broker(), get_holey_elements_kind(elements_kind));
        if !maybe_initial_map.has_value() {
            return Reducer::no_change();
        }
        initial_map = maybe_initial_map.value();
        // Because CheckBounds performs implicit conversion from string to number, an
        // additional CheckNumber is required to behave correctly for calls with a
        // single string argument.
        effect = self.graph().new_node_with_3_nodes(self.simplified().check_number(feedback), length, effect, control);
        length = effect;
        // Check that the {limit} is an unsigned integer in the valid range.
        // This has to be kept in sync with src/runtime/runtime-array.cc,
        // where this limit is protected.
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().check_bounds(feedback, BytecodeGraphBuilderFlags::new()),
            length,
            self.jsgraph().constant_no_hole(JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY as f64),
            effect,
            control,
        );
        length = effect;
        // Construct elements and properties for the resulting JSArray.
        effect = self.graph().new_node_with_3_nodes(
            if is_double_elements_kind(initial_map.elements_kind()) {
                self.simplified().new_double_elements()
            } else {
                self.simplified().new_smi_or_object_elements()
            },
            length,
            effect,
            control,
        );
        let elements = effect;
        // Perform the allocation of the actual JSArray object.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(slack_tracking_prediction.instance_size(), AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            initial_map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(initial_map.elements_kind())),
            length,
        );
        let mut i: i32 = 0;
        while i < slack_tracking_prediction.inobject_property_count() {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged())),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
            i += 1;
        }
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    /// Constructs an array with a variable {length} when an actual
    /// upper bound is known for the {capacity}.
    pub unsafe fn reduce_new_array_i32(
        &self,
        node: Ptr<Node>,
        length: Ptr<Node>,
        capacity: i32,
        mut initial_map: MapRef,
        mut elements_kind: ElementsKind,
        slack_tracking_prediction: Ptr<SlackTrackingPrediction>,
        feedback: Ptr<FeedbackSource>,
    ) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSCreateArray)
                || matches!(node.opcode(), IrOpcodeValue::JSCreateEmptyLiteralArray)
        );
        rt::dcheck!(NodeProperties::get_type(length).is(Type::number()));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Determine the appropriate elements kind.
        if NodeProperties::get_type(length).max() > 0.0 {
            elements_kind = get_holey_elements_kind(elements_kind);
        }
        let maybe_initial_map = initial_map.as_elements_kind(self.broker(), elements_kind);
        if !maybe_initial_map.has_value() {
            return Reducer::no_change();
        }
        initial_map = maybe_initial_map.value();
        rt::dcheck!(is_fast_elements_kind(elements_kind));
        // Setup elements and properties.
        let elements: Ptr<Node> = if capacity == 0 {
            self.jsgraph().empty_fixed_array_constant().to_node_ptr()
        } else {
            effect = self.allocate_elements(effect, control, elements_kind, capacity);
            effect
        };
        // Perform the allocation of the actual JSArray object.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(slack_tracking_prediction.instance_size(), AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            initial_map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
        a.store(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(elements_kind)), length);
        let mut i: i32 = 0;
        while i < slack_tracking_prediction.inobject_property_count() {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged())),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
            i += 1;
        }
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_new_array_vector(
        &self,
        node: Ptr<Node>,
        values: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
        mut initial_map: MapRef,
        elements_kind: ElementsKind,
        slack_tracking_prediction: Ptr<SlackTrackingPrediction>,
        feedback: Ptr<FeedbackSource>,
    ) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateArray));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Determine the appropriate elements kind.
        rt::dcheck!(is_fast_elements_kind(elements_kind));
        let maybe_initial_map = initial_map.as_elements_kind(self.broker(), elements_kind);
        if !maybe_initial_map.has_value() {
            return Reducer::no_change();
        }
        initial_map = maybe_initial_map.value();
        // Check {values} based on the {elements_kind}. These checks are guarded
        // by the {elements_kind} feedback on the {site}, so it's safe to just
        // deoptimize in this case.
        if is_smi_elements_kind(elements_kind) {
            for value in rt::each(values.begin_mut().__i, values.end_mut().__i) {
                if !NodeProperties::get_type(*value).is(Type::signed_small()) {
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified().check_smi(feedback),
                        *value,
                        effect,
                        control,
                    );
                    *value.m() = effect;
                }
            }
        } else if is_double_elements_kind(elements_kind) {
            for value in rt::each(values.begin_mut().__i, values.end_mut().__i) {
                if !NodeProperties::get_type(*value).is(Type::number()) {
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified().check_number(feedback),
                        *value,
                        effect,
                        control,
                    );
                    *value.m() = effect;
                }
                // Make sure we do not store signaling NaNs into double arrays.
                *value.m() = self
                    .graph()
                    .new_node_with_node(self.simplified().number_silence_nan(SilenceNanMode::SilenceUndefined), *value);
            }
        }
        // Setup elements, properties and length.
        effect = self.allocate_elements_node(effect, control, elements_kind, values);
        let elements = effect;
        let length = self.jsgraph().constant_no_hole(values.size() as i32 as f64);
        // Perform the allocation of the actual JSArray object.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(slack_tracking_prediction.instance_size(), AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            initial_map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
        a.store(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(elements_kind)), length);
        let mut i: i32 = 0;
        while i < slack_tracking_prediction.inobject_property_count() {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(initial_map, i, MachineType::AnyTagged())),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
            i += 1;
        }
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_array(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateArray));
        let p = create_array_parameters_of(node.op());
        let arity = p.arity() as i32;
        let site_ref = p.site();
        let initial_map = NodeProperties::get_js_create_map(self.broker(), node);
        if !initial_map.has_value() {
            return Reducer::no_change();
        }
        let new_target = NodeProperties::get_value_input(node, 1);
        let original_constructor = HeapObjectMatcher::new(new_target).ref_(self.broker()).as_js_function();
        let slack_tracking_prediction =
            self.dependencies().depend_on_initial_map_instance_size_prediction(original_constructor);
        // Tells whether we are protected by either the {site} or a protector cell to
        // do certain speculative optimizations. This mechanism protects against
        // deopt loops.
        // Check if we have a feedback {site} on the {node}.
        let mut elements_kind = Ptr::to(&mut initial_map.arrow()).arrow().elements_kind();
        let can_speculate_call: bool;
        if site_ref.to_bool() {
            elements_kind = Ptr::to(&mut site_ref.arrow()).arrow().get_elements_kind();
            can_speculate_call = !Ptr::to(&mut site_ref.arrow()).arrow().is_speculation_disabled();
            self.dependencies().depend_on_elements_kind(site_ref.deref());
        } else {
            // If there is no allocation site, only inline the constructor when there is
            // overall speculation feedback that can be disabled on a deopt.
            can_speculate_call = p.call_feedback().is_valid();
        }
        if arity == 0 {
            let mut length = self.jsgraph().zero_constant().to_node_ptr();
            let capacity = JSArray::PREALLOCATED_ARRAY_ELEMENTS;
            return self.reduce_new_array_i32(
                node,
                length,
                capacity,
                initial_map.deref(),
                elements_kind,
                slack_tracking_prediction.p(),
                p.call_feedback(),
            );
        } else if arity == 1 {
            let mut length = NodeProperties::get_value_input(node, 2);
            let length_type = NodeProperties::get_type(length);
            if !length_type.maybe(Type::number()) {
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
                return self.reduce_new_array_vector(
                    node,
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[length]))).0),
                    initial_map.deref(),
                    elements_kind,
                    slack_tracking_prediction.p(),
                    p.call_feedback(),
                );
            }
            if length_type.is(Type::signed_small())
                && length_type.min() >= 0.0
                && length_type.max() <= ELEMENT_LOOP_UNROLL_LIMIT as f64
                && length_type.min() == length_type.max()
            {
                let capacity: i32 = rt::f64_to_i32(length_type.max());
                // Replace length with a constant in order to protect against a potential
                // typer bug leading to length > capacity.
                length = self.jsgraph().constant_no_hole(capacity as f64);
                return self.reduce_new_array_i32(
                    node,
                    length,
                    capacity,
                    initial_map.deref(),
                    elements_kind,
                    slack_tracking_prediction.p(),
                    p.call_feedback(),
                );
            }
            if length_type.maybe(Type::unsigned_small()) && can_speculate_call {
                return self.reduce_new_array(
                    node,
                    length,
                    initial_map.deref(),
                    elements_kind,
                    slack_tracking_prediction.p(),
                    p.call_feedback(),
                );
            }
        } else if arity <= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY {
            // Gather the values to store into the newly created array.
            let mut values_all_smis = true;
            let mut values_all_numbers = true;
            let mut values_any_nonnumber = false;
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                values = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            values.reserve(p.arity());
            for i in 0..arity {
                let value = NodeProperties::get_value_input(node, 2 + i);
                let value_type = NodeProperties::get_type(value);
                if !value_type.is(Type::signed_small()) {
                    values_all_smis = false;
                }
                if !value_type.is(Type::number()) {
                    values_all_numbers = false;
                }
                if !value_type.maybe(Type::number()) {
                    values_any_nonnumber = true;
                }
                values.push_back_copy(value);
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
            return self.reduce_new_array_vector(
                node,
                Ptr::to(&mut rt::scoped(vector::new_copy(values.p())).0),
                initial_map.deref(),
                elements_kind,
                slack_tracking_prediction.p(),
                p.call_feedback(),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_array_iterator(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateArrayIterator));
        let p = create_array_iterator_parameters_of(node.op());
        let iterated_object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Create the JSArrayIterator result.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(size_of::<JSArrayIterator>() as i32, AllocationType::Young, Type::other_object());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            self.native_context().initial_array_iterator_map(self.broker()).base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_array_iterator_iterated_object()), iterated_object);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_array_iterator_next_index()),
            self.jsgraph().zero_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_array_iterator_kind()),
            self.jsgraph().constant_no_hole(p.kind() as i32 as f64),
        );
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_async_function_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateAsyncFunctionObject));
        let register_count = register_count_of(node.op());
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let promise = NodeProperties::get_value_input(node, 2);
        let context = NodeProperties::get_context_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Create the register file.
        let fixed_array_map = self.broker().fixed_array_map();
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        check!(
            ab.can_allocate_array(register_count, fixed_array_map, AllocationType::Young),
            c"ab.CanAllocateArray(register_count, fixed_array_map)"
        );
        ab.allocate_array(register_count, fixed_array_map, AllocationType::Young);
        for i in 0..register_count {
            ab.store(
                Ptr::to(&mut AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier)),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
        }
        effect = ab.finish();
        let parameters_and_registers = effect;
        // Create the JSAsyncFunctionObject result.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(size_of::<JSAsyncFunctionObject>() as i32, AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            self.native_context().async_function_object_map(self.broker()).base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_context()), context);
        a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_function()), closure);
        a.store(Ptr::to(&mut AccessBuilder::for_js_generator_object_receiver()), receiver);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_generator_object_input_or_debug_pos()),
            self.jsgraph().undefined_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_generator_object_resume_mode()),
            self.jsgraph().constant_no_hole(ResumeMode::Next as u32 as f64),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_generator_object_continuation()),
            self.jsgraph().constant_no_hole(JSGeneratorObject::GENERATOR_EXECUTING as f64),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_generator_object_parameters_and_registers()),
            parameters_and_registers,
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_async_function_object_promise()), promise);
        // Initialize await closure fields to undefined. Closures are lazily
        // allocated on first await in await_with_reusable_closures.
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_async_function_object_await_resolve_closure()),
            self.jsgraph().undefined_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_async_function_object_await_reject_closure()),
            self.jsgraph().undefined_constant().to_node_ptr(),
        );
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_collection_iterator(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateCollectionIterator));
        let p = create_collection_iterator_parameters_of(node.op());
        let iterated_object = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Load the OrderedHashTable from the {receiver}.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_collection_table())),
            iterated_object,
            effect,
            control,
        );
        let table = effect;
        // Create the JSCollectionIterator result.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(JSCollectionIterator::HEADER_SIZE, AllocationType::Young, Type::other_object());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            self.native_context()
                .get_collection_iterator_map(self.broker(), p.collection_kind(), p.iteration_kind())
                .base
                .base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_collection_iterator_table()), table);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_collection_iterator_index()),
            self.jsgraph().zero_constant().to_node_ptr(),
        );
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_bound_function(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateBoundFunction));
        let p = create_bound_function_parameters_of(node.op());
        let arity = p.arity() as i32;
        let map = p.map();
        let bound_target_function = NodeProperties::get_value_input(node, 0);
        let bound_this = NodeProperties::get_value_input(node, 1);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Create the [[BoundArguments]] for the result.
        let mut bound_arguments = self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        if arity > 0 {
            let fixed_array_map = self.broker().fixed_array_map();
            let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
            check!(
                ab.can_allocate_array(arity, fixed_array_map, AllocationType::Young),
                c"ab.CanAllocateArray(arity, fixed_array_map)"
            );
            ab.allocate_array(arity, fixed_array_map, AllocationType::Young);
            for i in 0..arity {
                ab.store(
                    Ptr::to(&mut AccessBuilder::for_fixed_array_slot(i as usize, WriteBarrierKind::FullWriteBarrier)),
                    NodeProperties::get_value_input(node, 2i32.wrapping_add(i)),
                );
            }
            effect = ab.finish();
            bound_arguments = effect;
        }
        // Create the JSBoundFunction result.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(JSBoundFunction::HEADER_SIZE, AllocationType::Young, Type::bound_function());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_bound_function_bound_target_function()), bound_target_function);
        a.store(Ptr::to(&mut AccessBuilder::for_js_bound_function_bound_this()), bound_this);
        a.store(Ptr::to(&mut AccessBuilder::for_js_bound_function_bound_arguments()), bound_arguments);
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_closure(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCreateClosureNode::new(node);
        let shared = n.shared_info();
        let feedback_cell = n.get_feedback_cell_ref_checked(self.broker());
        let effect = n.effect();
        let control = n.control();
        let context = n.context().to_node_ptr();
        // Use inline allocation of closures only for instantiation sites that have
        // seen more than one instantiation, this simplifies the generated code and
        // also serves as a heuristic of which allocation sites benefit from it.
        if !feedback_cell.map(self.broker()).equals(self.broker().many_closures_cell_map().base.base) {
            return Reducer::no_change();
        }
        // Don't inline anything for class constructors.
        if is_class_constructor(shared.kind()) {
            return Reducer::no_change();
        }
        let function_map =
            self.native_context().get_function_map_from_index(self.broker(), shared.function_map_index());
        rt::dcheck!(!function_map.is_inobject_slack_tracking_in_progress());
        rt::dcheck!(!function_map.is_dictionary_map());
        // TODO(saelo): we should embed the dispatch handle directly into the
        // generated code instead of loading it at runtime from the FeedbackCell.
        // This will likely first require GC support though.
        let feedback_cell_node = self.jsgraph().constant_no_hole_object_ref(feedback_cell.base.base, self.broker());
        let dispatch_handle: Ptr<Node> = if shared.has_builtin_id() {
            // This uses a smi constant to store the static dispatch handle, since
            // currently we expect dispatch handles to be encoded as numbers in the
            // deopt metadata.
            // TODO(olivf): Dispatch handles should be supported in deopt metadata.
            self.jsgraph().smi_constant(
                *Ptr::to(&mut self.jsgraph().isolate().builtin_dispatch_handle_builtin(shared.builtin_id()))
                    .value_move() as i32,
            )
        } else {
            effect.assign(
                self.graph().new_node_effect_node_control(
                    self.simplified()
                        .load_field(Ptr::to(&mut AccessBuilder::for_feedback_cell_dispatch_handle_no_write_barrier())),
                    feedback_cell_node,
                    effect,
                    control,
                ),
            )
        };
        // Emit code to allocate the JSFunction instance.
        const { assert!(JSFunctionWithoutPrototype::HEADER_SIZE == 7 * TAGGED_SIZE) };
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect.to_node_ptr(), control.to_node_ptr());
        a.allocate(function_map.instance_size(), AllocationType::Young, Type::callable_function());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            function_map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store_object_ref(Ptr::to(&mut AccessBuilder::for_js_function_shared_function_info()), shared.base.base);
        a.store(Ptr::to(&mut AccessBuilder::for_js_function_context()), context);
        a.store_object_ref(Ptr::to(&mut AccessBuilder::for_js_function_feedback_cell()), feedback_cell.base.base);
        a.store(Ptr::to(&mut AccessBuilder::for_js_function_dispatch_handle_no_write_barrier()), dispatch_handle);
        const { assert!(JSFunctionWithoutPrototype::HEADER_SIZE == 7 * TAGGED_SIZE) };
        if is_js_function_with_prototype(function_map.instance_type()) {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_function_prototype_or_initial_map()),
                self.jsgraph().the_hole_constant().to_node_ptr(),
            );
            const { assert!(JSFunctionWithPrototype::HEADER_SIZE == 8 * TAGGED_SIZE) };
        }
        let mut i: i32 = 0;
        while i < function_map.get_in_object_properties() {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(
                    function_map,
                    i,
                    MachineType::AnyTagged(),
                )),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
            i += 1;
        }
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_iter_result_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateIterResultObject));
        let value = NodeProperties::get_value_input(node, 0);
        let done = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let iterator_result_map = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().iterator_result_map(self.broker()).base.base,
            self.broker(),
        );
        // Emit code to allocate the JSIteratorResult instance.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, self.graph().start());
        a.allocate(JSIteratorResult::SIZE as i32, AllocationType::Young, Type::any());
        a.store(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            iterator_result_map,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_iterator_result_value()), value);
        a.store(Ptr::to(&mut AccessBuilder::for_js_iterator_result_done()), done);
        const { assert!(JSIteratorResult::SIZE as i32 == 5 * TAGGED_SIZE) };
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_string_iterator(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateStringIterator));
        let string = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let map = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().initial_string_iterator_map(self.broker()).base.base,
            self.broker(),
        );
        // Allocate new iterator and attach the iterator to this string.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, self.graph().start());
        a.allocate(size_of::<JSStringIterator>() as i32, AllocationType::Young, Type::other_object());
        a.store(Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))), map);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_string_iterator_string()), string);
        a.store(Ptr::to(&mut AccessBuilder::for_js_string_iterator_index()), self.jsgraph().smi_constant(0));
        const { assert!(JSIteratorResult::SIZE as i32 == 5 * TAGGED_SIZE) };
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_key_value_array(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateKeyValueArray));
        let key = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let array_map = self.jsgraph().constant_no_hole_object_ref(
            self.native_context().js_array_packed_elements_map(self.broker()).base.base,
            self.broker(),
        );
        let length = self.jsgraph().constant_no_hole(2.0);
        let aa = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, self.graph().start());
        aa.allocate_array(2, self.broker().fixed_array_map(), AllocationType::Young);
        aa.store_element_access(
            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::PACKED_ELEMENTS)),
            self.jsgraph().zero_constant().to_node_ptr(),
            key,
        );
        aa.store_element_access(
            Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::PACKED_ELEMENTS)),
            self.jsgraph().one_constant().to_node_ptr(),
            value,
        );
        let elements = aa.finish();
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), elements, self.graph().start());
        a.allocate(JSArray::HEADER_SIZE, AllocationType::Young, Type::any());
        a.store(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            array_map,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(ElementsKind::PACKED_ELEMENTS)),
            length,
        );
        const { assert!(JSArray::HEADER_SIZE == 4 * TAGGED_SIZE) };
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_promise(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreatePromise));
        let effect = NodeProperties::get_effect_input(node, 0);
        let promise_map = self.native_context().promise_function(self.broker()).initial_map(self.broker());
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, self.graph().start());
        a.allocate(promise_map.instance_size(), AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            promise_map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_offset(
                offset_of!(JSPromise, reactions_or_result) as i32,
                WriteBarrierKind::FullWriteBarrier,
            )),
            self.jsgraph().zero_constant().to_node_ptr(),
        );
        const { assert!(PromiseState::Pending as i32 == 0) };
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_offset(
                offset_of!(JSPromise, flags) as i32,
                WriteBarrierKind::FullWriteBarrier,
            )),
            self.jsgraph().zero_constant().to_node_ptr(),
        );
        const { assert!(size_of::<JSPromise>() == (5 * TAGGED_SIZE) as usize) };
        let mut offset = size_of::<JSPromise>() as i32;
        while offset < size_of::<JSPromise>() as i32 + Promise::EMBEDDER_FIELD_COUNT * EMBEDDER_DATA_SLOT_SIZE {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_offset(offset, WriteBarrierKind::FullWriteBarrier)),
                self.jsgraph().zero_constant().to_node_ptr(),
            );
            offset += TAGGED_SIZE;
        }
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_literal_array_or_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSCreateLiteralArray)
                || matches!(node.opcode(), IrOpcodeValue::JSCreateLiteralObject)
        );
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        let effect = n.effect();
        let control = n.control();
        let feedback = self.broker().get_feedback_for_array_or_object_literal(p.feedback());
        if !feedback.is_insufficient() {
            let site = feedback.as_literal().value();
            if !site.boilerplate(self.broker()).has_value() {
                return Reducer::no_change();
            }
            let mut max_properties = MAX_FAST_LITERAL_PROPERTIES;
            let maybe_value = self.try_allocate_fast_literal(
                effect.to_node_ptr(),
                control.to_node_ptr(),
                site.boilerplate(self.broker()).deref(),
                MAX_FAST_LITERAL_DEPTH,
                max_properties.p(),
            );
            if !maybe_value.has_value() {
                return Reducer::no_change();
            }
            self.dependencies().depend_on_elements_kinds(site);
            let value = effect.assign(*maybe_value.value_mut());
            self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_empty_literal_array(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCreateEmptyLiteralArrayNode::new(node);
        let p = n.parameters();
        let feedback = self.broker().get_feedback_for_array_or_object_literal(p.feedback());
        if !feedback.is_insufficient() {
            let site = feedback.as_literal().value();
            rt::dcheck!(!site.points_to_literal());
            let initial_map = self.native_context().get_initial_js_array_map(self.broker(), site.get_elements_kind());
            self.dependencies().depend_on_elements_kind(site);
            let length = self.jsgraph().zero_constant().to_node_ptr();
            rt::dcheck!(!initial_map.is_inobject_slack_tracking_in_progress());
            rt::local!(
                slack_tracking_prediction =
                    SlackTrackingPrediction::construct(initial_map, initial_map.instance_size())
            );
            return self.reduce_new_array_i32(
                node,
                length,
                0,
                initial_map,
                initial_map.elements_kind(),
                slack_tracking_prediction,
                Ptr::to(&mut FeedbackSource::new()),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_empty_literal_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateEmptyLiteralObject));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        // Retrieve the initial map for the object.
        let map = self.native_context().object_function(self.broker()).initial_map(self.broker());
        rt::dcheck!(!map.is_dictionary_map());
        rt::dcheck!(!map.is_inobject_slack_tracking_in_progress());
        let js_object_map = self.jsgraph().constant_no_hole_object_ref(map.base.base, self.broker());
        // Setup elements and properties.
        let elements = self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        // Perform the allocation of the actual JSArray object.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(map.instance_size(), AllocationType::Young, Type::any());
        a.store(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            js_object_map,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
        let mut i: i32 = 0;
        while i < map.get_in_object_properties() {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_in_object_property(map, i, MachineType::AnyTagged())),
                self.jsgraph().undefined_constant().to_node_ptr(),
            );
            i += 1;
        }
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_literal_regexp(&self, node: Ptr<Node>) -> Reduction {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.parameters();
        let effect = n.effect();
        let control = n.control();
        let feedback = self.broker().get_feedback_for_regexp_literal(p.feedback());
        if !feedback.is_insufficient() {
            let literal = feedback.as_regexp_literal().value();
            let value =
                effect.assign(self.allocate_literal_regexp(effect.to_node_ptr(), control.to_node_ptr(), literal));
            self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_get_template_object(&self, node: Ptr<Node>) -> Reduction {
        let n = JSGetTemplateObjectNode::new(node);
        let parameters = n.parameters();
        let feedback = self.broker().get_feedback_for_template_object(parameters.feedback());
        // TODO(v8:7790): Consider not generating JSGetTemplateObject operator
        // in the BytecodeGraphBuilder in the first place, if template_object is not
        // available.
        if feedback.is_insufficient() {
            return Reducer::no_change();
        }
        let template_object = feedback.as_template_object().value();
        let value = self.jsgraph().constant_no_hole_object_ref(template_object.base.base.base.base, self.broker());
        self.replace_with_value(node, value, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(value)
    }

    /// Whether this lowers JSCreateFunctionContext to an inline allocation, with
    /// undefined in each of the {slot_count} slots.
    pub unsafe fn can_allocate_function_context_inline(slot_count: i32) -> bool {
        slot_count < FUNCTION_CONTEXT_ALLOCATION_LIMIT
    }

    pub unsafe fn reduce_js_create_function_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateFunctionContext));
        let parameters = create_function_context_parameters_of(node.op());
        let scope_info = parameters.scope_info();
        let slot_count = parameters.slot_count();
        let scope_type = parameters.scope_type();
        // Use inline allocation for function contexts up to a size limit.
        if Self::can_allocate_function_context_inline(slot_count) {
            // JSCreateFunctionContext[slot_count < limit]](fun)
            let effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            let context = NodeProperties::get_context_input(node);
            let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
            // Ensure fully covered.
            const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2) };
            let context_length = slot_count.wrapping_add(ContextField::MIN_CONTEXT_SLOTS as i32);
            match scope_type {
                ScopeType::EVAL_SCOPE => {
                    a.allocate_context(context_length, self.native_context().eval_context_map(self.broker()));
                }
                ScopeType::FUNCTION_SCOPE => {
                    a.allocate_context(context_length, self.native_context().function_context_map(self.broker()));
                }
                _ => {
                    unreachable!();
                }
            }
            a.store_object_ref(
                Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize)),
                scope_info.base.base,
            );
            a.store(Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize)), context);
            for i in ContextField::MIN_CONTEXT_SLOTS as i32..context_length {
                a.store(
                    Ptr::to(&mut AccessBuilder::for_context_slot(i as usize)),
                    self.jsgraph().undefined_constant().to_node_ptr(),
                );
            }
            self.relax_controls(node, Ptr::null());
            a.finish_and_change(node);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_create_with_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateWithContext));
        let scope_info = scope_info_of(node.op());
        let extension = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let context = NodeProperties::get_context_input(node);
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        // Ensure fully covered.
        const { assert!(ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32 == 3) };
        a.allocate_context(
            ContextField::MIN_CONTEXT_EXTENDED_SLOTS as i32,
            self.native_context().with_context_map(self.broker()),
        );
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize)),
            scope_info.base.base,
        );
        a.store(Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize)), context);
        a.store(Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::EXTENSION_INDEX as usize)), extension);
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_catch_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateCatchContext));
        let scope_info = scope_info_of(node.op());
        let exception = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let context = NodeProperties::get_context_input(node);
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        // Ensure fully covered.
        const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2) };
        a.allocate_context(
            ContextField::MIN_CONTEXT_SLOTS as i32 + 1,
            self.native_context().catch_context_map(self.broker()),
        );
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize)),
            scope_info.base.base,
        );
        a.store(Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize)), context);
        a.store(Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::THROWN_OBJECT_INDEX as usize)), exception);
        self.relax_controls(node, Ptr::null());
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_create_block_context(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateBlockContext));
        let scope_info = scope_info_of(node.op());
        let context_length = scope_info.context_length();
        // Use inline allocation for block contexts up to a size limit.
        if context_length < BLOCK_CONTEXT_ALLOCATION_LIMIT {
            // JSCreateBlockContext[scope[length < limit]](fun)
            let effect = NodeProperties::get_effect_input(node, 0);
            let control = NodeProperties::get_control_input(node, 0);
            let context = NodeProperties::get_context_input(node);
            let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
            // Ensure fully covered.
            const { assert!(ContextField::MIN_CONTEXT_SLOTS as i32 == 2) };
            a.allocate_context(context_length, self.native_context().block_context_map(self.broker()));
            a.store_object_ref(
                Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::SCOPE_INFO_INDEX as usize)),
                scope_info.base.base,
            );
            a.store(Ptr::to(&mut AccessBuilder::for_context_slot(ContextField::PREVIOUS_INDEX as usize)), context);
            for i in ContextField::MIN_CONTEXT_SLOTS as i32..context_length {
                a.store(
                    Ptr::to(&mut AccessBuilder::for_context_slot(i as usize)),
                    self.jsgraph().undefined_constant().to_node_ptr(),
                );
            }
            self.relax_controls(node, Ptr::null());
            a.finish_and_change(node);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }
}

pub unsafe fn get_object_create_map(broker: Ptr<JSHeapBroker>, prototype: HeapObjectRef) -> OptionalMapRef {
    let standard_map = broker.target_native_context().object_function(broker).initial_map(broker);
    if prototype.equals(standard_map.prototype(broker).base) {
        return OptionalMapRef::from_ref_map_ref(standard_map);
    }
    if matches!(prototype.map(broker).oddball_type(broker), OddballType::Null) {
        return OptionalMapRef::from_ref_map_ref(
            broker.target_native_context().slow_object_with_null_prototype_map(broker),
        );
    }
    if prototype.is_js_object() {
        return prototype.as_js_object().get_object_create_map(broker);
    }
    OptionalMapRef::new()
}

impl JSCreateLowering {
    pub unsafe fn reduce_js_create_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateObject));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let prototype = NodeProperties::get_value_input(node, 0);
        let prototype_type = NodeProperties::get_type(prototype);
        if !prototype_type.is_heap_constant() {
            return Reducer::no_change();
        }
        let prototype_const = prototype_type.as_heap_constant().ref_();
        let maybe_instance_map = get_object_create_map(self.broker(), prototype_const);
        if !maybe_instance_map.to_bool() {
            return Reducer::no_change();
        }
        let instance_map = maybe_instance_map.value();
        let mut properties = self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        if instance_map.is_dictionary_map() {
            rt::dcheck!(matches!(prototype_const.map(self.broker()).oddball_type(self.broker()), OddballType::Null));
            // Allocate an empty NameDictionary as backing store for the properties.
            let map = self.broker().name_dictionary_map();
            let capacity = HashTableBase::compute_capacity(NameDictionary::INITIAL_CAPACITY as u32) as i32;
            rt::dcheck!(is_power_of_two_i32(capacity));
            let length = HashTable::<NameDictionary, NameDictionaryShape>::entry_to_index::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            >(InternalIndex::new(capacity as usize));
            let size = <TaggedArrayBase<FixedArray, Object>>::size_for(length);
            let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
            a.allocate(size, AllocationType::Young, Type::any());
            a.store_object_ref(
                Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                map.base.base,
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy()),
                self.jsgraph().uint32_constant(length as u32),
            );
            // Initialize HashTable fields.
            a.store(
                Ptr::to(&mut AccessBuilder::for_hash_table_base_number_of_elements()),
                self.jsgraph().smi_constant(0),
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_hash_table_base_number_of_deleted_element()),
                self.jsgraph().smi_constant(0),
            );
            a.store(Ptr::to(&mut AccessBuilder::for_hash_table_base_capacity()), self.jsgraph().smi_constant(capacity));
            // Initialize Dictionary fields.
            a.store(
                Ptr::to(&mut AccessBuilder::for_dictionary_next_enumeration_index()),
                self.jsgraph().smi_constant(PropertyDetails::INITIAL_INDEX),
            );
            a.store(
                Ptr::to(&mut AccessBuilder::for_dictionary_object_hash_index()),
                self.jsgraph().smi_constant(PropertyArray::NO_HASH_SENTINEL),
            );
            // Initialize NameDictionary fields.
            a.store(
                Ptr::to(&mut AccessBuilder::for_name_dictionary_flags_index()),
                self.jsgraph().smi_constant(NameDictionary::FLAGS_DEFAULT),
            );
            // Initialize the Properties fields.
            let undefined = self.jsgraph().undefined_constant().to_node_ptr();
            const {
                assert!(
                    HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX
                        == NameDictionary::FLAGS_INDEX + 1
                )
            };
            for index in HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX..length {
                a.store(
                    Ptr::to(&mut AccessBuilder::for_fixed_array_slot(index as usize, WriteBarrierKind::NoWriteBarrier)),
                    undefined,
                );
            }
            effect = a.finish();
            properties = effect;
        }
        let instance_size = instance_map.instance_size();
        if instance_size > MAX_REGULAR_HEAP_OBJECT_SIZE {
            return Reducer::no_change();
        }
        check!(
            !instance_map.is_inobject_slack_tracking_in_progress(),
            c"!instance_map.IsInobjectSlackTrackingInProgress()"
        );
        // Emit code to allocate the JSObject instance for the given
        // {instance_map}.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(instance_size, AllocationType::Young, Type::any());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            instance_map.base.base,
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()), properties);
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        // Initialize Object fields.
        let undefined = self.jsgraph().undefined_constant().to_node_ptr();
        let mut offset = JSObject::HEADER_SIZE;
        while offset < instance_size {
            a.store(
                Ptr::to(&mut AccessBuilder::for_js_object_offset(offset, WriteBarrierKind::NoWriteBarrier)),
                undefined,
            );
            offset += TAGGED_SIZE;
        }
        effect = a.finish();
        let value = effect;
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_create_string_wrapper(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSCreateStringWrapper));
        let effect = NodeProperties::get_effect_input(node, 0);
        let primitive_value = NodeProperties::get_value_input(node, 0);
        let map = self.native_context().string_function(self.broker()).initial_map(self.broker());
        rt::dcheck!(map.instance_size() as i128 == size_of::<JSPrimitiveWrapper>() as i128);
        check!(!map.is_inobject_slack_tracking_in_progress(), c"!map.IsInobjectSlackTrackingInProgress()");
        // Emit code to allocate the JSPrimitiveWrapper instance for the given {map}.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, self.graph().start());
        a.allocate(size_of::<JSPrimitiveWrapper>() as i32, AllocationType::Young, Type::string_wrapper());
        a.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            map.base.base,
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_js_primitive_wrapper_value()), primitive_value);
        a.finish_and_change(node);
        Reducer::changed(node)
    }

    /// The following functions all return nullptr iff there are too many arguments
    /// for inline allocation.
    /// Helper that allocates a FixedArray holding argument values recorded in the
    /// given {frame_state}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_arguments(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        frame_state: FrameState,
    ) -> Ptr<Node> {
        let state_info = *frame_state.frame_state_info();
        let argument_count = state_info.parameter_count_without_receiver() as i32;
        if argument_count == 0 {
            return self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let parameters_access = StateValuesAccess::new(parameters);
        let parameters_it = parameters_access.begin_without_receiver();
        // Actually allocate the backing store.
        let fixed_array_map = self.broker().fixed_array_map();
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        if !ab.can_allocate_array(argument_count, fixed_array_map, AllocationType::Young) {
            return Ptr::null();
        }
        ab.allocate_array(argument_count, fixed_array_map, AllocationType::Young);
        let mut i: i32 = 0;
        while i < argument_count {
            rt::dcheck!(!parameters_it.node().is_null());
            ab.store_element_access(
                Ptr::to(&mut AccessBuilder::for_fixed_array_element()),
                self.jsgraph().constant_no_hole(i as f64),
                parameters_it.node(),
            );
            i += 1;
            parameters_it.inc();
        }
        ab.finish()
    }

    /// Helper that allocates a FixedArray holding argument values recorded in the
    /// given {frame_state}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_rest_arguments(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        frame_state: FrameState,
        start_index: i32,
    ) -> Ptr<Node> {
        let state_info = *frame_state.frame_state_info();
        let argument_count = state_info.parameter_count_without_receiver() as i32;
        let num_elements = argument_count.wrapping_sub(start_index).max(0);
        if num_elements == 0 {
            return self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let parameters_access = StateValuesAccess::new(parameters);
        let parameters_it = parameters_access.begin_without_receiver_and_skip(start_index);
        // Actually allocate the backing store.
        let fixed_array_map = self.broker().fixed_array_map();
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        if !ab.can_allocate_array(num_elements, fixed_array_map, AllocationType::Young) {
            return Ptr::null();
        }
        ab.allocate_array(num_elements, fixed_array_map, AllocationType::Young);
        let mut i: i32 = 0;
        while i < num_elements {
            rt::dcheck!(!parameters_it.node().is_null());
            ab.store_element_access(
                Ptr::to(&mut AccessBuilder::for_fixed_array_element()),
                self.jsgraph().constant_no_hole(i as f64),
                parameters_it.node(),
            );
            i += 1;
            parameters_it.inc();
        }
        ab.finish()
    }

    /// Helper that allocates a FixedArray serving as a parameter map for values
    /// recorded in the given {frame_state}. Some elements map to slots within the
    /// given {context}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_aliased_arguments(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        frame_state: FrameState,
        parameter_count_without_receiver: i32,
        context: Ptr<Node>,
        shared: SharedFunctionInfoRef,
        has_aliased_arguments: Ptr<bool>,
    ) -> Ptr<Node> {
        let state_info = *frame_state.frame_state_info();
        let argument_count = state_info.parameter_count_without_receiver() as i32;
        if argument_count == 0 {
            return self.jsgraph().empty_fixed_array_constant().to_node_ptr();
        }
        // If there is no aliasing, the arguments object elements are not special in
        // any way, we can just return an unmapped backing store instead.
        if parameter_count_without_receiver == 0 {
            return self.try_allocate_arguments(effect, control, frame_state);
        }
        // Calculate number of argument values being aliased/mapped.
        let mapped_count = argument_count.min(parameter_count_without_receiver);
        *has_aliased_arguments.m() = true;
        let sloppy_arguments_elements_map = self.broker().sloppy_arguments_elements_map();
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        if !ab.can_allocate_sloppy_argument_elements(mapped_count, sloppy_arguments_elements_map, AllocationType::Young)
        {
            return Ptr::null();
        }
        let fixed_array_map = self.broker().fixed_array_map();
        if !ab.can_allocate_array(argument_count, fixed_array_map, AllocationType::Young) {
            return Ptr::null();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let parameters_access = StateValuesAccess::new(parameters);
        let parameters_it = parameters_access.begin_without_receiver_and_skip(mapped_count);
        // The unmapped argument values recorded in the frame state are stored yet
        // another indirection away and then linked into the parameter map below,
        // whereas mapped argument values are replaced with a hole instead.
        ab.allocate_array(argument_count, fixed_array_map, AllocationType::Young);
        for i in 0..mapped_count {
            ab.store_element_access(
                Ptr::to(&mut AccessBuilder::for_fixed_array_element()),
                self.jsgraph().constant_no_hole(i as f64),
                self.jsgraph().the_hole_constant().to_node_ptr(),
            );
        }
        let mut i = mapped_count;
        while i < argument_count {
            rt::dcheck!(!parameters_it.node().is_null());
            ab.store_element_access(
                Ptr::to(&mut AccessBuilder::for_fixed_array_element()),
                self.jsgraph().constant_no_hole(i as f64),
                parameters_it.node(),
            );
            i += 1;
            parameters_it.inc();
        }
        let arguments = ab.finish();
        // Actually allocate the backing store.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), arguments, control);
        a.allocate_sloppy_argument_elements(mapped_count, sloppy_arguments_elements_map, AllocationType::Young);
        a.store(Ptr::to(&mut AccessBuilder::for_sloppy_arguments_elements_context()), context);
        a.store(Ptr::to(&mut AccessBuilder::for_sloppy_arguments_elements_arguments()), arguments);
        for i in 0..mapped_count {
            let idx = shared
                .context_parameters_start()
                .wrapping_add(parameter_count_without_receiver)
                .wrapping_sub(1)
                .wrapping_sub(i);
            a.store_element_access(
                Ptr::to(&mut AccessBuilder::for_sloppy_arguments_elements_mapped_entry()),
                self.jsgraph().constant_no_hole(i as f64),
                self.jsgraph().constant_no_hole(idx as f64),
            );
        }
        a.finish()
    }

    /// Helper that allocates a FixedArray serving as a parameter map for values
    /// unknown at compile-time, the true {arguments_length} and {arguments_frame}
    /// values can only be determined dynamically at run-time and are provided.
    /// Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn try_allocate_aliased_arguments_node(
        &self,
        mut effect: Ptr<Node>,
        control: Ptr<Node>,
        context: Ptr<Node>,
        arguments_length: Ptr<Node>,
        parameter_count_without_receiver: i32,
        shared: SharedFunctionInfoRef,
        has_aliased_arguments: Ptr<bool>,
    ) -> Ptr<Node> {
        // If there is no aliasing, the arguments object elements are not
        // special in any way, we can just return an unmapped backing store.
        if parameter_count_without_receiver == 0 {
            return self.graph().new_node_with_2_nodes(
                self.simplified()
                    .new_arguments_elements(CreateArgumentsType::UnmappedArguments, parameter_count_without_receiver),
                arguments_length,
                effect,
            );
        }
        let mapped_count = parameter_count_without_receiver;
        let sloppy_arguments_elements_map = self.broker().sloppy_arguments_elements_map();
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        if !ab.can_allocate_sloppy_argument_elements(mapped_count, sloppy_arguments_elements_map, AllocationType::Young)
        {
            return Ptr::null();
        }
        // From here on we are going to allocate a mapped (aka. aliased) elements
        // backing store. We do not statically know how many arguments exist, but
        // dynamically selecting the hole for some of the "mapped" elements allows
        // using a static shape for the parameter map.
        *has_aliased_arguments.m() = true;
        // The unmapped argument values are stored yet another indirection away and
        // then linked into the parameter map below, whereas mapped argument values
        // (i.e. the first {mapped_count} elements) are replaced with a hole instead.
        effect = self.graph().new_node_with_2_nodes(
            self.simplified().new_arguments_elements(CreateArgumentsType::MappedArguments, mapped_count),
            arguments_length,
            effect,
        );
        let arguments = effect;
        // Actually allocate the backing store.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate_sloppy_argument_elements(mapped_count, sloppy_arguments_elements_map, AllocationType::Young);
        a.store(Ptr::to(&mut AccessBuilder::for_sloppy_arguments_elements_context()), context);
        a.store(Ptr::to(&mut AccessBuilder::for_sloppy_arguments_elements_arguments()), arguments);
        for i in 0..mapped_count {
            let idx = shared
                .context_parameters_start()
                .wrapping_add(parameter_count_without_receiver)
                .wrapping_sub(1)
                .wrapping_sub(i);
            let value = self.graph().new_node_node_t_node_operator(
                self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_2_nodes(
                    self.simplified().number_less_than(),
                    self.jsgraph().constant_no_hole(i as f64),
                    arguments_length,
                ),
                self.jsgraph().constant_no_hole(idx as f64),
                self.jsgraph().the_hole_constant(),
            );
            a.store_element_access(
                Ptr::to(&mut AccessBuilder::for_sloppy_arguments_elements_mapped_entry()),
                self.jsgraph().constant_no_hole(i as f64),
                value,
            );
        }
        a.finish()
    }

    pub unsafe fn allocate_elements(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        elements_kind: ElementsKind,
        capacity: i32,
    ) -> Ptr<Node> {
        rt::dcheck!(1 <= capacity);
        rt::dcheck!(capacity <= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY);
        let elements_map: Handle_2<Map> = if is_double_elements_kind(elements_kind) {
            self.factory().fixed_double_array_map()
        } else {
            self.factory().fixed_array_map()
        };
        let access: ElementAccess = if is_double_elements_kind(elements_kind) {
            AccessBuilder::for_fixed_double_array_element()
        } else {
            AccessBuilder::for_fixed_array_element()
        };
        let value = self.jsgraph().the_hole_constant().to_node_ptr();
        // Actually allocate the backing store.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate_array(capacity, make_ref_handle(self.broker(), elements_map), AllocationType::Young);
        for i in 0..capacity {
            let index = self.jsgraph().constant_no_hole(i as f64);
            a.store_element_access(access.p(), index, value);
        }
        a.finish()
    }

    pub unsafe fn allocate_elements_node(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        elements_kind: ElementsKind,
        values: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
    ) -> Ptr<Node> {
        let capacity = values.size() as i32;
        rt::dcheck!(1 <= capacity);
        rt::dcheck!(capacity <= JSArray::INITIAL_MAX_FAST_ELEMENT_ARRAY);
        let elements_map: Handle_2<Map> = if is_double_elements_kind(elements_kind) {
            self.factory().fixed_double_array_map()
        } else {
            self.factory().fixed_array_map()
        };
        let access: ElementAccess = if is_double_elements_kind(elements_kind) {
            AccessBuilder::for_fixed_double_array_element()
        } else {
            AccessBuilder::for_fixed_array_element()
        };
        // Actually allocate the backing store.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate_array(capacity, make_ref_handle(self.broker(), elements_map), AllocationType::Young);
        for i in 0..capacity {
            let index = self.jsgraph().constant_no_hole(i as f64);
            a.store_element_access(access.p(), index, *values.index(i as usize));
        }
        a.finish()
    }

    pub unsafe fn try_allocate_fast_literal(
        &self,
        mut effect: Ptr<Node>,
        control: Ptr<Node>,
        boilerplate: JSObjectRef,
        max_depth: i32,
        max_properties: Ptr<i32>,
    ) -> optional_2<Ptr<Node>> {
        rt::dcheck!(max_depth >= 0);
        rt::dcheck!(*max_properties >= 0);
        if max_depth == 0 {
            return optional_2::new();
        }
        // Prevent concurrent migrations of boilerplate objects.
        rt::object!(boilerplate_access_guard = BoilerplateMigrationGuardIfNeeded::construct(self.broker()));
        // Now that we hold the migration lock, get the current map.
        let boilerplate_map = boilerplate.map(self.broker());
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        self.dependencies().depend_on_object_slot_value(
            boilerplate.base.base,
            offset_of!(HeapObject, map) as i32,
            boilerplate_map.base.base,
        );
        let current_boilerplate_map = boilerplate.map_direct_read(self.broker());
        if !current_boilerplate_map.has_value()
            || !Ptr::to(&mut current_boilerplate_map.arrow()).arrow().equals(boilerplate_map.base.base)
        {
            return optional_2::new();
        }
        // Bail out if the boilerplate map has been deprecated.  The map could of
        // course be deprecated at some point after the line below, but it's not a
        // correctness issue -- it only means the literal won't be created with the
        // most up to date map(s).
        if boilerplate_map.is_deprecated() {
            return optional_2::new();
        }
        // We currently only support in-object properties.
        if matches!(boilerplate.map(self.broker()).elements_kind(), ElementsKind::DICTIONARY_ELEMENTS)
            || boilerplate.map(self.broker()).is_dictionary_map()
            || !boilerplate.raw_properties_or_hash(self.broker()).has_value()
        {
            return optional_2::new();
        }
        let properties = boilerplate.raw_properties_or_hash(self.broker()).deref_object_ref();
        let empty = properties.is_smi()
            || properties.equals(self.broker().empty_fixed_array().base.base.base)
            || properties.equals(self.broker().empty_property_array().base);
        if !empty {
            return optional_2::new();
        }
        // Compute the in-object properties to store first (might have effects).
        let inobject_fields = ZoneVector::<pair<FieldAccess, Ptr<Node>>>::new(self.zone());
        inobject_fields.reserve(boilerplate_map.get_in_object_properties() as usize);
        let boilerplate_nof = boilerplate_map.number_of_own_descriptors();
        let range = InternalIndexRange::new(boilerplate_nof as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let property_details = boilerplate_map.get_property_details(self.broker(), i);
                if !matches!(property_details.location(), PropertyLocation::Field) {
                    break 'next;
                }
                rt::dcheck!(matches!(property_details.kind(), PropertyKind::Data));
                let v = *max_properties;
                *max_properties.m() = v.wrapping_sub(1);
                if v == 0 {
                    return optional_2::new();
                }
                let property_name = boilerplate_map.get_property_key(self.broker(), i);
                let mut index = FieldIndex::for_details(boilerplate_map.object().deref(), property_details);
                let const_field_info = ConstFieldInfo::with_owner_map(boilerplate_map);
                rt::local!(
                    access = FieldAccess::construct(
                        BaseTaggedness::TaggedBase,
                        index.offset(),
                        MaybeHandle::from_handle(property_name.object()),
                        OptionalMapRef::new(),
                        Type::any(),
                        MachineType::AnyTagged(),
                        WriteBarrierKind::FullWriteBarrier,
                        c"TryAllocateFastLiteral".p(),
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
                let maybe_boilerplate_value = boilerplate.raw_inobject_property_at(self.broker(), index);
                if !maybe_boilerplate_value.has_value() {
                    return optional_2::new();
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
                let uninitialized_marker = self.broker().uninitialized_value().base;
                if boilerplate_value.equals(uninitialized_marker) || boilerplate_value.is_uninitialized_heap_number() {
                    access.m().const_field_info = ConstFieldInfo::none();
                }
                let value: Ptr<Node> = if boilerplate_value.is_js_object() {
                    let boilerplate_object = boilerplate_value.as_js_object();
                    let maybe_value = self.try_allocate_fast_literal(
                        effect,
                        control,
                        boilerplate_object,
                        max_depth.wrapping_sub(1),
                        max_properties,
                    );
                    if !maybe_value.has_value() {
                        return optional_2::new();
                    }
                    effect = *maybe_value.value_mut();
                    effect
                } else if property_details.representation().is_double() {
                    // Allocate a mutable or uninitialized HeapNumber and store the value
                    // into it.
                    let is_uninitialized = boilerplate_value.is_uninitialized_heap_number();
                    let map: MapRef = if is_uninitialized {
                        self.broker().uninitialized_heap_number_map()
                    } else {
                        self.broker().heap_number_map()
                    };
                    let number: f64 = if is_uninitialized { 0.0 } else { boilerplate_value.as_heap_number().value() };
                    let builder = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                    builder.allocate(size_of::<HeapNumber>() as i32, AllocationType::Young, Type::any());
                    builder.store_object_ref(
                        Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                        map.base.base,
                    );
                    builder.store(
                        Ptr::to(&mut AccessBuilder::for_heap_number_value()),
                        self.jsgraph().constant_no_hole(number),
                    );
                    effect = builder.finish();
                    effect
                } else {
                    // It's fine to store the 'uninitialized' marker into a Smi field since
                    // it will get overwritten anyways and the store's MachineType (any_tagged)
                    // is compatible with it.
                    rt::dcheck!(
                        !(property_details.representation().is_smi() && !boilerplate_value.is_smi())
                            || boilerplate_value.equals(uninitialized_marker)
                    );
                    self.jsgraph().constant_maybe_hole(boilerplate_value, self.broker())
                };
                inobject_fields.push_back(Ptr::to(&mut make_pair::<
                    Ptr<FieldAccess>,
                    Ptr<Ptr<Node>>,
                    _,
                    _,
                    FieldAccess,
                    Ptr<Node>,
                >(access, value)));
            }
            begin.inc();
        }
        // Fill slack at the end of the boilerplate object with filler maps.
        let boilerplate_length = boilerplate_map.get_in_object_properties();
        let mut index = inobject_fields.size() as i32;
        while index < boilerplate_length {
            rt::dcheck!(!false);
            // TODO(wenyuzhao): Fix incorrect MachineType when V8_MAP_PACKING is
            // enabled.
            let mut access =
                AccessBuilder::for_js_object_in_object_property(boilerplate_map, index, MachineType::AnyTagged());
            let value =
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().one_pointer_filler_map()));
            inobject_fields.push_back(Ptr::to(&mut make_pair::<
                Ptr<FieldAccess>,
                Ptr<Ptr<Node>>,
                _,
                _,
                FieldAccess,
                Ptr<Node>,
            >(access.p(), value)));
            index += 1;
        }
        // Setup the elements backing store.
        let maybe_elements =
            self.try_allocate_fast_literal_elements(effect, control, boilerplate, max_depth, max_properties);
        if !maybe_elements.has_value() {
            return optional_2::new();
        }
        let elements = *maybe_elements.value_mut();
        if elements.op().effect_output_count() > 0 {
            effect = elements;
        }
        // Actually allocate and initialize the object.
        let builder = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        builder.allocate(
            boilerplate_map.instance_size(),
            AllocationType::Young,
            Type::for_(boilerplate_map, self.broker()),
        );
        builder.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            boilerplate_map.base.base,
        );
        builder.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        builder.store(Ptr::to(&mut AccessBuilder::for_js_object_elements()), elements);
        if boilerplate.is_js_array() {
            let boilerplate_array = boilerplate.as_js_array();
            builder.store_object_ref(
                Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(
                    boilerplate_array.map(self.broker()).elements_kind(),
                )),
                boilerplate_array.get_boilerplate_length(self.broker()),
            );
        }
        for inobject_field in rt::each(inobject_fields.begin_mut(), inobject_fields.end_mut()) {
            builder.store(inobject_field.first.p(), inobject_field.second);
        }
        optional_2::from_value(builder.finish())
    }

    pub unsafe fn try_allocate_fast_literal_elements(
        &self,
        mut effect: Ptr<Node>,
        control: Ptr<Node>,
        boilerplate: JSObjectRef,
        max_depth: i32,
        max_properties: Ptr<i32>,
    ) -> optional_2<Ptr<Node>> {
        rt::dcheck!(max_depth > 0);
        rt::dcheck!(*max_properties >= 0);
        let maybe_boilerplate_elements = boilerplate.elements(self.broker(), RELAXED_LOAD);
        if !maybe_boilerplate_elements.has_value() {
            return optional_2::new();
        }
        let boilerplate_elements = maybe_boilerplate_elements.value();
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        self.dependencies().depend_on_object_slot_value(
            boilerplate.base.base,
            offset_of!(JSObject, elements) as i32,
            boilerplate_elements.base.base,
        );
        // Empty or copy-on-write elements just store a constant.
        let elements_length = boilerplate_elements.length();
        let elements_map = boilerplate_elements.map(self.broker());
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        self.dependencies().depend_on_object_slot_value(
            boilerplate_elements.base,
            offset_of!(HeapObject, map) as i32,
            elements_map.base.base,
        );
        if boilerplate_elements.length() == 0 || elements_map.is_fixed_cow_array_map(self.broker()) {
            return optional_2::from_value(
                self.jsgraph().constant_no_hole_object_ref(boilerplate_elements.base.base, self.broker()),
            );
        }
        // Compute the elements to store first (might have effects).
        let elements_values = NodeVector::with_size_usize_zone(elements_length as usize, self.zone());
        if boilerplate_elements.is_fixed_double_array() {
            let size =
                <PrimitiveArrayBase<FixedDoubleArray, f64>>::size_for(boilerplate_elements.length() as i32) as u32;
            if size > MAX_REGULAR_HEAP_OBJECT_SIZE as u32 {
                return optional_2::new();
            }
            let elements = boilerplate_elements.as_fixed_double_array();
            for i in 0..elements_length {
                let value = elements.get_from_immutable_fixed_double_array(i as i32);
                *elements_values.index_mut(i as usize).m() = if value.is_hole_nan() {
                    self.jsgraph().the_hole_constant().to_node_ptr()
                } else {
                    self.jsgraph().constant_no_hole(value.get_scalar())
                };
            }
        } else {
            let elements = boilerplate_elements.as_fixed_array();
            for i in 0..elements_length {
                let v = *max_properties;
                *max_properties.m() = v.wrapping_sub(1);
                if v == 0 {
                    return optional_2::new();
                }
                let element_value = elements.try_get(self.broker(), i);
                if !element_value.has_value() {
                    return optional_2::new();
                }
                if Ptr::to(&mut element_value.arrow_object_ref()).arrow().is_js_object() {
                    let object = self.try_allocate_fast_literal(
                        effect,
                        control,
                        Ptr::to(&mut element_value.arrow_object_ref()).arrow().as_js_object(),
                        max_depth.wrapping_sub(1),
                        max_properties,
                    );
                    if !object.has_value() {
                        return optional_2::new();
                    }
                    effect = *object.deref_mut();
                    *elements_values.index_mut(i as usize).m() = effect;
                } else {
                    *elements_values.index_mut(i as usize).m() =
                        self.jsgraph().constant_maybe_hole(element_value.deref_object_ref(), self.broker());
                }
            }
        }
        // Allocate the backing store array and store the elements.
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        check!(
            ab.can_allocate_array(elements_length as i32, elements_map, AllocationType::Young),
            c"ab.CanAllocateArray(elements_length, elements_map, AllocationType::kYoung)"
        );
        ab.allocate_array(elements_length as i32, elements_map, AllocationType::Young);
        let access: ElementAccess = if boilerplate_elements.is_fixed_double_array() {
            AccessBuilder::for_fixed_double_array_element()
        } else {
            AccessBuilder::for_fixed_array_element()
        };
        for i in 0..elements_length {
            ab.store_element_access(
                access.p(),
                self.jsgraph().constant_no_hole(i as f64),
                *elements_values.index_mut(i as usize),
            );
        }
        optional_2::from_value(ab.finish())
    }

    pub unsafe fn allocate_literal_regexp(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        boilerplate: RegExpBoilerplateDescriptionRef,
    ) -> Ptr<Node> {
        let initial_map = self.native_context().regexp_function(self.broker()).initial_map(self.broker());
        // Sanity check that JSRegExp object layout hasn't changed.
        const { assert!(offset_of!(JSRegExp, data) == JSObject::HEADER_SIZE as usize) };
        const { assert!(offset_of!(JSRegExp, flags) == offset_of!(JSRegExp, data) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::HEADER_SIZE as usize == offset_of!(JSRegExp, flags) + TAGGED_SIZE as usize) };
        const { assert!(JSRegExp::LAST_INDEX_OFFSET == JSRegExp::HEADER_SIZE) };
        rt::dcheck!(JSRegExp::size() == JSRegExp::LAST_INDEX_OFFSET + TAGGED_SIZE);
        let builder = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        builder.allocate(JSRegExp::size(), AllocationType::Young, Type::for_(initial_map, self.broker()));
        builder.store_object_ref(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            initial_map.base.base,
        );
        builder.store(
            Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        builder.store(
            Ptr::to(&mut AccessBuilder::for_js_object_elements()),
            self.jsgraph().empty_fixed_array_constant().to_node_ptr(),
        );
        builder
            .store_object_ref(Ptr::to(&mut AccessBuilder::for_js_regexp_data()), boilerplate.data(self.broker()).base);
        builder.store(
            Ptr::to(&mut AccessBuilder::for_js_regexp_flags()),
            self.jsgraph().smi_constant(boilerplate.flags()),
        );
        builder.store(
            Ptr::to(&mut AccessBuilder::for_js_regexp_last_index()),
            self.jsgraph().smi_constant(JSRegExp::INITIAL_LAST_INDEX_VALUE),
        );
        builder.finish()
    }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.jsgraph().isolate().factory() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.broker().dependencies() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }

    pub unsafe fn native_context(&self) -> NativeContextRef { self.broker().target_native_context() }
}
