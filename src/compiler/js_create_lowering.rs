// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-create-lowering.cc, src/compiler/js-create-lowering.h

use crate::instance_types;
use crate::include::v8_internal::kExternalPointerNullTag;
use crate::include::v8_promise::Promise;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::__Cr_vector_Node_ptr_6063a;
use crate::lib::initializer_list::initializer_list;
use crate::opaque::{JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::common::globals::{
    CollectionKind, EVAL_SCOPE, FUNCTION_SCOPE, IterationKind, allocation_type, branch_hint, collection_kind,
    create_arguments_type, iteration_kind, kEmbedderDataSlotSize, kMaxRegularHeapObjectSize, kRelaxedLoad, kTaggedSize,
    silence_nan_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, FrameState, branch_semantics};
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, SlackTrackingPrediction};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, frame_state_type};
use crate::src::compiler::globals::{kMaxFastLiteralDepth, kMaxFastLiteralProperties, kTaggedBase};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, FixedArrayBaseRef, FixedArrayRef, FixedDoubleArrayRef, HeapNumberRef, HeapObjectRef, JSArrayRef,
    JSFunctionRef, JSObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper, RegExpBoilerplateDescriptionRef, ScopeInfoRef, SharedFunctionInfoRef,
    oddball_type,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, JSHeapBroker_BoilerplateMigrationGuardIfNeeded, MakeRef_Map, MakeRef_SharedFunctionInfo,
};
use crate::src::compiler::js_operator::{
    CreateArgumentsTypeOf, CreateArrayIteratorParametersOf, CreateArrayParameters, CreateArrayParametersOf,
    CreateBoundFunctionParametersOf, CreateCollectionIteratorParametersOf, CreateFunctionContextParametersOf,
    CreateGeneratorObjectParametersOf, CreateLiteralParameters, FeedbackParameter, GetTemplateObjectParameters,
    JSCreateClosureNode, JSCreateEmptyLiteralArrayNode, JSCreateLiteralOpNode, JSGetTemplateObjectNode,
    RegisterCountOf, ScopeInfoOf,
};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Effect, Node};
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::processed_feedback::ProcessedFeedback;
use crate::src::compiler::simplified_operator::{ConstFieldInfo, ElementAccess, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccess_iterator};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier};
use crate::src::copies::lib::__utility::pair::make_pair_FieldAccess_ref_Node_ptr_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::arguments::{JSSloppyArgumentsObject, JSStrictArgumentsObject};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, GetHoleyElementsKind, GetMoreGeneralElementsKind, HOLEY_DOUBLE_ELEMENTS,
    HOLEY_ELEMENTS, IsDoubleElementsKind, IsHoleyElementsKind, IsSmiElementsKind, PACKED_DOUBLE_ELEMENTS,
    PACKED_ELEMENTS,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{FixedDoubleArray, PrimitiveArrayBase};
use crate::src::objects::function_kind::IsClassConstructor;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::instance_type::IsJSFunctionWithPrototype_InstanceType;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::{JSBoundFunction, JSFunctionWithPrototype, JSFunctionWithoutPrototype};
use crate::src::objects::js_generator::{JSAsyncFunctionObject, JSGeneratorObject};
use crate::src::objects::js_objects::{JSIteratorResult, JSObject, JSPrimitiveWrapper, JSStringIterator};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, property_location};
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector, ZoneVector_pair_FieldAccess_Node_ptr};
use rt::offset_of;

/// Retrieves the frame state holding actual argument values.
pub unsafe fn GetArgumentsFrameState(mut frame_state: FrameState) -> FrameState {
    let mut outer_state = FrameState::new(NodeProperties::GetFrameStateInput(frame_state.base.base.to_Node_ptr()));
    *if FrameStateInfo::type_(outer_state.frame_state_info()) == frame_state_type::kInlinedExtraArguments {
        &raw mut outer_state
    } else {
        &raw mut frame_state
    }
}

/// When initializing arrays, we'll unfold the loop if the number of
/// elements is known to be of this type.
pub const kElementLoopUnrollLimit: i32 = 16;

/// Limits up to which context allocations are inlined.
pub const kFunctionContextAllocationLimit: i32 = 16;

pub const kBlockContextAllocationLimit: i32 = 16;

impl JSCreateLowering {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kJSCreate => return Self::ReduceJSCreate(this, node),
            IrOpcode::kJSCreateArguments => return Self::ReduceJSCreateArguments(this, node),
            IrOpcode::kJSCreateArray => return Self::ReduceJSCreateArray(this, node),
            IrOpcode::kJSCreateArrayIterator => return Self::ReduceJSCreateArrayIterator(this, node),
            IrOpcode::kJSCreateAsyncFunctionObject => return Self::ReduceJSCreateAsyncFunctionObject(this, node),
            IrOpcode::kJSCreateBoundFunction => return Self::ReduceJSCreateBoundFunction(this, node),
            IrOpcode::kJSCreateClosure => return Self::ReduceJSCreateClosure(this, node),
            IrOpcode::kJSCreateCollectionIterator => return Self::ReduceJSCreateCollectionIterator(this, node),
            IrOpcode::kJSCreateIterResultObject => return Self::ReduceJSCreateIterResultObject(this, node),
            IrOpcode::kJSCreateStringIterator => return Self::ReduceJSCreateStringIterator(this, node),
            IrOpcode::kJSCreateKeyValueArray => return Self::ReduceJSCreateKeyValueArray(this, node),
            IrOpcode::kJSCreatePromise => return Self::ReduceJSCreatePromise(this, node),
            IrOpcode::kJSCreateLiteralArray | IrOpcode::kJSCreateLiteralObject => {
                return Self::ReduceJSCreateLiteralArrayOrObject(this, node);
            }
            IrOpcode::kJSCreateLiteralRegExp => return Self::ReduceJSCreateLiteralRegExp(this, node),
            IrOpcode::kJSGetTemplateObject => return Self::ReduceJSGetTemplateObject(this, node),
            IrOpcode::kJSCreateEmptyLiteralArray => return Self::ReduceJSCreateEmptyLiteralArray(this, node),
            IrOpcode::kJSCreateEmptyLiteralObject => return Self::ReduceJSCreateEmptyLiteralObject(this, node),
            IrOpcode::kJSCreateFunctionContext => return Self::ReduceJSCreateFunctionContext(this, node),
            IrOpcode::kJSCreateWithContext => return Self::ReduceJSCreateWithContext(this, node),
            IrOpcode::kJSCreateCatchContext => return Self::ReduceJSCreateCatchContext(this, node),
            IrOpcode::kJSCreateBlockContext => return Self::ReduceJSCreateBlockContext(this, node),
            IrOpcode::kJSCreateGeneratorObject => return Self::ReduceJSCreateGeneratorObject(this, node),
            IrOpcode::kJSCreateObject => return Self::ReduceJSCreateObject(this, node),
            IrOpcode::kJSCreateStringWrapper => return Self::ReduceJSCreateStringWrapper(this, node),
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCreate(this: *mut Self, node: *mut Node) -> Reduction {
        let new_target = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let initial_map = NodeProperties::GetJSCreateMap(Self::broker(this), node);
        if !initial_map.has_value() {
            return Reducer::NoChange();
        }
        let original_constructor = ObjectRef::AsJSFunction(
            &HeapObjectMatcher::Ref(&HeapObjectMatcher::new(new_target), Self::broker(this)).base,
        );
        let slack_tracking_prediction = CompilationDependencies::DependOnInitialMapInstanceSizePrediction(
            Self::dependencies(this),
            original_constructor,
        );
        // Emit code to allocate the JSObject instance for the
        // {original_constructor}.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            slack_tracking_prediction.instance_size(),
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            initial_map.compiler_op_deref_const_071cb().base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        for i in 0..slack_tracking_prediction.inobject_property_count() {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectInObjectProperty(
                    initial_map.compiler_op_deref_const_071cb(),
                    i,
                    MachineType::AnyTagged(),
                ),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateArguments(this: *mut Self, node: *mut Node) -> Reduction {
        let type_ = *CreateArgumentsTypeOf(Node::op(node));
        let frame_state = FrameState::new(NodeProperties::GetFrameStateInput(node));
        let control = TFGraph::start(Self::graph(this));
        let state_info = *frame_state.frame_state_info();
        let shared = MakeRef_SharedFunctionInfo(
            Self::broker(this),
            FrameStateInfo::shared_info(&raw const state_info).ToHandleChecked(),
        );
        // Use the ArgumentsAccessStub for materializing both mapped and unmapped
        // arguments object, but only for non-inlined (i.e. outermost) frames.
        if Node::opcode(frame_state.outer_frame_state()) != IrOpcode::kFrameState {
            match type_ {
                create_arguments_type::kMappedArguments => {
                    // TODO(turbofan): Duplicate parameters are not handled yet.
                    if SharedFunctionInfoRef::has_duplicate_parameters(&raw const shared) {
                        return Reducer::NoChange();
                    }
                    let callee = NodeProperties::GetValueInput(node, 0);
                    let context = NodeProperties::GetContextInput(node);
                    let mut effect = NodeProperties::GetEffectInput(node, 0);
                    let arguments_length = TFGraph::NewNode(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ArgumentsLength(Self::simplified(this)),
                    );
                    // Allocate the elements backing store.
                    let mut has_aliased_arguments = false;
                    effect = Self::TryAllocateAliasedArguments(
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
                        return Reducer::NoChange();
                    }
                    // Load the arguments object map.
                    let arguments_map: *mut Node = {
                        let mut t_1 = rt::room!(NativeContextRef);
                        let mut t_2 = rt::room!(NativeContextRef);
                        JSGraph::ConstantNoHole_ObjectRef(
                            Self::jsgraph(this),
                            (if has_aliased_arguments {
                                t_1 = Self::native_context(this);
                                NativeContextRef::fast_aliased_arguments_map(&raw const t_1, Self::broker(this))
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
                    const { assert!(JSSloppyArgumentsObject::kSize == 5 * kTaggedSize) };
                    AllocationBuilder::Allocate(
                        &raw mut a,
                        JSSloppyArgumentsObject::kSize,
                        allocation_type::kYoung,
                        Type::Any(),
                    );
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                        arguments_map,
                    );
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                        JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
                    );
                    AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
                    AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForArgumentsLength(), arguments_length);
                    AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForArgumentsCallee(), callee);
                    AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
                    AllocationBuilder::FinishAndChange(&raw mut a, node);
                    return Reducer::Changed(node);
                }
                create_arguments_type::kUnmappedArguments => {
                    let mut effect = NodeProperties::GetEffectInput(node, 0);
                    let arguments_length = TFGraph::NewNode(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ArgumentsLength(Self::simplified(this)),
                    );
                    // Allocate the elements backing store.
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NewArgumentsElements(
                            Self::simplified(this),
                            create_arguments_type::kUnmappedArguments,
                            FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        ),
                        arguments_length,
                        effect,
                    );
                    let elements = effect;
                    // Load the arguments object map.
                    let arguments_map = JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        NativeContextRef::strict_arguments_map(&Self::native_context(this), Self::broker(this))
                            .base
                            .base,
                        Self::broker(this),
                    );
                    // Actually allocate and initialize the arguments object.
                    let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    const { assert!(JSStrictArgumentsObject::kSize == 4 * kTaggedSize) };
                    AllocationBuilder::Allocate(
                        &raw mut a,
                        JSStrictArgumentsObject::kSize,
                        allocation_type::kYoung,
                        Type::Any(),
                    );
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                        arguments_map,
                    );
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                        JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
                    );
                    AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
                    AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForArgumentsLength(), arguments_length);
                    AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
                    AllocationBuilder::FinishAndChange(&raw mut a, node);
                    return Reducer::Changed(node);
                }
                create_arguments_type::kRestParameter => {
                    let mut effect = NodeProperties::GetEffectInput(node, 0);
                    let arguments_length = TFGraph::NewNode(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ArgumentsLength(Self::simplified(this)),
                    );
                    let rest_length = TFGraph::NewNode(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::RestLength(
                            Self::simplified(this),
                            FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        ),
                    );
                    // Allocate the elements backing store.
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NewArgumentsElements(
                            Self::simplified(this),
                            create_arguments_type::kRestParameter,
                            FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32,
                        ),
                        arguments_length,
                        effect,
                    );
                    let elements = effect;
                    // Load the JSArray object map.
                    let jsarray_map = JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        NativeContextRef::js_array_packed_elements_map(&Self::native_context(this), Self::broker(this))
                            .base
                            .base,
                        Self::broker(this),
                    );
                    // Actually allocate and initialize the jsarray.
                    let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    const { assert!(JSArray::kHeaderSize == 4 * kTaggedSize) };
                    AllocationBuilder::Allocate(&raw mut a, JSArray::kHeaderSize, allocation_type::kYoung, Type::Any());
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                        jsarray_map,
                    );
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                        JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
                    );
                    AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
                    AllocationBuilder::Store(
                        &raw mut a,
                        &AccessBuilder::ForJSArrayLength_ElementsKind(PACKED_ELEMENTS),
                        rest_length,
                    );
                    AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
                    AllocationBuilder::FinishAndChange(&raw mut a, node);
                    return Reducer::Changed(node);
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        // Use inline allocation for all mapped arguments objects within inlined
        // (i.e. non-outermost) frames, independent of the object size.
        match type_ {
            create_arguments_type::kMappedArguments => {
                let callee = NodeProperties::GetValueInput(node, 0);
                let context = NodeProperties::GetContextInput(node);
                let mut effect = NodeProperties::GetEffectInput(node, 0);
                // TODO(turbofan): Duplicate parameters are not handled yet.
                if SharedFunctionInfoRef::has_duplicate_parameters(&raw const shared) {
                    return Reducer::NoChange();
                }
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = GetArgumentsFrameState(frame_state);
                if Node::opcode(args_state.parameters()) == IrOpcode::kDeadValue {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::NoChange();
                }
                let args_state_info = *args_state.frame_state_info();
                let length = FrameStateInfo::parameter_count_without_receiver(&raw const args_state_info) as i32;
                // Prepare element backing store to be used by arguments object.
                let mut has_aliased_arguments = false;
                let elements = Self::TryAllocateAliasedArguments_FrameState(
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
                    return Reducer::NoChange();
                }
                effect = if Operator::EffectOutputCount(Node::op(elements)) > 0 { elements } else { effect };
                // Load the arguments object map.
                let arguments_map: *mut Node = {
                    let mut t_3 = rt::room!(NativeContextRef);
                    let mut t_4 = rt::room!(NativeContextRef);
                    JSGraph::ConstantNoHole_ObjectRef(
                        Self::jsgraph(this),
                        (if has_aliased_arguments {
                            t_3 = Self::native_context(this);
                            NativeContextRef::fast_aliased_arguments_map(&raw const t_3, Self::broker(this))
                        } else {
                            t_4 = Self::native_context(this);
                            NativeContextRef::sloppy_arguments_map(&raw const t_4, Self::broker(this))
                        })
                        .base
                        .base,
                        Self::broker(this),
                    )
                };
                // Actually allocate and initialize the arguments object.
                let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                const { assert!(JSSloppyArgumentsObject::kSize == 5 * kTaggedSize) };
                AllocationBuilder::Allocate(
                    &raw mut a,
                    JSSloppyArgumentsObject::kSize,
                    allocation_type::kYoung,
                    Type::Any(),
                );
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ),
                    arguments_map,
                );
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                    JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
                AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForArgumentsLength(),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), length as f64),
                );
                AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForArgumentsCallee(), callee);
                AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
                AllocationBuilder::FinishAndChange(&raw mut a, node);
                return Reducer::Changed(node);
            }
            create_arguments_type::kUnmappedArguments => {
                // Use inline allocation for all unmapped arguments objects within inlined
                // (i.e. non-outermost) frames, independent of the object size.
                let mut effect = NodeProperties::GetEffectInput(node, 0);
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = GetArgumentsFrameState(frame_state);
                if Node::opcode(args_state.parameters()) == IrOpcode::kDeadValue {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::NoChange();
                }
                let args_state_info = *args_state.frame_state_info();
                let length = FrameStateInfo::parameter_count_without_receiver(&raw const args_state_info) as i32;
                // Prepare element backing store to be used by arguments object.
                let elements = Self::TryAllocateArguments(this, effect, control, args_state);
                if elements.is_null() {
                    return Reducer::NoChange();
                }
                effect = if Operator::EffectOutputCount(Node::op(elements)) > 0 { elements } else { effect };
                // Load the arguments object map.
                let arguments_map = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    NativeContextRef::strict_arguments_map(&Self::native_context(this), Self::broker(this)).base.base,
                    Self::broker(this),
                );
                // Actually allocate and initialize the arguments object.
                let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                const { assert!(JSStrictArgumentsObject::kSize == 4 * kTaggedSize) };
                AllocationBuilder::Allocate(
                    &raw mut a,
                    JSStrictArgumentsObject::kSize,
                    allocation_type::kYoung,
                    Type::Any(),
                );
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ),
                    arguments_map,
                );
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                    JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
                AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForArgumentsLength(),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), length as f64),
                );
                AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
                AllocationBuilder::FinishAndChange(&raw mut a, node);
                return Reducer::Changed(node);
            }
            create_arguments_type::kRestParameter => {
                let start_index = FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32;
                // Use inline allocation for all unmapped arguments objects within inlined
                // (i.e. non-outermost) frames, independent of the object size.
                let mut effect = NodeProperties::GetEffectInput(node, 0);
                // Choose the correct frame state and frame state info depending on
                // whether there conceptually is an inlined arguments frame in the call
                // chain.
                let args_state = GetArgumentsFrameState(frame_state);
                if Node::opcode(args_state.parameters()) == IrOpcode::kDeadValue {
                    // This protects against an incompletely propagated DeadValue node.
                    // If the FrameState has a DeadValue input, then this node will be
                    // pruned anyway.
                    return Reducer::NoChange();
                }
                let args_state_info = *args_state.frame_state_info();
                // Prepare element backing store to be used by the rest array.
                let elements = Self::TryAllocateRestArguments(this, effect, control, args_state, start_index);
                if elements.is_null() {
                    return Reducer::NoChange();
                }
                effect = if Operator::EffectOutputCount(Node::op(elements)) > 0 { elements } else { effect };
                // Load the JSArray object map.
                let jsarray_map = JSGraph::ConstantNoHole_ObjectRef(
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
                let length = argument_count.wrapping_sub(start_index).max(0);
                const { assert!(JSArray::kHeaderSize == 4 * kTaggedSize) };
                AllocationBuilder::Allocate(&raw mut a, JSArray::kHeaderSize, allocation_type::kYoung, Type::Any());
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForMap(
                        kMapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                    ),
                    jsarray_map,
                );
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                    JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
                AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForJSArrayLength_ElementsKind(PACKED_ELEMENTS),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), length as f64),
                );
                AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
                AllocationBuilder::FinishAndChange(&raw mut a, node);
                return Reducer::Changed(node);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ReduceJSCreateGeneratorObject(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CreateGeneratorObjectParametersOf(Node::op(node));
        let closure = NodeProperties::GetValueInput(node, 0);
        let receiver = NodeProperties::GetValueInput(node, 1);
        let context = NodeProperties::GetContextInput(node);
        let closure_type = NodeProperties::GetType(closure);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if closure_type.IsHeapConstant() {
            let js_function =
                ObjectRef::AsJSFunction(&HeapConstantType::Ref(Type::AsHeapConstant(&raw const closure_type)).base);
            if !JSFunctionRef::has_initial_map(&raw const js_function, Self::broker(this)) {
                return Reducer::NoChange();
            }
            let slack_tracking_prediction = CompilationDependencies::DependOnInitialMapInstanceSizePrediction(
                Self::dependencies(this),
                js_function,
            );
            let initial_map = JSFunctionRef::initial_map(&raw const js_function, Self::broker(this));
            // Allocate a register file.
            let parameter_count_no_receiver = BytecodeArray::parameter_count_without_receiver(
                (*p).bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
            ) as i32;
            let length = parameter_count_no_receiver.wrapping_add(BytecodeArray::register_count(
                (*p).bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
            ));
            let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
            let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            if !AllocationBuilder::CanAllocateArray(&raw mut ab, length, fixed_array_map, allocation_type::kYoung) {
                return Reducer::NoChange();
            }
            AllocationBuilder::AllocateArray(&raw mut ab, length, fixed_array_map, allocation_type::kYoung);
            for i in 0..length {
                AllocationBuilder::Store(
                    &raw mut ab,
                    &AccessBuilder::ForFixedArraySlot(i as usize, kFullWriteBarrier),
                    JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
            }
            effect = AllocationBuilder::Finish(&raw mut ab);
            let parameters_and_registers = effect;
            // Emit code to allocate the JS[Async]GeneratorObject instance.
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            AllocationBuilder::Allocate(
                &raw mut a,
                slack_tracking_prediction.instance_size(),
                allocation_type::kYoung,
                Type::Any(),
            );
            let undefined = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            AllocationBuilder::Store_ObjectRef(
                &raw mut a,
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                initial_map.base.base,
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
                JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectElements(),
                JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectContext(), context);
            AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectFunction(), closure);
            AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectReceiver(), receiver);
            AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectInputOrDebugPos(), undefined);
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSGeneratorObjectResumeMode(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kNext as f64),
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSGeneratorObjectContinuation(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting as f64),
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSGeneratorObjectParametersAndRegisters(),
                parameters_and_registers,
            );
            if MapRef::instance_type(&raw const initial_map) == instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE {
                AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSAsyncGeneratorObjectQueue(), undefined);
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForJSAsyncGeneratorObjectIsAwaiting(),
                    JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
            }
            // Handle in-object properties, too.
            for i in 0..slack_tracking_prediction.inobject_property_count() {
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForJSObjectInObjectProperty(initial_map, i, MachineType::AnyTagged()),
                    undefined,
                );
            }
            AllocationBuilder::FinishAndChange(&raw mut a, node);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    /// Constructs an array with a variable {length} when no upper bound
    /// is known for the capacity.
    pub unsafe fn ReduceNewArray(
        this: *mut Self,
        node: *mut Node,
        mut length: *mut Node,
        mut initial_map: MapRef,
        elements_kind: ElementsKind,
        slack_tracking_prediction: *const SlackTrackingPrediction,
        feedback: *const FeedbackSource,
    ) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Constructing an Array via new Array(N) where N is an unsigned
        // integer, always creates a holey backing store.
        let maybe_initial_map =
            MapRef::AsElementsKind(&raw const initial_map, Self::broker(this), GetHoleyElementsKind(elements_kind));
        if !maybe_initial_map.has_value() {
            return Reducer::NoChange();
        }
        initial_map = maybe_initial_map.compiler_value_const_c8d05();
        // Because CheckBounds performs implicit conversion from string to number, an
        // additional CheckNumber is required to behave correctly for calls with a
        // single string argument.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), feedback),
            length,
            effect,
            control,
        );
        length = effect;
        // Check that the {limit} is an unsigned integer in the valid range.
        // This has to be kept in sync with src/runtime/runtime-array.cc,
        // where this limit is protected.
        effect = TFGraph::NewNode_Node_ptr_7d0a(
            Self::graph(this),
            SimplifiedOperatorBuilder::CheckBounds(Self::simplified(this), feedback, <Flags<u8>>::base_new_c7c33()),
            length,
            JSGraph::ConstantNoHole(Self::jsgraph(this), JSArray::kInitialMaxFastElementArray as f64),
            effect,
            control,
        );
        length = effect;
        // Construct elements and properties for the resulting JSArray.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            if IsDoubleElementsKind(MapRef::elements_kind(&raw const initial_map)) {
                SimplifiedOperatorBuilder::NewDoubleElements(Self::simplified(this))
            } else {
                SimplifiedOperatorBuilder::NewSmiOrObjectElements(Self::simplified(this))
            },
            length,
            effect,
            control,
        );
        let elements = effect;
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            (*slack_tracking_prediction).instance_size(),
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            initial_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSArrayLength_ElementsKind(MapRef::elements_kind(&raw const initial_map)),
            length,
        );
        let mut i: i32 = 0;
        while i < (*slack_tracking_prediction).inobject_property_count() {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectInObjectProperty(initial_map, i, MachineType::AnyTagged()),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            i = i.wrapping_add(1);
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    /// Constructs an array with a variable {length} when an actual
    /// upper bound is known for the {capacity}.
    pub unsafe fn ReduceNewArray_i32(
        this: *mut Self,
        node: *mut Node,
        length: *mut Node,
        capacity: i32,
        mut initial_map: MapRef,
        mut elements_kind: ElementsKind,
        slack_tracking_prediction: *const SlackTrackingPrediction,
        feedback: *const FeedbackSource,
    ) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Determine the appropriate elements kind.
        if Type::Max(&NodeProperties::GetType(length)) > 0.0 {
            elements_kind = GetHoleyElementsKind(elements_kind);
        }
        let maybe_initial_map = MapRef::AsElementsKind(&raw const initial_map, Self::broker(this), elements_kind);
        if !maybe_initial_map.has_value() {
            return Reducer::NoChange();
        }
        initial_map = maybe_initial_map.compiler_value_const_c8d05();
        // Setup elements and properties.
        let elements: *mut Node = if capacity == 0 {
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr()
        } else {
            effect = Self::AllocateElements(this, effect, control, elements_kind, capacity);
            effect
        };
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            (*slack_tracking_prediction).instance_size(),
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            initial_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSArrayLength_ElementsKind(elements_kind), length);
        let mut i: i32 = 0;
        while i < (*slack_tracking_prediction).inobject_property_count() {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectInObjectProperty(initial_map, i, MachineType::AnyTagged()),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            i = i.wrapping_add(1);
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceNewArray_vector_Node_ptr(
        this: *mut Self,
        node: *mut Node,
        values: *mut __Cr_vector_Node_ptr_6063a,
        mut initial_map: MapRef,
        elements_kind: ElementsKind,
        slack_tracking_prediction: *const SlackTrackingPrediction,
        feedback: *const FeedbackSource,
    ) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Determine the appropriate elements kind.
        let maybe_initial_map = MapRef::AsElementsKind(&raw const initial_map, Self::broker(this), elements_kind);
        if !maybe_initial_map.has_value() {
            return Reducer::NoChange();
        }
        initial_map = maybe_initial_map.compiler_value_const_c8d05();
        // Check {values} based on the {elements_kind}. These checks are guarded
        // by the {elements_kind} feedback on the {site}, so it's safe to just
        // deoptimize in this case.
        if IsSmiElementsKind(elements_kind) {
            for value in
                rt::each(__Cr_vector_Node_ptr_6063a::begin(values).__i_, __Cr_vector_Node_ptr_6063a::end(values).__i_)
            {
                if !Type::Is(&NodeProperties::GetType(*value), Type::SignedSmall()) {
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), feedback),
                        *value,
                        effect,
                        control,
                    );
                    *value = effect;
                }
            }
        } else if IsDoubleElementsKind(elements_kind) {
            for value in
                rt::each(__Cr_vector_Node_ptr_6063a::begin(values).__i_, __Cr_vector_Node_ptr_6063a::end(values).__i_)
            {
                if !Type::Is(&NodeProperties::GetType(*value), Type::Number()) {
                    effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), feedback),
                        *value,
                        effect,
                        control,
                    );
                    *value = effect;
                }
                // Make sure we do not store signaling NaNs into double arrays.
                *value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberSilenceNaN(
                        Self::simplified(this),
                        silence_nan_mode::kSilenceUndefined,
                    ),
                    *value,
                );
            }
        }
        // Setup elements, properties and length.
        effect = Self::AllocateElements_vector_Node_ptr_ref(this, effect, control, elements_kind, values);
        let elements = effect;
        let length =
            JSGraph::ConstantNoHole(Self::jsgraph(this), __Cr_vector_Node_ptr_6063a::size(values) as i32 as f64);
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            (*slack_tracking_prediction).instance_size(),
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            initial_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSArrayLength_ElementsKind(elements_kind), length);
        let mut i: i32 = 0;
        while i < (*slack_tracking_prediction).inobject_property_count() {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectInObjectProperty(initial_map, i, MachineType::AnyTagged()),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            i = i.wrapping_add(1);
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateArray(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CreateArrayParametersOf(Node::op(node));
        let arity = CreateArrayParameters::arity(p) as i32;
        let site_ref = CreateArrayParameters::site(p);
        let initial_map = NodeProperties::GetJSCreateMap(Self::broker(this), node);
        if !initial_map.has_value() {
            return Reducer::NoChange();
        }
        let new_target = NodeProperties::GetValueInput(node, 1);
        let original_constructor = ObjectRef::AsJSFunction(
            &HeapObjectMatcher::Ref(&HeapObjectMatcher::new(new_target), Self::broker(this)).base,
        );
        let slack_tracking_prediction = CompilationDependencies::DependOnInitialMapInstanceSizePrediction(
            Self::dependencies(this),
            original_constructor,
        );
        // Tells whether we are protected by either the {site} or a protector cell to
        // do certain speculative optimizations. This mechanism protects against
        // deopt loops.
        // Check if we have a feedback {site} on the {node}.
        let mut elements_kind = MapRef::elements_kind(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
            &mut initial_map.compiler_op_arrow_const_e229c(),
        ));
        let can_speculate_call: bool;
        if site_ref.to_bool() {
            elements_kind =
                AllocationSiteRef::GetElementsKind(OptionalRef_ArrowOperatorHelper::<AllocationSiteRef>::op_arrow(
                    &mut site_ref.compiler_op_arrow_const_dfcf7(),
                ));
            can_speculate_call = !AllocationSiteRef::IsSpeculationDisabled(OptionalRef_ArrowOperatorHelper::<
                AllocationSiteRef,
            >::op_arrow(
                &mut site_ref.compiler_op_arrow_const_dfcf7(),
            ));
            CompilationDependencies::DependOnElementsKind(
                Self::dependencies(this),
                site_ref.compiler_op_deref_const_b68fa(),
            );
        } else {
            // If there is no allocation site, only inline the constructor when there is
            // overall speculation feedback that can be disabled on a deopt.
            can_speculate_call = (*CreateArrayParameters::call_feedback(p)).IsValid();
        }
        if arity == 0 {
            let mut length = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
            let capacity = JSArray::kPreallocatedArrayElements;
            return Self::ReduceNewArray_i32(
                this,
                node,
                length,
                capacity,
                initial_map.compiler_op_deref_const_071cb(),
                elements_kind,
                &raw const slack_tracking_prediction,
                CreateArrayParameters::call_feedback(p),
            );
        } else if arity == 1 {
            let mut length = NodeProperties::GetValueInput(node, 2);
            let length_type = NodeProperties::GetType(length);
            if !Type::Maybe(&raw const length_type, Type::Number()) {
                // Handle the single argument case, where we know that the value
                // cannot be a valid Array length.
                elements_kind = GetMoreGeneralElementsKind(
                    elements_kind,
                    if IsHoleyElementsKind(elements_kind) { HOLEY_ELEMENTS } else { PACKED_ELEMENTS },
                );
                return {
                    let mut t_2 = rt::room!([*mut Node; 1]);
                    rt::temp!(t_1, __Cr_vector_Node_ptr_6063a);
                    __Cr_vector_Node_ptr_6063a::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Node> {
                            __begin_: {
                                t_2 = [length];
                                &raw const t_2
                            } as *const *mut Node,
                            __size_: 1,
                        },
                    );
                    Self::ReduceNewArray_vector_Node_ptr(
                        this,
                        node,
                        t_1.live(),
                        initial_map.compiler_op_deref_const_071cb(),
                        elements_kind,
                        &raw const slack_tracking_prediction,
                        CreateArrayParameters::call_feedback(p),
                    )
                };
            }
            if Type::Is(&raw const length_type, Type::SignedSmall())
                && Type::Min(&raw const length_type) >= 0.0
                && Type::Max(&raw const length_type) <= kElementLoopUnrollLimit as f64
                && Type::Min(&raw const length_type) == Type::Max(&raw const length_type)
            {
                let capacity: i32 = rt::f64_to_i32(Type::Max(&raw const length_type));
                // Replace length with a constant in order to protect against a potential
                // typer bug leading to length > capacity.
                length = JSGraph::ConstantNoHole(Self::jsgraph(this), capacity as f64);
                return Self::ReduceNewArray_i32(
                    this,
                    node,
                    length,
                    capacity,
                    initial_map.compiler_op_deref_const_071cb(),
                    elements_kind,
                    &raw const slack_tracking_prediction,
                    CreateArrayParameters::call_feedback(p),
                );
            }
            if Type::Maybe(&raw const length_type, Type::UnsignedSmall()) && can_speculate_call {
                return Self::ReduceNewArray(
                    this,
                    node,
                    length,
                    initial_map.compiler_op_deref_const_071cb(),
                    elements_kind,
                    &raw const slack_tracking_prediction,
                    CreateArrayParameters::call_feedback(p),
                );
            }
        } else if arity <= JSArray::kInitialMaxFastElementArray {
            // Gather the values to store into the newly created array.
            let mut values_all_smis = true;
            let mut values_all_numbers = true;
            let mut values_any_nonnumber = false;
            let mut values = __Cr_vector_Node_ptr_6063a::new();
            let _values = rt::guard(&raw mut values);
            __Cr_vector_Node_ptr_6063a::__Cr_reserve_usize_4df19(&raw mut values, CreateArrayParameters::arity(p));
            for i in 0..arity {
                let value = NodeProperties::GetValueInput(node, 2i32.wrapping_add(i));
                let value_type = NodeProperties::GetType(value);
                if !Type::Is(&raw const value_type, Type::SignedSmall()) {
                    values_all_smis = false;
                }
                if !Type::Is(&raw const value_type, Type::Number()) {
                    values_all_numbers = false;
                }
                if !Type::Maybe(&raw const value_type, Type::Number()) {
                    values_any_nonnumber = true;
                }
                __Cr_vector_Node_ptr_6063a::__Cr_push_back_T_7444b(&raw mut values, value);
            }
            // Try to figure out the ideal elements kind statically.
            if values_all_smis {
                // Smis can be stored with any elements kind.
            } else if values_all_numbers {
                elements_kind = GetMoreGeneralElementsKind(
                    elements_kind,
                    if IsHoleyElementsKind(elements_kind) { HOLEY_DOUBLE_ELEMENTS } else { PACKED_DOUBLE_ELEMENTS },
                );
            } else if values_any_nonnumber {
                elements_kind = GetMoreGeneralElementsKind(
                    elements_kind,
                    if IsHoleyElementsKind(elements_kind) { HOLEY_ELEMENTS } else { PACKED_ELEMENTS },
                );
            } else if !can_speculate_call {
                // We have some crazy combination of types for the {values} where
                // there's no clear decision on the elements kind statically. And
                // we don't have a protection against deoptimization loops for the
                // checks that are introduced in the call to ReduceNewArray, so
                // we cannot inline this invocation of the Array constructor here.
                return Reducer::NoChange();
            }
            return {
                rt::temp!(t_3, __Cr_vector_Node_ptr_6063a);
                __Cr_vector_Node_ptr_6063a::__Cr_ctor_T_b7b0f(t_3.p(), &raw const values);
                Self::ReduceNewArray_vector_Node_ptr(
                    this,
                    node,
                    t_3.live(),
                    initial_map.compiler_op_deref_const_071cb(),
                    elements_kind,
                    &raw const slack_tracking_prediction,
                    CreateArrayParameters::call_feedback(p),
                )
            };
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCreateArrayIterator(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CreateArrayIteratorParametersOf(Node::op(node));
        let iterated_object = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Create the JSArrayIterator result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            size_of::<JSArrayIterator>() as i32,
            allocation_type::kYoung,
            Type::OtherObject(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            NativeContextRef::initial_array_iterator_map(&Self::native_context(this), Self::broker(this)).base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSArrayIteratorIteratedObject(), iterated_object);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSArrayIteratorNextIndex(),
            JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSArrayIteratorKind(),
            JSGraph::ConstantNoHole(Self::jsgraph(this), (*p).kind() as f64),
        );
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateAsyncFunctionObject(this: *mut Self, node: *mut Node) -> Reduction {
        let register_count = RegisterCountOf(Node::op(node));
        let closure = NodeProperties::GetValueInput(node, 0);
        let receiver = NodeProperties::GetValueInput(node, 1);
        let promise = NodeProperties::GetValueInput(node, 2);
        let context = NodeProperties::GetContextInput(node);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Create the register file.
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        rt::check!(
            AllocationBuilder::CanAllocateArray(&raw mut ab, register_count, fixed_array_map, allocation_type::kYoung),
            V8_Fatal,
            c"ab.CanAllocateArray(register_count, fixed_array_map)"
        );
        AllocationBuilder::AllocateArray(&raw mut ab, register_count, fixed_array_map, allocation_type::kYoung);
        for i in 0..register_count {
            AllocationBuilder::Store(
                &raw mut ab,
                &AccessBuilder::ForFixedArraySlot(i as usize, kFullWriteBarrier),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
        }
        effect = AllocationBuilder::Finish(&raw mut ab);
        let parameters_and_registers = effect;
        // Create the JSAsyncFunctionObject result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            size_of::<JSAsyncFunctionObject>() as i32,
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            NativeContextRef::async_function_object_map(&Self::native_context(this), Self::broker(this)).base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectContext(), context);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectFunction(), closure);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSGeneratorObjectReceiver(), receiver);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSGeneratorObjectInputOrDebugPos(),
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSGeneratorObjectResumeMode(),
            JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kNext as f64),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSGeneratorObjectContinuation(),
            JSGraph::ConstantNoHole(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting as f64),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSGeneratorObjectParametersAndRegisters(),
            parameters_and_registers,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSAsyncFunctionObjectPromise(), promise);
        // Initialize await closure fields to undefined. Closures are lazily
        // allocated on first await in AwaitWithReusableClosures.
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSAsyncFunctionObjectAwaitResolveClosure(),
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSAsyncFunctionObjectAwaitRejectClosure(),
            JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }
}

pub unsafe fn MapForCollectionIterationKind(
    broker: *mut JSHeapBroker,
    native_context: NativeContextRef,
    collection_kind: CollectionKind,
    iteration_kind: IterationKind,
) -> MapRef {
    match collection_kind {
        collection_kind::kSet => match iteration_kind {
            iteration_kind::kKeys => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            iteration_kind::kValues => {
                return NativeContextRef::set_value_iterator_map(&raw const native_context, broker);
            }
            iteration_kind::kEntries => {
                return NativeContextRef::set_key_value_iterator_map(&raw const native_context, broker);
            }
            _ => {}
        },
        collection_kind::kMap => match iteration_kind {
            iteration_kind::kKeys => return NativeContextRef::map_key_iterator_map(&raw const native_context, broker),
            iteration_kind::kValues => {
                return NativeContextRef::map_value_iterator_map(&raw const native_context, broker);
            }
            iteration_kind::kEntries => {
                return NativeContextRef::map_key_value_iterator_map(&raw const native_context, broker);
            }
            _ => {}
        },
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl JSCreateLowering {
    pub unsafe fn ReduceJSCreateCollectionIterator(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CreateCollectionIteratorParametersOf(Node::op(node));
        let iterated_object = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Load the OrderedHashTable from the {receiver}.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForJSCollectionTable()),
            iterated_object,
            effect,
            control,
        );
        let table = effect;
        // Create the JSCollectionIterator result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            JSCollectionIterator::kHeaderSize,
            allocation_type::kYoung,
            Type::OtherObject(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            MapForCollectionIterationKind(
                Self::broker(this),
                Self::native_context(this),
                (*p).collection_kind(),
                (*p).iteration_kind(),
            )
            .base
            .base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSCollectionIteratorTable(), table);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSCollectionIteratorIndex(),
            JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateBoundFunction(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CreateBoundFunctionParametersOf(Node::op(node));
        let arity = (*p).arity() as i32;
        let map = (*p).map();
        let bound_target_function = NodeProperties::GetValueInput(node, 0);
        let bound_this = NodeProperties::GetValueInput(node, 1);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Create the [[BoundArguments]] for the result.
        let mut bound_arguments = JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr();
        if arity > 0 {
            let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
            let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            rt::check!(
                AllocationBuilder::CanAllocateArray(&raw mut ab, arity, fixed_array_map, allocation_type::kYoung),
                V8_Fatal,
                c"ab.CanAllocateArray(arity, fixed_array_map)"
            );
            AllocationBuilder::AllocateArray(&raw mut ab, arity, fixed_array_map, allocation_type::kYoung);
            for i in 0..arity {
                AllocationBuilder::Store(
                    &raw mut ab,
                    &AccessBuilder::ForFixedArraySlot(i as usize, kFullWriteBarrier),
                    NodeProperties::GetValueInput(node, 2i32.wrapping_add(i)),
                );
            }
            effect = AllocationBuilder::Finish(&raw mut ab);
            bound_arguments = effect;
        }
        // Create the JSBoundFunction result.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            JSBoundFunction::kHeaderSize,
            allocation_type::kYoung,
            Type::BoundFunction(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSBoundFunctionBoundTargetFunction(),
            bound_target_function,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSBoundFunctionBoundThis(), bound_this);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSBoundFunctionBoundArguments(), bound_arguments);
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateClosure(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateClosureNode::new(node);
        let shared = n.shared_info();
        let feedback_cell = JSCreateClosureNode::GetFeedbackCellRefChecked(&raw const n, Self::broker(this));
        let mut effect = n.base.effect();
        let control = n.base.control();
        let context = n.base.context().to_Node_ptr();
        // Use inline allocation of closures only for instantiation sites that have
        // seen more than one instantiation, this simplifies the generated code and
        // also serves as a heuristic of which allocation sites benefit from it.
        if !ObjectRef::equals(
            &HeapObjectRef::map(&raw const feedback_cell.base, Self::broker(this)).base.base,
            JSHeapBroker::many_closures_cell_map(Self::broker(this)).base.base,
        ) {
            return Reducer::NoChange();
        }
        // Don't inline anything for class constructors.
        if IsClassConstructor(SharedFunctionInfoRef::kind(&raw const shared)) {
            return Reducer::NoChange();
        }
        let function_map = NativeContextRef::GetFunctionMapFromIndex(
            &Self::native_context(this),
            Self::broker(this),
            SharedFunctionInfoRef::function_map_index(&raw const shared),
        );
        // TODO(saelo): we should embed the dispatch handle directly into the
        // generated code instead of loading it at runtime from the FeedbackCell.
        // This will likely first require GC support though.
        let feedback_cell_node =
            JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), feedback_cell.base.base, Self::broker(this));
        let dispatch_handle: *mut Node = if SharedFunctionInfoRef::HasBuiltinId(&raw const shared) {
            // This uses a smi constant to store the static dispatch handle, since
            // currently we expect dispatch handles to be encoded as numbers in the
            // deopt metadata.
            // TODO(olivf): Dispatch handles should be supported in deopt metadata.
            JSGraph::SmiConstant(
                Self::jsgraph(this),
                *StrongAlias::<JSDispatchHandleAliasTag, u32>::base_value_c69e5(
                    &mut Isolate::builtin_dispatch_handle_Builtin(
                        JSGraph::isolate(Self::jsgraph(this)),
                        SharedFunctionInfoRef::builtin_id(&raw const shared),
                    ),
                ) as i32,
            )
        } else {
            Effect::op_assign(
                &raw mut effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(
                        Self::simplified(this),
                        &AccessBuilder::ForFeedbackCellDispatchHandleNoWriteBarrier(),
                    ),
                    feedback_cell_node,
                    effect,
                    control,
                ),
            )
        };
        // Emit code to allocate the JSFunction instance.
        const { assert!(JSFunctionWithoutPrototype::kHeaderSize == 7 * kTaggedSize) };
        let mut a = AllocationBuilder::new(
            Self::jsgraph(this),
            Self::broker(this),
            effect.base.to_Node_ptr(),
            control.base.to_Node_ptr(),
        );
        AllocationBuilder::Allocate(
            &raw mut a,
            MapRef::instance_size(&raw const function_map),
            allocation_type::kYoung,
            Type::CallableFunction(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            function_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForJSFunctionSharedFunctionInfo(),
            shared.base.base,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSFunctionContext(), context);
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForJSFunctionFeedbackCell(),
            feedback_cell.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSFunctionDispatchHandleNoWriteBarrier(),
            dispatch_handle,
        );
        const { assert!(JSFunctionWithoutPrototype::kHeaderSize == 7 * kTaggedSize) };
        if IsJSFunctionWithPrototype_InstanceType(MapRef::instance_type(&raw const function_map)) {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSFunctionPrototypeOrInitialMap(),
                JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            const { assert!(JSFunctionWithPrototype::kHeaderSize == 8 * kTaggedSize) };
        }
        let mut i: i32 = 0;
        while i < MapRef::GetInObjectProperties(&raw const function_map) {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectInObjectProperty(function_map, i, MachineType::AnyTagged()),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            i = i.wrapping_add(1);
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateIterResultObject(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let done = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let iterator_result_map = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::iterator_result_map(&Self::native_context(this), Self::broker(this)).base.base,
            Self::broker(this),
        );
        // Emit code to allocate the JSIteratorResult instance.
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::Allocate(&raw mut a, JSIteratorResult::kSize as i32, allocation_type::kYoung, Type::Any());
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            iterator_result_map,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSIteratorResultValue(), value);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSIteratorResultDone(), done);
        const { assert!(JSIteratorResult::kSize as i32 == 5 * kTaggedSize) };
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateStringIterator(this: *mut Self, node: *mut Node) -> Reduction {
        let string = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let map = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::initial_string_iterator_map(&Self::native_context(this), Self::broker(this)).base.base,
            Self::broker(this),
        );
        // Allocate new iterator and attach the iterator to this string.
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::Allocate(
            &raw mut a,
            size_of::<JSStringIterator>() as i32,
            allocation_type::kYoung,
            Type::OtherObject(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSStringIteratorString(), string);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSStringIteratorIndex(),
            JSGraph::SmiConstant(Self::jsgraph(this), 0),
        );
        const { assert!(JSIteratorResult::kSize as i32 == 5 * kTaggedSize) };
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateKeyValueArray(this: *mut Self, node: *mut Node) -> Reduction {
        let key = NodeProperties::GetValueInput(node, 0);
        let value = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let array_map = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            NativeContextRef::js_array_packed_elements_map(&Self::native_context(this), Self::broker(this)).base.base,
            Self::broker(this),
        );
        let length = JSGraph::ConstantNoHole(Self::jsgraph(this), 2.0);
        let mut aa =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::AllocateArray(
            &raw mut aa,
            2,
            JSHeapBroker::fixed_array_map(Self::broker(this)),
            allocation_type::kYoung,
        );
        AllocationBuilder::Store_ElementAccess_ref(
            &raw mut aa,
            &AccessBuilder::ForFixedArrayElement_ElementsKind(PACKED_ELEMENTS),
            JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
            key,
        );
        AllocationBuilder::Store_ElementAccess_ref(
            &raw mut aa,
            &AccessBuilder::ForFixedArrayElement_ElementsKind(PACKED_ELEMENTS),
            JSGraph::OneConstant(Self::jsgraph(this)).to_Node_ptr(),
            value,
        );
        let elements = AllocationBuilder::Finish(&raw mut aa);
        let mut a = AllocationBuilder::new(
            Self::jsgraph(this),
            Self::broker(this),
            elements,
            TFGraph::start(Self::graph(this)),
        );
        AllocationBuilder::Allocate(&raw mut a, JSArray::kHeaderSize, allocation_type::kYoung, Type::Any());
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            array_map,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSArrayLength_ElementsKind(PACKED_ELEMENTS), length);
        const { assert!(JSArray::kHeaderSize == 4 * kTaggedSize) };
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreatePromise(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let promise_map = JSFunctionRef::initial_map(
            &NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::Allocate(
            &raw mut a,
            MapRef::instance_size(&raw const promise_map),
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            promise_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectOffset(offset_of!(JSPromise, reactions_or_result_) as i32, kFullWriteBarrier),
            JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        const { assert!(Promise::kPending as i32 == 0) };
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectOffset(offset_of!(JSPromise, flags_) as i32, kFullWriteBarrier),
            JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        const { assert!(size_of::<JSPromise>() == (5 * kTaggedSize) as usize) };
        let mut offset = size_of::<JSPromise>() as i32;
        while offset < size_of::<JSPromise>() as i32 + Promise::kEmbedderFieldCount * kEmbedderDataSlotSize {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectOffset(offset, kFullWriteBarrier),
                JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            offset = offset.wrapping_add(kTaggedSize);
        }
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateLiteralArrayOrObject(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.Parameters();
        let mut effect = n.base.effect();
        let control = n.base.control();
        let feedback =
            JSHeapBroker::GetFeedbackForArrayOrObjectLiteral(Self::broker(this), CreateLiteralParameters::feedback(p));
        if !(*feedback).IsInsufficient() {
            let site = (*ProcessedFeedback::AsLiteral(feedback)).base.value();
            if !AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).has_value() {
                return Reducer::NoChange();
            }
            let mut max_properties = kMaxFastLiteralProperties;
            let mut maybe_value = Self::TryAllocateFastLiteral(
                this,
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
                AllocationSiteRef::boilerplate(&raw const site, Self::broker(this)).compiler_op_deref_const_42eec(),
                kMaxFastLiteralDepth,
                &raw mut max_properties,
            );
            if !maybe_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                return Reducer::NoChange();
            }
            CompilationDependencies::DependOnElementsKinds(Self::dependencies(this), site);
            let value = Effect::op_assign(
                &raw mut effect,
                *__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut maybe_value),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCreateEmptyLiteralArray(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateEmptyLiteralArrayNode::new(node);
        let p = n.Parameters();
        let feedback =
            JSHeapBroker::GetFeedbackForArrayOrObjectLiteral(Self::broker(this), FeedbackParameter::feedback(p));
        if !(*feedback).IsInsufficient() {
            let site = (*ProcessedFeedback::AsLiteral(feedback)).base.value();
            let initial_map = NativeContextRef::GetInitialJSArrayMap(
                &Self::native_context(this),
                Self::broker(this),
                AllocationSiteRef::GetElementsKind(&raw const site),
            );
            CompilationDependencies::DependOnElementsKind(Self::dependencies(this), site);
            let length = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
            rt::local!(slack_tracking_prediction, SlackTrackingPrediction);
            SlackTrackingPrediction::ctor(
                slack_tracking_prediction,
                initial_map,
                MapRef::instance_size(&raw const initial_map),
            );
            return Self::ReduceNewArray_i32(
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
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCreateEmptyLiteralObject(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        // Retrieve the initial map for the object.
        let map = JSFunctionRef::initial_map(
            &NativeContextRef::object_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        let js_object_map = JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), map.base.base, Self::broker(this));
        // Setup elements and properties.
        let elements = JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr();
        // Perform the allocation of the actual JSArray object.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut a,
            MapRef::instance_size(&raw const map),
            allocation_type::kYoung,
            Type::Any(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            js_object_map,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectElements(), elements);
        let mut i: i32 = 0;
        while i < MapRef::GetInObjectProperties(&raw const map) {
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForJSObjectInObjectProperty(map, i, MachineType::AnyTagged()),
                JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
            i = i.wrapping_add(1);
        }
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateLiteralRegExp(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSCreateLiteralOpNode::new(node);
        let p = n.Parameters();
        let mut effect = n.base.effect();
        let control = n.base.control();
        let feedback =
            JSHeapBroker::GetFeedbackForRegExpLiteral(Self::broker(this), CreateLiteralParameters::feedback(p));
        if !(*feedback).IsInsufficient() {
            let literal = (*ProcessedFeedback::AsRegExpLiteral(feedback)).base.value();
            let value = Effect::op_assign(
                &raw mut effect,
                Self::AllocateLiteralRegExp(this, effect.base.to_Node_ptr(), control.base.to_Node_ptr(), literal),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_Node_ptr(),
                control.base.to_Node_ptr(),
            );
            return AdvancedReducer::Replace(value);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSGetTemplateObject(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSGetTemplateObjectNode::new(node);
        let parameters = n.Parameters();
        let feedback = JSHeapBroker::GetFeedbackForTemplateObject(
            Self::broker(this),
            GetTemplateObjectParameters::feedback(parameters),
        );
        // TODO(v8:7790): Consider not generating JSGetTemplateObject operator
        // in the BytecodeGraphBuilder in the first place, if template_object is not
        // available.
        if (*feedback).IsInsufficient() {
            return Reducer::NoChange();
        }
        let template_object = (*ProcessedFeedback::AsTemplateObject(feedback)).base.value();
        let value = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            template_object.base.base.base.base,
            Self::broker(this),
        );
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            node,
            value,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceJSCreateFunctionContext(this: *mut Self, node: *mut Node) -> Reduction {
        let parameters = CreateFunctionContextParametersOf(Node::op(node));
        let scope_info = (*parameters).scope_info();
        let slot_count = (*parameters).slot_count();
        let scope_type = (*parameters).scope_type();
        // Use inline allocation for function contexts up to a size limit.
        if slot_count < kFunctionContextAllocationLimit {
            // JSCreateFunctionContext[slot_count < limit]](fun)
            let effect = NodeProperties::GetEffectInput(node, 0);
            let control = NodeProperties::GetControlInput(node, 0);
            let context = NodeProperties::GetContextInput(node);
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            // Ensure fully covered.
            const { assert!(Context::MIN_CONTEXT_SLOTS as i32 == 2) };
            let context_length = slot_count.wrapping_add(Context::MIN_CONTEXT_SLOTS as i32);
            match scope_type {
                EVAL_SCOPE => {
                    AllocationBuilder::AllocateContext(
                        &raw mut a,
                        context_length,
                        NativeContextRef::eval_context_map(&Self::native_context(this), Self::broker(this)),
                    );
                }
                FUNCTION_SCOPE => {
                    AllocationBuilder::AllocateContext(
                        &raw mut a,
                        context_length,
                        NativeContextRef::function_context_map(&Self::native_context(this), Self::broker(this)),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            AllocationBuilder::Store_ObjectRef(
                &raw mut a,
                &AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
                scope_info.base.base,
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForContextSlot(Context::PREVIOUS_INDEX as usize),
                context,
            );
            for i in Context::MIN_CONTEXT_SLOTS as i32..context_length {
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForContextSlot(i as usize),
                    JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
            }
            AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
            AllocationBuilder::FinishAndChange(&raw mut a, node);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSCreateWithContext(this: *mut Self, node: *mut Node) -> Reduction {
        let scope_info = ScopeInfoOf(Node::op(node));
        let extension = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let context = NodeProperties::GetContextInput(node);
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        // Ensure fully covered.
        const { assert!(Context::MIN_CONTEXT_EXTENDED_SLOTS as i32 == 3) };
        AllocationBuilder::AllocateContext(
            &raw mut a,
            Context::MIN_CONTEXT_EXTENDED_SLOTS as i32,
            NativeContextRef::with_context_map(&Self::native_context(this), Self::broker(this)),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
            scope_info.base.base,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForContextSlot(Context::PREVIOUS_INDEX as usize), context);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForContextSlot(Context::EXTENSION_INDEX as usize),
            extension,
        );
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateCatchContext(this: *mut Self, node: *mut Node) -> Reduction {
        let scope_info = ScopeInfoOf(Node::op(node));
        let exception = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let context = NodeProperties::GetContextInput(node);
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        // Ensure fully covered.
        const { assert!(Context::MIN_CONTEXT_SLOTS as i32 == 2) };
        AllocationBuilder::AllocateContext(
            &raw mut a,
            Context::MIN_CONTEXT_SLOTS as i32 + 1,
            NativeContextRef::catch_context_map(&Self::native_context(this), Self::broker(this)),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
            scope_info.base.base,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForContextSlot(Context::PREVIOUS_INDEX as usize), context);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForContextSlot(Context::THROWN_OBJECT_INDEX as usize),
            exception,
        );
        AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceJSCreateBlockContext(this: *mut Self, node: *mut Node) -> Reduction {
        let scope_info = ScopeInfoOf(Node::op(node));
        let context_length = ScopeInfoRef::ContextLength(&raw const scope_info);
        // Use inline allocation for block contexts up to a size limit.
        if context_length < kBlockContextAllocationLimit {
            // JSCreateBlockContext[scope[length < limit]](fun)
            let effect = NodeProperties::GetEffectInput(node, 0);
            let control = NodeProperties::GetControlInput(node, 0);
            let context = NodeProperties::GetContextInput(node);
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            // Ensure fully covered.
            const { assert!(Context::MIN_CONTEXT_SLOTS as i32 == 2) };
            AllocationBuilder::AllocateContext(
                &raw mut a,
                context_length,
                NativeContextRef::block_context_map(&Self::native_context(this), Self::broker(this)),
            );
            AllocationBuilder::Store_ObjectRef(
                &raw mut a,
                &AccessBuilder::ForContextSlot(Context::SCOPE_INFO_INDEX as usize),
                scope_info.base.base,
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForContextSlot(Context::PREVIOUS_INDEX as usize),
                context,
            );
            for i in Context::MIN_CONTEXT_SLOTS as i32..context_length {
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForContextSlot(i as usize),
                    JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr(),
                );
            }
            AdvancedReducer::RelaxControls(this as *mut AdvancedReducer, node, std::ptr::null_mut::<Node>());
            AllocationBuilder::FinishAndChange(&raw mut a, node);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }
}

pub unsafe fn GetObjectCreateMap(broker: *mut JSHeapBroker, prototype: HeapObjectRef) -> OptionalRef<MapRef> {
    let standard_map = JSFunctionRef::initial_map(
        &NativeContextRef::object_function(&JSHeapBroker::target_native_context(broker), broker),
        broker,
    );
    if ObjectRef::equals(&raw const prototype.base, MapRef::prototype(&raw const standard_map, broker).base) {
        return OptionalRef::<MapRef>::new_MapRef(standard_map);
    }
    if MapRef::oddball_type(&HeapObjectRef::map(&raw const prototype, broker), broker) == oddball_type::kNull {
        return OptionalRef::<MapRef>::new_MapRef(NativeContextRef::slow_object_with_null_prototype_map(
            &JSHeapBroker::target_native_context(broker),
            broker,
        ));
    }
    if ObjectRef::IsJSObject(&raw const prototype.base) {
        return JSObjectRef::GetObjectCreateMap(&ObjectRef::AsJSObject(&raw const prototype.base), broker);
    }
    OptionalRef::<MapRef>::new()
}

impl JSCreateLowering {
    pub unsafe fn ReduceJSCreateObject(this: *mut Self, node: *mut Node) -> Reduction {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let prototype = NodeProperties::GetValueInput(node, 0);
        let prototype_type = NodeProperties::GetType(prototype);
        if !prototype_type.IsHeapConstant() {
            return Reducer::NoChange();
        }
        let prototype_const = HeapConstantType::Ref(Type::AsHeapConstant(&raw const prototype_type));
        let maybe_instance_map = GetObjectCreateMap(Self::broker(this), prototype_const);
        if !maybe_instance_map.to_bool() {
            return Reducer::NoChange();
        }
        let instance_map = maybe_instance_map.compiler_value_const_c8d05();
        let mut properties = JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr();
        if MapRef::is_dictionary_map(&raw const instance_map) {
            // Allocate an empty NameDictionary as backing store for the properties.
            let map = JSHeapBroker::name_dictionary_map(Self::broker(this));
            let capacity = HashTableBase::ComputeCapacity(NameDictionary::kInitialCapacity as u32) as i32;
            let length = HashTable::<NameDictionary, NameDictionaryShape>::EntryToIndex::<
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(InternalIndex::new(capacity as usize));
            let size = <TaggedArrayBase<FixedArray, Object>>::internal_SizeFor_i32_c090c(length);
            let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
            AllocationBuilder::Allocate(&raw mut a, size, allocation_type::kYoung, Type::Any());
            AllocationBuilder::Store_ObjectRef(
                &raw mut a,
                &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
                map.base.base,
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForFixedArrayLengthLegacy(),
                MachineGraph::Uint32Constant(Self::jsgraph(this) as *mut MachineGraph, length as u32),
            );
            // Initialize HashTable fields.
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForHashTableBaseNumberOfElements(),
                JSGraph::SmiConstant(Self::jsgraph(this), 0),
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForHashTableBaseNumberOfDeletedElement(),
                JSGraph::SmiConstant(Self::jsgraph(this), 0),
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForHashTableBaseCapacity(),
                JSGraph::SmiConstant(Self::jsgraph(this), capacity),
            );
            // Initialize Dictionary fields.
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForDictionaryNextEnumerationIndex(),
                JSGraph::SmiConstant(Self::jsgraph(this), PropertyDetails::kInitialIndex),
            );
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForDictionaryObjectHashIndex(),
                JSGraph::SmiConstant(Self::jsgraph(this), PropertyArray::kNoHashSentinel),
            );
            // Initialize NameDictionary fields.
            AllocationBuilder::Store(
                &raw mut a,
                &AccessBuilder::ForNameDictionaryFlagsIndex(),
                JSGraph::SmiConstant(Self::jsgraph(this), NameDictionary::kFlagsDefault),
            );
            // Initialize the Properties fields.
            let undefined = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            const {
                assert!(
                    HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd
                        == NameDictionary::kFlagsIndex + 1
                )
            };
            for index in HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd..length {
                AllocationBuilder::Store(
                    &raw mut a,
                    &AccessBuilder::ForFixedArraySlot(index as usize, kNoWriteBarrier),
                    undefined,
                );
            }
            effect = AllocationBuilder::Finish(&raw mut a);
            properties = effect;
        }
        let instance_size = MapRef::instance_size(&raw const instance_map);
        if instance_size > kMaxRegularHeapObjectSize {
            return Reducer::NoChange();
        }
        rt::check!(
            !MapRef::IsInobjectSlackTrackingInProgress(&raw const instance_map),
            V8_Fatal,
            c"!instance_map.IsInobjectSlackTrackingInProgress()"
        );
        // Emit code to allocate the JSObject instance for the given
        // {instance_map}.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(&raw mut a, instance_size, allocation_type::kYoung, Type::Any());
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            instance_map.base.base,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectPropertiesOrHash(), properties);
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        // Initialize Object fields.
        let undefined = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let mut offset = JSObject::kHeaderSize;
        while offset < instance_size {
            AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSObjectOffset(offset, kNoWriteBarrier), undefined);
            offset = offset.wrapping_add(kTaggedSize);
        }
        effect = AllocationBuilder::Finish(&raw mut a);
        let value = effect;
        AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::Replace(value)
    }

    pub unsafe fn ReduceJSCreateStringWrapper(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let primitive_value = NodeProperties::GetValueInput(node, 0);
        let map = JSFunctionRef::initial_map(
            &NativeContextRef::string_function(&Self::native_context(this), Self::broker(this)),
            Self::broker(this),
        );
        rt::check!(
            !MapRef::IsInobjectSlackTrackingInProgress(&raw const map),
            V8_Fatal,
            c"!map.IsInobjectSlackTrackingInProgress()"
        );
        // Emit code to allocate the JSPrimitiveWrapper instance for the given {map}.
        let mut a =
            AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, TFGraph::start(Self::graph(this)));
        AllocationBuilder::Allocate(
            &raw mut a,
            size_of::<JSPrimitiveWrapper>() as i32,
            allocation_type::kYoung,
            Type::StringWrapper(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut a,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut a,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForJSPrimitiveWrapperValue(), primitive_value);
        AllocationBuilder::FinishAndChange(&raw mut a, node);
        Reducer::Changed(node)
    }

    /// The following functions all return nullptr iff there are too many arguments
    /// for inline allocation.
    /// Helper that allocates a FixedArray holding argument values recorded in the
    /// given {frame_state}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn TryAllocateArguments(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        frame_state: FrameState,
    ) -> *mut Node {
        let state_info = *frame_state.frame_state_info();
        let argument_count = FrameStateInfo::parameter_count_without_receiver(&raw const state_info) as i32;
        if argument_count == 0 {
            return JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let parameters_access = StateValuesAccess::new(parameters);
        let mut parameters_it = parameters_access.begin_without_receiver();
        // Actually allocate the backing store.
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::CanAllocateArray(&raw mut ab, argument_count, fixed_array_map, allocation_type::kYoung) {
            return std::ptr::null_mut::<Node>();
        }
        AllocationBuilder::AllocateArray(&raw mut ab, argument_count, fixed_array_map, allocation_type::kYoung);
        let mut i: i32 = 0;
        while i < argument_count {
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut ab,
                &AccessBuilder::ForFixedArrayElement(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                StateValuesAccess_iterator::node(&raw mut parameters_it),
            );
            i = i.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut parameters_it);
        }
        AllocationBuilder::Finish(&raw mut ab)
    }

    /// Helper that allocates a FixedArray holding argument values recorded in the
    /// given {frame_state}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn TryAllocateRestArguments(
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
            return JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let mut parameters_access = StateValuesAccess::new(parameters);
        let mut parameters_it =
            StateValuesAccess::begin_without_receiver_and_skip(&raw mut parameters_access, start_index);
        // Actually allocate the backing store.
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::CanAllocateArray(&raw mut ab, num_elements, fixed_array_map, allocation_type::kYoung) {
            return std::ptr::null_mut::<Node>();
        }
        AllocationBuilder::AllocateArray(&raw mut ab, num_elements, fixed_array_map, allocation_type::kYoung);
        let mut i: i32 = 0;
        while i < num_elements {
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut ab,
                &AccessBuilder::ForFixedArrayElement(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                StateValuesAccess_iterator::node(&raw mut parameters_it),
            );
            i = i.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut parameters_it);
        }
        AllocationBuilder::Finish(&raw mut ab)
    }

    /// Helper that allocates a FixedArray serving as a parameter map for values
    /// recorded in the given {frame_state}. Some elements map to slots within the
    /// given {context}. Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn TryAllocateAliasedArguments_FrameState(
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
            return JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr();
        }
        // If there is no aliasing, the arguments object elements are not special in
        // any way, we can just return an unmapped backing store instead.
        if parameter_count_without_receiver == 0 {
            return Self::TryAllocateArguments(this, effect, control, frame_state);
        }
        // Calculate number of argument values being aliased/mapped.
        let mapped_count = argument_count.min(parameter_count_without_receiver);
        *has_aliased_arguments = true;
        let sloppy_arguments_elements_map = JSHeapBroker::sloppy_arguments_elements_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::CanAllocateSloppyArgumentElements(
            &raw mut ab,
            mapped_count,
            sloppy_arguments_elements_map,
            allocation_type::kYoung,
        ) {
            return std::ptr::null_mut::<Node>();
        }
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        if !AllocationBuilder::CanAllocateArray(&raw mut ab, argument_count, fixed_array_map, allocation_type::kYoung) {
            return std::ptr::null_mut::<Node>();
        }
        // Prepare an iterator over argument values recorded in the frame state.
        let parameters = frame_state.parameters();
        let mut parameters_access = StateValuesAccess::new(parameters);
        let mut parameters_it =
            StateValuesAccess::begin_without_receiver_and_skip(&raw mut parameters_access, mapped_count);
        // The unmapped argument values recorded in the frame state are stored yet
        // another indirection away and then linked into the parameter map below,
        // whereas mapped argument values are replaced with a hole instead.
        AllocationBuilder::AllocateArray(&raw mut ab, argument_count, fixed_array_map, allocation_type::kYoung);
        for i in 0..mapped_count {
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut ab,
                &AccessBuilder::ForFixedArrayElement(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr(),
            );
        }
        let mut i = mapped_count;
        while i < argument_count {
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut ab,
                &AccessBuilder::ForFixedArrayElement(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                StateValuesAccess_iterator::node(&raw mut parameters_it),
            );
            i = i.wrapping_add(1);
            StateValuesAccess_iterator::op_inc(&raw mut parameters_it);
        }
        let arguments = AllocationBuilder::Finish(&raw mut ab);
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), arguments, control);
        AllocationBuilder::AllocateSloppyArgumentElements(
            &raw mut a,
            mapped_count,
            sloppy_arguments_elements_map,
            allocation_type::kYoung,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForSloppyArgumentsElementsContext(), context);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForSloppyArgumentsElementsArguments(), arguments);
        for i in 0..mapped_count {
            let idx = SharedFunctionInfoRef::context_parameters_start(&raw const shared)
                .wrapping_add(parameter_count_without_receiver)
                .wrapping_sub(1)
                .wrapping_sub(i);
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut a,
                &AccessBuilder::ForSloppyArgumentsElementsMappedEntry(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                JSGraph::ConstantNoHole(Self::jsgraph(this), idx as f64),
            );
        }
        AllocationBuilder::Finish(&raw mut a)
    }

    /// Helper that allocates a FixedArray serving as a parameter map for values
    /// unknown at compile-time, the true {arguments_length} and {arguments_frame}
    /// values can only be determined dynamically at run-time and are provided.
    /// Serves as backing store for JSCreateArguments nodes.
    pub unsafe fn TryAllocateAliasedArguments(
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
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NewArgumentsElements(
                    Self::simplified(this),
                    create_arguments_type::kUnmappedArguments,
                    parameter_count_without_receiver,
                ),
                arguments_length,
                effect,
            );
        }
        let mapped_count = parameter_count_without_receiver;
        let sloppy_arguments_elements_map = JSHeapBroker::sloppy_arguments_elements_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::CanAllocateSloppyArgumentElements(
            &raw mut ab,
            mapped_count,
            sloppy_arguments_elements_map,
            allocation_type::kYoung,
        ) {
            return std::ptr::null_mut::<Node>();
        }
        // From here on we are going to allocate a mapped (aka. aliased) elements
        // backing store. We do not statically know how many arguments exist, but
        // dynamically selecting the hole for some of the "mapped" elements allows
        // using a static shape for the parameter map.
        *has_aliased_arguments = true;
        // The unmapped argument values are stored yet another indirection away and
        // then linked into the parameter map below, whereas mapped argument values
        // (i.e. the first {mapped_count} elements) are replaced with a hole instead.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::NewArgumentsElements(
                Self::simplified(this),
                create_arguments_type::kMappedArguments,
                mapped_count,
            ),
            arguments_length,
            effect,
        );
        let arguments = effect;
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::AllocateSloppyArgumentElements(
            &raw mut a,
            mapped_count,
            sloppy_arguments_elements_map,
            allocation_type::kYoung,
        );
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForSloppyArgumentsElementsContext(), context);
        AllocationBuilder::Store(&raw mut a, &AccessBuilder::ForSloppyArgumentsElementsArguments(), arguments);
        for i in 0..mapped_count {
            let idx = SharedFunctionInfoRef::context_parameters_start(&raw const shared)
                .wrapping_add(parameter_count_without_receiver)
                .wrapping_sub(1)
                .wrapping_sub(i);
            let value = TFGraph::NewNode_Operator_ptr_Node_ptr_Node_ptr_T_70::<Hole>(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kTagged,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
                    JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                    arguments_length,
                ),
                JSGraph::ConstantNoHole(Self::jsgraph(this), idx as f64),
                JSGraph::TheHoleConstant(Self::jsgraph(this)),
            );
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut a,
                &AccessBuilder::ForSloppyArgumentsElementsMappedEntry(),
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                value,
            );
        }
        AllocationBuilder::Finish(&raw mut a)
    }

    pub unsafe fn AllocateElements(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        elements_kind: ElementsKind,
        capacity: i32,
    ) -> *mut Node {
        let elements_map: Handle<Map> = if IsDoubleElementsKind(elements_kind) {
            FactoryBase::<Factory>::internal_fixed_double_array_map_4c8de(
                Self::factory(this) as *mut FactoryBase<Factory>
            )
        } else {
            FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(Self::factory(this) as *mut FactoryBase<Factory>)
        };
        let access: ElementAccess = if IsDoubleElementsKind(elements_kind) {
            AccessBuilder::ForFixedDoubleArrayElement()
        } else {
            AccessBuilder::ForFixedArrayElement()
        };
        let value = JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr();
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::AllocateArray(
            &raw mut a,
            capacity,
            MakeRef_Map(Self::broker(this), elements_map),
            allocation_type::kYoung,
        );
        for i in 0..capacity {
            let index = JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64);
            AllocationBuilder::Store_ElementAccess_ref(&raw mut a, &raw const access, index, value);
        }
        AllocationBuilder::Finish(&raw mut a)
    }

    pub unsafe fn AllocateElements_vector_Node_ptr_ref(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        elements_kind: ElementsKind,
        values: *const __Cr_vector_Node_ptr_6063a,
    ) -> *mut Node {
        let capacity = __Cr_vector_Node_ptr_6063a::size(values) as i32;
        let elements_map: Handle<Map> = if IsDoubleElementsKind(elements_kind) {
            FactoryBase::<Factory>::internal_fixed_double_array_map_4c8de(
                Self::factory(this) as *mut FactoryBase<Factory>
            )
        } else {
            FactoryBase::<Factory>::internal_fixed_array_map_3c2a8(Self::factory(this) as *mut FactoryBase<Factory>)
        };
        let access: ElementAccess = if IsDoubleElementsKind(elements_kind) {
            AccessBuilder::ForFixedDoubleArrayElement()
        } else {
            AccessBuilder::ForFixedArrayElement()
        };
        // Actually allocate the backing store.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::AllocateArray(
            &raw mut a,
            capacity,
            MakeRef_Map(Self::broker(this), elements_map),
            allocation_type::kYoung,
        );
        for i in 0..capacity {
            let index = JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64);
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut a,
                &raw const access,
                index,
                *__Cr_vector_Node_ptr_6063a::op_index_const(values, i as usize),
            );
        }
        AllocationBuilder::Finish(&raw mut a)
    }

    pub unsafe fn TryAllocateFastLiteral(
        this: *mut Self,
        mut effect: *mut Node,
        control: *mut Node,
        boilerplate: JSObjectRef,
        max_depth: i32,
        max_properties: *mut i32,
    ) -> __Cr_optional_15d95<*mut Node> {
        if max_depth == 0 {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        // Prevent concurrent migrations of boilerplate objects.
        rt::local!(boilerplate_access_guard, JSHeapBroker_BoilerplateMigrationGuardIfNeeded);
        JSHeapBroker_BoilerplateMigrationGuardIfNeeded::ctor(boilerplate_access_guard, Self::broker(this));
        let _boilerplate_access_guard = rt::guard(boilerplate_access_guard);
        // Now that we hold the migration lock, get the current map.
        let boilerplate_map = HeapObjectRef::map(&raw const boilerplate.base.base, Self::broker(this));
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        CompilationDependencies::DependOnObjectSlotValue(
            Self::dependencies(this),
            boilerplate.base.base,
            offset_of!(HeapObject, map_) as i32,
            boilerplate_map.base.base,
        );
        let current_boilerplate_map =
            HeapObjectRef::map_direct_read(&raw const boilerplate.base.base, Self::broker(this));
        if !current_boilerplate_map.has_value()
            || !ObjectRef::equals(
                OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                    &mut current_boilerplate_map.compiler_op_arrow_const_e229c(),
                ) as *const ObjectRef,
                boilerplate_map.base.base,
            )
        {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        // Bail out if the boilerplate map has been deprecated.  The map could of
        // course be deprecated at some point after the line below, but it's not a
        // correctness issue -- it only means the literal won't be created with the
        // most up to date map(s).
        if MapRef::is_deprecated(&raw const boilerplate_map) {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        // We currently only support in-object properties.
        if MapRef::elements_kind(&HeapObjectRef::map(&raw const boilerplate.base.base, Self::broker(this)))
            == DICTIONARY_ELEMENTS
            || MapRef::is_dictionary_map(&HeapObjectRef::map(&raw const boilerplate.base.base, Self::broker(this)))
            || !JSObjectRef::raw_properties_or_hash(&raw const boilerplate, Self::broker(this)).has_value()
        {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        let properties = JSObjectRef::raw_properties_or_hash(&raw const boilerplate, Self::broker(this))
            .compiler_op_deref_const_636c6();
        let empty = ObjectRef::IsSmi(&raw const properties)
            || ObjectRef::equals(
                &raw const properties,
                JSHeapBroker::empty_fixed_array(Self::broker(this)).base.base.base,
            )
            || ObjectRef::equals(&raw const properties, JSHeapBroker::empty_property_array(Self::broker(this)).base);
        if !empty {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        // Compute the in-object properties to store first (might have effects).
        let mut inobject_fields = ZoneVector_pair_FieldAccess_Node_ptr::new(Self::zone(this));
        ZoneVector_pair_FieldAccess_Node_ptr::internal_reserve_usize_6018d(
            &raw mut inobject_fields,
            MapRef::GetInObjectProperties(&raw const boilerplate_map) as usize,
        );
        let boilerplate_nof = MapRef::NumberOfOwnDescriptors(&raw const boilerplate_map);
        let mut range_1 = InternalIndex_Range::new(boilerplate_nof as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let property_details = MapRef::GetPropertyDetails(&raw const boilerplate_map, Self::broker(this), i);
                if property_details.location() != property_location::kField {
                    break 'next;
                }
                let v_1 = *max_properties;
                *max_properties = v_1.wrapping_sub(1);
                if v_1 == 0 {
                    return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                }
                let property_name = MapRef::GetPropertyKey(&raw const boilerplate_map, Self::broker(this), i);
                let mut index = FieldIndex::ForDetails(
                    MapRef::object(&raw const boilerplate_map).internal_op_deref_const_a21ff(),
                    property_details,
                );
                let const_field_info = ConstFieldInfo::new_MapRef(boilerplate_map);
                rt::local!(access, FieldAccess);
                FieldAccess::ctor(
                    access,
                    kTaggedBase,
                    index.offset(),
                    MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const property_name)),
                    OptionalRef::<MapRef>::new(),
                    Type::Any(),
                    MachineType::AnyTagged(),
                    kFullWriteBarrier,
                    c"TryAllocateFastLiteral".as_ptr(),
                    const_field_info,
                    false,
                    kExternalPointerNullTag,
                    kTrustedPointerNullTag,
                    false,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                // Note: the use of RawInobjectPropertyAt (vs. the higher-level
                // GetOwnFastConstantDataProperty) here is necessary, since the underlying
                // value may be `uninitialized`, which the latter explicitly does not
                // support.
                let maybe_boilerplate_value =
                    JSObjectRef::RawInobjectPropertyAt(&raw const boilerplate, Self::broker(this), index);
                if !maybe_boilerplate_value.has_value() {
                    return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                }
                // Note: We don't need to take a compilation dependency verifying the value
                // of `boilerplate_value`, since boilerplate properties are constant after
                // initialization modulo map migration. We protect against concurrent map
                // migrations (other than elements kind transition, which don't affect us)
                // via the boilerplate_migration_access lock.
                let boilerplate_value = maybe_boilerplate_value.compiler_value_const_89a8a();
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
                    || ObjectRef::IsUninitializedHeapNumber(&raw const boilerplate_value)
                {
                    (*access).const_field_info = ConstFieldInfo::None_();
                }
                let value: *mut Node = if ObjectRef::IsJSObject(&raw const boilerplate_value) {
                    let boilerplate_object = ObjectRef::AsJSObject(&raw const boilerplate_value);
                    let mut maybe_value = Self::TryAllocateFastLiteral(
                        this,
                        effect,
                        control,
                        boilerplate_object,
                        max_depth.wrapping_sub(1),
                        max_properties,
                    );
                    if !maybe_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                        return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                    }
                    effect = *__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut maybe_value);
                    effect
                } else if property_details.representation().IsDouble() {
                    // Allocate a mutable or uninitialized HeapNumber and store the value
                    // into it.
                    let is_uninitialized = ObjectRef::IsUninitializedHeapNumber(&raw const boilerplate_value);
                    let map: MapRef = if is_uninitialized {
                        JSHeapBroker::uninitialized_heap_number_map(Self::broker(this))
                    } else {
                        JSHeapBroker::heap_number_map(Self::broker(this))
                    };
                    let number: f64 = if is_uninitialized {
                        0.0
                    } else {
                        HeapNumberRef::value(&ObjectRef::AsHeapNumber(&raw const boilerplate_value))
                    };
                    let mut builder = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                    AllocationBuilder::Allocate(
                        &raw mut builder,
                        size_of::<HeapNumber>() as i32,
                        allocation_type::kYoung,
                        Type::Any(),
                    );
                    AllocationBuilder::Store_ObjectRef(
                        &raw mut builder,
                        &AccessBuilder::ForMap(
                            kMapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                        ),
                        map.base.base,
                    );
                    AllocationBuilder::Store(
                        &raw mut builder,
                        &AccessBuilder::ForHeapNumberValue(),
                        JSGraph::ConstantNoHole(Self::jsgraph(this), number),
                    );
                    effect = AllocationBuilder::Finish(&raw mut builder);
                    effect
                } else {
                    // It's fine to store the 'uninitialized' marker into a Smi field since
                    // it will get overwritten anyways and the store's MachineType (AnyTagged)
                    // is compatible with it.
                    JSGraph::ConstantMaybeHole(Self::jsgraph(this), boilerplate_value, Self::broker(this))
                };
                ZoneVector_pair_FieldAccess_Node_ptr::internal_push_back_T_687cb(
                    &raw mut inobject_fields,
                    &mut make_pair_FieldAccess_ref_Node_ptr_ref(access, value),
                );
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Fill slack at the end of the boilerplate object with filler maps.
        let boilerplate_length = MapRef::GetInObjectProperties(&raw const boilerplate_map);
        let mut index = ZoneVector_pair_FieldAccess_Node_ptr::size(&raw const inobject_fields) as i32;
        while index < boilerplate_length {
            // TODO(wenyuzhao): Fix incorrect MachineType when V8_MAP_PACKING is
            // enabled.
            let mut access =
                AccessBuilder::ForJSObjectInObjectProperty(boilerplate_map, index, MachineType::AnyTagged());
            let value = JSGraph::HeapConstantNoHole(
                Self::jsgraph(this),
                Handle::<HeapObject>::new_T_172::<Map>(FactoryBase::<Factory>::internal_one_pointer_filler_map_54636(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                )),
            );
            ZoneVector_pair_FieldAccess_Node_ptr::internal_push_back_T_687cb(
                &raw mut inobject_fields,
                &mut make_pair_FieldAccess_ref_Node_ptr_ref(&raw mut access, value),
            );
            index = index.wrapping_add(1);
        }
        // Setup the elements backing store.
        let mut maybe_elements =
            Self::TryAllocateFastLiteralElements(this, effect, control, boilerplate, max_depth, max_properties);
        if !maybe_elements.base.base.base.base.base.__Cr_has_value_const_bef97() {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        let elements = *__Cr_optional_15d95::<*mut Node>::__Cr_value_f7c19(&raw mut maybe_elements);
        if Operator::EffectOutputCount(Node::op(elements)) > 0 {
            effect = elements;
        }
        // Actually allocate and initialize the object.
        let mut builder = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut builder,
            MapRef::instance_size(&raw const boilerplate_map),
            allocation_type::kYoung,
            Type::For(boilerplate_map, Self::broker(this)),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut builder,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            boilerplate_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut builder,
            &AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(&raw mut builder, &AccessBuilder::ForJSObjectElements(), elements);
        if ObjectRef::IsJSArray(&raw const boilerplate.base.base.base) {
            let boilerplate_array = ObjectRef::AsJSArray(&raw const boilerplate.base.base.base);
            AllocationBuilder::Store_ObjectRef(
                &raw mut builder,
                &AccessBuilder::ForJSArrayLength_ElementsKind(MapRef::elements_kind(&HeapObjectRef::map(
                    &raw const boilerplate_array.base.base.base,
                    Self::broker(this),
                ))),
                JSArrayRef::GetBoilerplateLength(&raw const boilerplate_array, Self::broker(this)),
            );
        }
        for inobject_field in rt::each(
            ZoneVector_pair_FieldAccess_Node_ptr::begin(&raw mut inobject_fields),
            ZoneVector_pair_FieldAccess_Node_ptr::end(&raw mut inobject_fields),
        ) {
            AllocationBuilder::Store(&raw mut builder, &raw const (*inobject_field).first, (*inobject_field).second);
        }
        __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(AllocationBuilder::Finish(&raw mut builder))
    }

    pub unsafe fn TryAllocateFastLiteralElements(
        this: *mut Self,
        mut effect: *mut Node,
        control: *mut Node,
        boilerplate: JSObjectRef,
        max_depth: i32,
        max_properties: *mut i32,
    ) -> __Cr_optional_15d95<*mut Node> {
        let maybe_boilerplate_elements =
            JSObjectRef::elements(&raw const boilerplate, Self::broker(this), kRelaxedLoad);
        if !maybe_boilerplate_elements.has_value() {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        let boilerplate_elements = maybe_boilerplate_elements.compiler_value_const_e780c();
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        CompilationDependencies::DependOnObjectSlotValue(
            Self::dependencies(this),
            boilerplate.base.base,
            offset_of!(JSObject, elements_) as i32,
            boilerplate_elements.base.base,
        );
        // Empty or copy-on-write elements just store a constant.
        let elements_length = FixedArrayBaseRef::length(&raw const boilerplate_elements);
        let elements_map = HeapObjectRef::map(&raw const boilerplate_elements.base, Self::broker(this));
        // Protect against concurrent changes to the boilerplate object by checking
        // for an identical value at the end of the compilation.
        CompilationDependencies::DependOnObjectSlotValue(
            Self::dependencies(this),
            boilerplate_elements.base,
            offset_of!(HeapObject, map_) as i32,
            elements_map.base.base,
        );
        if FixedArrayBaseRef::length(&raw const boilerplate_elements) == 0
            || MapRef::IsFixedCowArrayMap(&raw const elements_map, Self::broker(this))
        {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                boilerplate_elements.base.base,
                Self::broker(this),
            ));
        }
        // Compute the elements to store first (might have effects).
        let mut elements_values =
            ZoneVector::<*mut Node>::internal_new_usize_Zone_ptr_b8ab7(elements_length as usize, Self::zone(this));
        if ObjectRef::IsFixedDoubleArray(&raw const boilerplate_elements.base.base) {
            let size = <PrimitiveArrayBase<FixedDoubleArray, f64>>::internal_SizeFor_i32_1c1a1(
                FixedArrayBaseRef::length(&raw const boilerplate_elements) as i32,
            ) as u32;
            if size > kMaxRegularHeapObjectSize as u32 {
                return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
            }
            let elements = ObjectRef::AsFixedDoubleArray(&raw const boilerplate_elements.base.base);
            for i in 0..elements_length {
                let value = FixedDoubleArrayRef::GetFromImmutableFixedDoubleArray(&raw const elements, i as i32);
                *ZoneVector::<*mut Node>::op_index(&raw mut elements_values, i as usize) = if value.is_hole_nan() {
                    JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr()
                } else {
                    JSGraph::ConstantNoHole(Self::jsgraph(this), Float64::get_scalar(&raw const value))
                };
            }
        } else {
            let elements = ObjectRef::AsFixedArray(&raw const boilerplate_elements.base.base);
            for i in 0..elements_length {
                let v_1 = *max_properties;
                *max_properties = v_1.wrapping_sub(1);
                if v_1 == 0 {
                    return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                }
                let element_value = FixedArrayRef::TryGet(&raw const elements, Self::broker(this), i);
                if !element_value.has_value() {
                    return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                }
                if ObjectRef::IsJSObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                    &mut element_value.compiler_op_arrow_const_e4f7d(),
                )) {
                    let mut object = Self::TryAllocateFastLiteral(
                        this,
                        effect,
                        control,
                        ObjectRef::AsJSObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                            &mut element_value.compiler_op_arrow_const_e4f7d(),
                        )),
                        max_depth.wrapping_sub(1),
                        max_properties,
                    );
                    if !object.base.base.base.base.base.__Cr_has_value_const_bef97() {
                        return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                    }
                    effect = *__Cr_optional_15d95::<*mut Node>::__Cr_op_deref_67575(&raw mut object);
                    *ZoneVector::<*mut Node>::op_index(&raw mut elements_values, i as usize) = effect;
                } else {
                    *ZoneVector::<*mut Node>::op_index(&raw mut elements_values, i as usize) =
                        JSGraph::ConstantMaybeHole(
                            Self::jsgraph(this),
                            element_value.compiler_op_deref_const_636c6(),
                            Self::broker(this),
                        );
                }
            }
        }
        // Allocate the backing store array and store the elements.
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        rt::check!(
            AllocationBuilder::CanAllocateArray(
                &raw mut ab,
                elements_length as i32,
                elements_map,
                allocation_type::kYoung
            ),
            V8_Fatal,
            c"ab.CanAllocateArray(elements_length, elements_map, AllocationType::kYoung)"
        );
        AllocationBuilder::AllocateArray(&raw mut ab, elements_length as i32, elements_map, allocation_type::kYoung);
        let access: ElementAccess = if ObjectRef::IsFixedDoubleArray(&raw const boilerplate_elements.base.base) {
            AccessBuilder::ForFixedDoubleArrayElement()
        } else {
            AccessBuilder::ForFixedArrayElement()
        };
        for i in 0..elements_length {
            AllocationBuilder::Store_ElementAccess_ref(
                &raw mut ab,
                &raw const access,
                JSGraph::ConstantNoHole(Self::jsgraph(this), i as f64),
                *ZoneVector::<*mut Node>::op_index(&raw mut elements_values, i as usize),
            );
        }
        __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(AllocationBuilder::Finish(&raw mut ab))
    }

    pub unsafe fn AllocateLiteralRegExp(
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
        const { assert!(offset_of!(JSRegExp, data_) == JSObject::kHeaderSize as usize) };
        const { assert!(offset_of!(JSRegExp, flags_) == offset_of!(JSRegExp, data_) + kTaggedSize as usize) };
        const { assert!(JSRegExp::kHeaderSize as usize == offset_of!(JSRegExp, flags_) + kTaggedSize as usize) };
        const { assert!(JSRegExp::kLastIndexOffset == JSRegExp::kHeaderSize) };
        let mut builder = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::Allocate(
            &raw mut builder,
            JSRegExp::Size(),
            allocation_type::kYoung,
            Type::For(initial_map, Self::broker(this)),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut builder,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            initial_map.base.base,
        );
        AllocationBuilder::Store(
            &raw mut builder,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store(
            &raw mut builder,
            &AccessBuilder::ForJSObjectElements(),
            JSGraph::EmptyFixedArrayConstant(Self::jsgraph(this)).to_Node_ptr(),
        );
        AllocationBuilder::Store_ObjectRef(
            &raw mut builder,
            &AccessBuilder::ForJSRegExpData(),
            RegExpBoilerplateDescriptionRef::data(&raw const boilerplate, Self::broker(this)).base,
        );
        AllocationBuilder::Store(
            &raw mut builder,
            &AccessBuilder::ForJSRegExpFlags(),
            JSGraph::SmiConstant(Self::jsgraph(this), RegExpBoilerplateDescriptionRef::flags(&raw const boilerplate)),
        );
        AllocationBuilder::Store(
            &raw mut builder,
            &AccessBuilder::ForJSRegExpLastIndex(),
            JSGraph::SmiConstant(Self::jsgraph(this), JSRegExp::kInitialLastIndexValue),
        );
        AllocationBuilder::Finish(&raw mut builder)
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

/// Lowers JSCreate-level operators to fast (inline) allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLowering {
    pub base: AdvancedReducer,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLowering_vtable {
    pub destroy: unsafe fn(*mut JSCreateLowering),
    pub delete: unsafe fn(*mut JSCreateLowering),
    pub reducer_name: unsafe fn(*const JSCreateLowering) -> *const i8,
    pub Finalize: unsafe fn(*mut JSCreateLowering),
    pub Reduce: unsafe fn(*mut JSCreateLowering, *mut Node) -> Reduction,
}

pub static JSCreateLowering_VTABLE: rt::Const<(rt::VTable<JSCreateLowering_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCreateLowering_vtable {
        destroy: JSCreateLowering::dtor,
        delete: |p0| unsafe {
            JSCreateLowering::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: JSCreateLowering::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: JSCreateLowering::Reduce,
    },
},));

impl JSCreateLowering {
    #[inline]
    pub unsafe fn new(
        editor: *mut AdvancedReducer_Editor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self { base: AdvancedReducer::new(editor), jsgraph_: jsgraph, broker_: broker, zone_: zone };
        this.base.base.vptr = &raw const JSCreateLowering_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSCreateLowering".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}
