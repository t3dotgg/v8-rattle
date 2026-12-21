// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-native-context-specialization.cc, src/compiler/js-native-context-specialization.h

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::functional::{__policy_storage, function, function_3, less};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseFnFunction_21, optional, optional_2, optional_3};
use crate::lib::ostream::{ostream, shl, shl_2};
use crate::lib::set::SetElementsKind;
use crate::lib::string::string;
use crate::lib::unordered_set::UnorderedSetEqualToString;
use crate::lib::utility::pair;
use crate::src::api::api::ApiFunction;
use crate::src::base::flags;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_6, BitField};
use crate::src::base::flags::{
    BytecodeGraphBuilderFlags, CheckMapsFlags, DefineKeyedOwnPropertyInLiteralFlags, Flags, bitand_4,
};
use crate::src::base::logging::{check, check_eq, unreachable};
use crate::src::base::macros::arraysize_2;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::{ExternalReference, ExternalReferenceType};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{BoolT, Int32T, PHI_MACHINE_REPRESENTATION_OF_BOOLEAN, SloppyTNode, TNode, Word32T};
use crate::src::common::globals::{
    AllocationType, BranchHint, ConvertReceiverMode, DefineKeyedOwnPropertyInLiteralFlag, EXTERNAL_BIGINT64_ARRAY,
    EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY, KeyedAccessLoadMode, KeyedAccessStoreMode, LanguageMode,
    MAX_DOUBLE_STRING_LENGTH, MAX_INT, MAX_UINT32, RELAXED_LOAD, SilenceNanMode, SpeculationMode, StubCallMode,
    TAGGED_SIZE, TypedArrayAccessMode, WhereToStart, load_mode_handles_holes, load_mode_handles_oob,
    store_mode_can_grow, store_mode_handles_cow, store_mode_ignores_type_array_oob,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::{AccessInfoFactory, ElementAccessInfo, PropertyAccessInfo};
use crate::src::compiler::allocation_builder::AllocationBuilder;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, FrameState, RegionObservability, frame_state_info_of, projection_index_of,
};
use crate::src::compiler::common_utils::concatenate_strings;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::fast_api_calls::get_fast_api_call_target;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{
    ContinuationFrameStateMode, OutputFrameStateCombine, clone_frame_state,
    create_stub_builtin_continuation_frame_state,
};
use crate::src::compiler::globals::{BaseTaggedness, CallFeedbackRelation, get_array_type_from_elements_kind};
use crate::src::compiler::graph_assembler::{IfBuilder1, JSGraphAssembler};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AccessMode, CFunctionInfoWithDetails, FunctionTemplateInfoRef, HeapObjectRef, JSObjectRef, MapRef, NameRef,
    NativeContextRef, OddballType, OptionalJSObjectRef, OptionalJSTypedArrayRef, OptionalMapRef, OptionalNameRef,
    OptionalObjectRef, PropertyCellRef, is_any_store,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallFrequency, ForInMode, JSBinaryOpNode, JSCallNode, JSCallOrConstructNode, JSDefineKeyedOwnPropertyInLiteralNode,
    JSDefineKeyedOwnPropertyNode, JSDefineNamedOwnPropertyNode, JSFindNonDefaultConstructorOrConstructNode,
    JSForInNextNode, JSGetIteratorNode, JSHasPropertyNode, JSLoadGlobalNode, JSLoadNamedFromSuperNode, JSLoadNamedNode,
    JSLoadPropertyNode, JSOperatorBuilder, JSSetKeyedPropertyNode, JSSetNamedPropertyNode, JSStoreGlobalNode,
    JSStoreInArrayLiteralNode, ToObjectMode, to_object_mode_of,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, NumberMatcher, ValueMatcher};
use crate::src::compiler::node_properties::{InferMapsResult, NodeProperties};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::processed_feedback::{
    ElementAccessFeedback, HomomorphicPropertyAccessFeedback, KeyedAccessMode, MegaDOMPropertyAccessFeedback,
    NamedAccessFeedback, ProcessedFeedbackKind,
};
use crate::src::compiler::property_access_builder::{
    PropertyAccessBuilder, has_only_non_resizable_typed_array_maps, has_only_string_maps, has_only_string_wrapper_maps,
};
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, CheckFloat64HoleMode, CheckMapsFlag, ConstFieldInfo, ElementAccess, ElementsTransition,
    ElementsTransitionMode, ElementsTransitionWithMultipleSources, FieldAccess, GrowFastElementsMode,
    NumberOperationHint, SimplifiedOperatorBuilder, bitor, check_bounds_flag,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::iterator::zip_map_ref;
use crate::src::copies::lib::algorithm::remove_if_map_ref;
use crate::src::copies::lib::ostream::{endl_plain, shl_function_template_info_ref, shl_property_cell_ref, shl_string_2};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_shift_size, is_double_elements_kind, is_fast_elements_kind, is_holey_elements_kind,
    is_holey_or_dictionary_elements_kind, is_rab_gsab_typed_array_elements_kind, is_simple_map_change_transition,
    is_smi_elements_kind, is_smi_or_object_elements_kind, is_typed_array_elements_kind,
    is_typed_array_or_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject};
use crate::src::objects::objects::{Object, is_special_receiver_instance_type};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyCellType, PropertyKind, PropertyLocation, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::tagged::Tagged;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck_ge;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{NodeVector, ZoneUnorderedSetString, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::heap_refs::ObjectRef, src::compiler::opcodes::IrOpcode};

/// Specializes a given JSGraph to a given native context, potentially constant
/// folding some {LoadGlobal} nodes or strength reducing some {StoreGlobal}
/// nodes.  And also specializes {load_named} and {set_named_property} nodes
/// according to type feedback (if available).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub flags: Flags<JSNativeContextSpecializationFlag, u32>,
    pub global_object: Handle_2<JSGlobalObject>,
    pub global_proxy: Handle_2<JSGlobalProxy>,
    pub zone: Ptr<Zone>,
    pub shared_zone: Ptr<Zone>,
    pub type_cache: Ptr<TypeCache>,
    pub created_strings: ZoneUnorderedSetString,
}

rt::derives!(JSNativeContextSpecialization, base: AdvancedReducer);

impl JSNativeContextSpecialization {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.created_strings.destroy();
        AdvancedReducer::destroy(self);
    }
}

/// Flags that control the mode of operation.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSNativeContextSpecializationFlag {
    NoFlags = 0,
    BailoutOnUninitialized = 1 << 0,
}

/// A triple of nodes that represents a continuation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueEffectControl {
    pub value: Ptr<Node>,
    pub effect: Ptr<Node>,
    pub control: Ptr<Node>,
}

impl ValueEffectControl {
    #[inline]
    pub unsafe fn new(value: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) -> Self {
        Self { value, effect, control }
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<Node> { self.value }

    #[inline]
    pub unsafe fn effect(&self) -> Ptr<Node> { self.effect }

    #[inline]
    pub unsafe fn control(&self) -> Ptr<Node> { self.control }
}

/// Checks if we know at compile time that the {receiver} either definitely
/// has the {prototype} in it's prototype chain, or the {receiver} definitely
/// doesn't have the {prototype} in it's prototype chain.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSNativeContextSpecializationInferHasInPrototypeChainResult {
    IsInPrototypeChain,
    IsNotInPrototypeChain,
    MayBeInPrototypeChain,
}

impl JSNativeContextSpecialization {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"JSNativeContextSpecialization".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<JSNativeContextSpecializationFlag, u32> { self.flags }

    #[inline]
    pub unsafe fn native_context(&self) -> NativeContextRef { self.broker().target_native_context() }

    #[inline]
    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.broker().dependencies() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationVtable {
    pub destroy: unsafe fn(*mut JSNativeContextSpecialization),
    pub delete: unsafe fn(*mut JSNativeContextSpecialization),
    pub reducer_name: unsafe fn(*const JSNativeContextSpecialization) -> *const i8,
    pub finalize: unsafe fn(*mut JSNativeContextSpecialization),
    pub reduce: unsafe fn(*mut JSNativeContextSpecialization, *mut Node) -> Reduction,
}

impl rt::Destroy for JSNativeContextSpecialization {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSNativeContextSpecialization) { JSNativeContextSpecialization::destroy(&*this) }
}

pub static JS_NATIVE_CONTEXT_SPECIALIZATION_VTABLE: rt::Const<(rt::VTable<JSNativeContextSpecializationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSNativeContextSpecializationVtable {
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

pub unsafe fn has_number_maps(broker: Ptr<JSHeapBroker>, maps: Ptr<ZoneVector<MapRef>>) -> bool {
    for map in rt::values(maps.begin(), maps.end()) {
        if map.is_heap_number_map() {
            return true;
        }
    }
    false
}

pub unsafe fn has_only_js_array_maps(broker: Ptr<JSHeapBroker>, maps: Ptr<ZoneVector<MapRef>>) -> bool {
    for map in rt::values(maps.begin(), maps.end()) {
        if !map.is_js_array_map() {
            return false;
        }
    }
    true
}

impl JSNativeContextSpecialization {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        flags: Flags<JSNativeContextSpecializationFlag, u32>,
        zone: Ptr<Zone>,
        shared_zone: Ptr<Zone>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(JS_NATIVE_CONTEXT_SPECIALIZATION_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().flags = flags;
        self.m().global_object = broker.target_native_context().global_object(broker).object();
        self.m().global_proxy = broker.target_native_context().global_proxy_object(broker).object();
        self.m().zone = zone;
        self.m().shared_zone = shared_zone;
        self.m().type_cache = TypeCache::get();
        self.created_strings.construct(zone, 0);
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::JSAdd => return self.reduce_js_add(node),
            IrOpcodeValue::JSAsyncFunctionEnter => return self.reduce_js_async_function_enter(node),
            IrOpcodeValue::JSAsyncFunctionReject => return self.reduce_js_async_function_reject(node),
            IrOpcodeValue::JSAsyncFunctionResolve => return self.reduce_js_async_function_resolve(node),
            IrOpcodeValue::JSGetSuperConstructor => return self.reduce_js_get_super_constructor(node),
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                return self.reduce_js_find_non_default_constructor_or_construct(node);
            }
            IrOpcodeValue::JSInstanceOf => return self.reduce_js_instance_of(node),
            IrOpcodeValue::JSHasInPrototypeChain => return self.reduce_js_has_in_prototype_chain(node),
            IrOpcodeValue::JSOrdinaryHasInstance => return self.reduce_js_ordinary_has_instance(node),
            IrOpcodeValue::JSPromiseResolve => return self.reduce_js_promise_resolve(node),
            IrOpcodeValue::JSResolvePromise => return self.reduce_js_resolve_promise(node),
            IrOpcodeValue::JSLoadGlobal => return self.reduce_js_load_global(node),
            IrOpcodeValue::JSStoreGlobal => return self.reduce_js_store_global(node),
            IrOpcodeValue::JSLoadNamed => return self.reduce_js_load_named(node),
            IrOpcodeValue::JSLoadNamedFromSuper => return self.reduce_js_load_named_from_super(node),
            IrOpcodeValue::JSSetNamedProperty => return self.reduce_js_set_named_property(node),
            IrOpcodeValue::JSHasProperty => return self.reduce_js_has_property(node),
            IrOpcodeValue::JSLoadProperty => return self.reduce_js_load_property(node),
            IrOpcodeValue::JSSetKeyedProperty => return self.reduce_js_set_keyed_property(node),
            IrOpcodeValue::JSDefineKeyedOwnProperty => return self.reduce_js_define_keyed_own_property(node),
            IrOpcodeValue::JSDefineNamedOwnProperty => return self.reduce_js_define_named_own_property(node),
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral => {
                return self.reduce_js_define_keyed_own_property_in_literal(node);
            }
            IrOpcodeValue::JSStoreInArrayLiteral => return self.reduce_js_store_in_array_literal(node),
            IrOpcodeValue::JSToObject => return self.reduce_js_to_object(node),
            IrOpcodeValue::JSToString => return self.reduce_js_to_string(node),
            IrOpcodeValue::JSGetIterator => return self.reduce_js_get_iterator(node),
            _ => {}
        }
        Reducer::no_change()
    }

    /// Utility for folding string constant concatenation.
    /// Supports JSAdd nodes and nodes typed as string or number.
    /// Public for the sake of unit testing.
    /// If {node} is a HeapConstant<String>, return the String's length. If {node} is
    /// a number, return the maximum size that a stringified number can have.
    /// Otherwise, we can't easily convert {node} into a String, and we return
    /// nullopt.
    pub unsafe fn get_max_string_length(broker: Ptr<JSHeapBroker>, node: Ptr<Node>) -> optional_2<usize> {
        let matcher = HeapObjectMatcher::new(node);
        if matcher.has_resolved_value() && matcher.ref_(broker).is_string() {
            let input = matcher.ref_(broker).as_string();
            return optional_2::<usize>::from_value_u32(input.length());
        }
        let number_matcher = NumberMatcher::new(node);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&number_matcher) {
            return optional_2::<usize>::from_value_i32(MAX_DOUBLE_STRING_LENGTH);
        }
        // We don't support objects with possibly monkey-patched prototype.toString
        // as it might have side-effects, so we shouldn't attempt lowering them.
        optional_2::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn reduce_js_to_string(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSToString));
        let input = node.input_at(0);
        let matcher = HeapObjectMatcher::new(input);
        if matcher.has_resolved_value() && matcher.ref_(self.broker()).is_string() {
            let reduction = Reducer::changed(input); // JSToString(x:string) => x
            self.replace_with_value(node, reduction.replacement(), Ptr::null(), Ptr::null());
            return reduction;
        }
        // TODO(turbofan): This optimization is weaker than what we used to have
        // in js-typed-lowering for OrderedNumbers. We don't have types here though,
        // so alternative approach should be designed if this causes performance
        // regressions and the stronger optimization should be re-implemented.
        let number_matcher = NumberMatcher::new(input);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&number_matcher) {
            let num_str = self.broker().local_isolate_or_isolate().factory().double_to_string(
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&number_matcher),
                true,
                NumberCacheMode::Both,
            );
            let reduced = self.graph().new_node_2(self.common().heap_constant(Ptr::to(
                &mut Handle_2::<HeapObject>::from_handle(
                    self.broker().canonical_persistent_handle_handle::<_, Tagged<String>>(num_str),
                ),
            )));
            self.replace_with_value(node, reduced, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(reduced);
        }
        Reducer::no_change()
    }

    /// Return a String from {node}, which should be either a HeapConstant<String>
    /// (in which case we return the String), or a number (in which case we convert
    /// it to a String).
    pub unsafe fn create_string_constant(&self, node: Ptr<Node>) -> Handle_2<String> {
        rt::dcheck!(IrOpcode::is_constant_opcode(node.opcode()));
        let number_matcher = NumberMatcher::new(node);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&number_matcher) {
            // Note that we do not store the result of NumberToString in
            // {created_strings}, because the latter is used to know if strings are
            // safe to be used in the background, but we always have as additional
            // information the node from which the string was created ({node} is that
            // case), and if this node is a kHeapNumber, then we know that we must have
            // created the string, and that there it is safe to read. So, we don't need
            // {created_strings} in that case.
            self.broker().local_isolate_or_isolate().factory().double_to_string(
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&number_matcher),
                true,
                NumberCacheMode::Both,
            )
        } else {
            let matcher = HeapObjectMatcher::new(node);
            if matcher.has_resolved_value() && matcher.ref_(self.broker()).is_string() {
                matcher.ref_(self.broker()).as_string().object()
            } else {
                unreachable!()
            }
        }
    }
}

pub unsafe fn is_string_constant(broker: Ptr<JSHeapBroker>, node: Ptr<Node>) -> bool {
    let matcher = HeapObjectMatcher::new(node);
    matcher.has_resolved_value() && matcher.ref_(broker).is_string()
}

pub unsafe fn is_string_with_non_accessible_content(broker: Ptr<JSHeapBroker>, node: Ptr<Node>) -> bool {
    let matcher = HeapObjectMatcher::new(node);
    if matcher.has_resolved_value() && matcher.ref_(broker).is_string() {
        let input = matcher.ref_(broker).as_string();
        return !input.is_content_accessible();
    }
    false
}

impl JSNativeContextSpecialization {
    pub unsafe fn reduce_js_async_function_enter(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSAsyncFunctionEnter));
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !self.dependencies().depend_on_promise_hook_protector() {
            return Reducer::no_change();
        }
        // Create the promise for the async function.
        effect = self.graph().new_node_with_2_nodes(self.javascript().create_promise(), context, effect);
        let promise = effect;
        // Create the JSAsyncFunctionObject based on the BytecodeArray
        // extracted from the top-most frame in {frame_state}.
        let state_info = *frame_state_info_of(frame_state.op());
        let bytecode_array = state_info.bytecode_array().to_handle_checked();
        // DCHECK_EQ(state_info.shared_info() .to_handle_checked() ->internal_formal_parameter_count_without_receiver(),
        //     bytecode_array->parameter_count_without_receiver());
        let register_count =
            (bytecode_array.parameter_count_without_receiver() as i32).wrapping_add(bytecode_array.register_count());
        let fixed_array_map = self.broker().fixed_array_map();
        let ab = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        if !ab.can_allocate_array(register_count, fixed_array_map, AllocationType::Young) {
            return Reducer::no_change();
        }
        effect = self.graph().new_node_with_6_nodes(
            self.javascript().create_async_function_object(register_count),
            closure,
            receiver,
            promise,
            context,
            effect,
            control,
        );
        let value = effect;
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_async_function_reject(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSAsyncFunctionReject));
        let async_function_object = NodeProperties::get_value_input(node, 0);
        let reason = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !self.dependencies().depend_on_promise_hook_protector() {
            return Reducer::no_change();
        }
        // Load the promise from the {async_function_object}.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_async_function_object_promise())),
            async_function_object,
            effect,
            control,
        );
        let promise = effect;
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // JSRejectPromise operation (which yields undefined).
        let mut parameters: [Ptr<Node>; 1] = [promise];
        frame_state = create_stub_builtin_continuation_frame_state(
            self.jsgraph(),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            parameters.p().cast(),
            arraysize_2!(parameters),
            frame_state,
            ContinuationFrameStateMode::LAZY,
            Ptr::null(),
        )
        .to_node_ptr();
        // Disable the additional debug event for the rejection since a
        // debug event already happend for the exception that got us here.
        let debug_event = self.jsgraph().false_constant().to_node_ptr();
        effect = self.graph().new_node_with_7_nodes(
            self.javascript().reject_promise(),
            promise,
            reason,
            debug_event,
            context,
            frame_state,
            effect,
            control,
        );
        self.replace_with_value(node, promise, effect, control);
        AdvancedReducer::replace(promise)
    }

    pub unsafe fn reduce_js_async_function_resolve(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSAsyncFunctionResolve));
        let async_function_object = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !self.dependencies().depend_on_promise_hook_protector() {
            return Reducer::no_change();
        }
        // Load the promise from the {async_function_object}.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_async_function_object_promise())),
            async_function_object,
            effect,
            control,
        );
        let promise = effect;
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // JSResolvePromise operation (which yields undefined).
        let mut parameters: [Ptr<Node>; 1] = [promise];
        frame_state = create_stub_builtin_continuation_frame_state(
            self.jsgraph(),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            parameters.p().cast(),
            arraysize_2!(parameters),
            frame_state,
            ContinuationFrameStateMode::LAZY,
            Ptr::null(),
        )
        .to_node_ptr();
        effect = self.graph().new_node_with_6_nodes(
            self.javascript().resolve_promise(),
            promise,
            value,
            context,
            frame_state,
            effect,
            control,
        );
        self.replace_with_value(node, promise, effect, control);
        AdvancedReducer::replace(promise)
    }

    /// Returns true if {str} can safely be read:
    ///   - if we are on the main thread, then any string can safely be read
    ///   - in the background, we can only read some string shapes, except if we
    ///     created the string ourselves.
    /// {node} is the node from which we got {str}, but which is still taken as
    /// parameter to simplify the checks.
    pub unsafe fn string_can_safely_be_read(&self, node: Ptr<Node>, str_: Handle_2<String>) -> bool {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::HeapConstant)
                || matches!(node.opcode(), IrOpcodeValue::NumberConstant)
        );
        if self.broker().is_main_thread() {
            // All strings are safe to be read on the main thread.
            return true;
        }
        if matches!(node.opcode(), IrOpcodeValue::NumberConstant) {
            // If {node} is a number constant, then {str} is the stringification of this
            // number which we must have created ourselves.
            return true;
        }
        !is_string_with_non_accessible_content(self.broker(), node)
            || ne_hash_const_iterator(
                UnorderedSetEqualToString::find_mut(&self.created_strings, str_.p()),
                UnorderedSetEqualToString::end_mut(&self.created_strings),
            )
    }

    pub unsafe fn reduce_js_add(&self, node: Ptr<Node>) -> Reduction {
        // TODO(turbofan): This has to run together with the inlining and
        // native context specialization to be able to leverage the string
        // constant-folding for optimizing property access, but we should
        // nevertheless find a better home for this at some point.
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSAdd));
        let lhs = node.input_at(0);
        let rhs = node.input_at(1);
        let lhs_len = Self::get_max_string_length(self.broker(), lhs);
        let rhs_len = Self::get_max_string_length(self.broker(), rhs);
        if !lhs_len.to_bool() || !rhs_len.to_bool() {
            return Reducer::no_change();
        }
        // Fold if at least one of the parameters is a string constant and the
        // addition won't throw due to too long result.
        if (*lhs_len.deref_mut()).wrapping_add(*rhs_len.deref_mut()) <= String::MAX_LENGTH as usize
            && (is_string_constant(self.broker(), lhs) || is_string_constant(self.broker(), rhs))
        {
            // We need canonical handles for {left} and {right}, in order to be able to
            // search {created_strings} if needed.
            let left =
                self.broker().canonical_persistent_handle_handle::<_, Tagged<String>>(self.create_string_constant(lhs));
            let right =
                self.broker().canonical_persistent_handle_handle::<_, Tagged<String>>(self.create_string_constant(rhs));
            if !(self.string_can_safely_be_read(lhs, left) && self.string_can_safely_be_read(rhs, right)) {
                // One of {lhs} or {rhs} is not safe to be read in the background.

                if left.length().wrapping_add(right.length()) > ConsString::MIN_LENGTH {
                    // We can create a ConsString with {left} and {right}, without needing
                    // to read their content.
                    let concatenated = self
                        .broker()
                        .local_isolate_or_isolate()
                        .factory()
                        .new_cons_string_left_handle(left, right, AllocationType::Old)
                        .to_handle_checked();
                    let reduced = self.graph().new_node_2(self.common().heap_constant(Ptr::to(&mut Handle_2::<
                        HeapObject,
                    >::from_handle(
                        self.broker().canonical_persistent_handle_handle::<_, Tagged<String>>(concatenated),
                    ))));
                    self.replace_with_value(node, reduced, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(reduced);
                } else {
                    // Concatenating those strings would not produce a ConsString but rather
                    // a flat string (because the result is small). And, since the strings
                    // are not safe to be read in the background, this wouldn't be safe.
                    return Reducer::no_change();
                }
            }
            // ConcatenateStrings won't fail, since we already checked the resulting
            // string is not too long.
            let concatenated = concatenate_strings(left, right, self.broker()).to_handle_checked();
            UnorderedSetEqualToString::insert_copy(&self.created_strings, concatenated.p());
            let reduced = self.graph().new_node_2(self.common().heap_constant(Ptr::to(
                &mut Handle_2::<HeapObject>::from_handle(
                    self.broker().canonical_persistent_handle_handle::<_, Tagged<String>>(concatenated),
                ),
            )));
            self.replace_with_value(node, reduced, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(reduced);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_get_super_constructor(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSGetSuperConstructor));
        let constructor = NodeProperties::get_value_input(node, 0);
        // Check if the input is a known JSFunction.
        let m = HeapObjectMatcher::new(constructor);
        if !m.has_resolved_value() || !m.ref_(self.broker()).is_js_function() {
            return Reducer::no_change();
        }
        let function = m.ref_(self.broker()).as_js_function();
        let function_map = function.map(self.broker());
        let function_prototype = function_map.prototype(self.broker());
        // We can constant-fold the super constructor access if the
        // {function}s map is stable, i.e. we can use a code dependency
        // to guard against [[Prototype]] changes of {function}.
        if function_map.is_stable() {
            self.dependencies().depend_on_stable_map(function_map);
            let value = self.jsgraph().constant_no_hole_object_ref(function_prototype.base, self.broker());
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_find_non_default_constructor_or_construct(&self, node: Ptr<Node>) -> Reduction {
        let n = JSFindNonDefaultConstructorOrConstructNode::new(node);
        let this_function = n.this_function().to_node_ptr();
        let new_target = n.new_target().to_node_ptr();
        let mut effect = n.effect().to_node_ptr();
        let control = n.control();
        // If the JSFindNonDefaultConstructorOrConstruct operation is inside a try
        // catch, wiring up the graph is complex (reason: if
        // JSFindNonDefaultConstructorOrConstruct reduces to a constant which is
        // something else than a default base ctor, it cannot throw an exception, and
        // the try-catch structure has to be rewired). As this use case is rare, give
        // up optimizing it here.
        if NodeProperties::is_exceptional_call(node, Ptr::null()) {
            return Reducer::no_change();
        }
        // TODO(v8:13091): Don't produce incomplete stack traces when debug is active.
        // We already deopt when a breakpoint is set. But it would be even nicer to
        // avoid producting incomplete stack traces when when debug is active, even if
        // there are no breakpoints - then a user inspecting stack traces via Dev
        // Tools would always see the full stack trace.

        // Check if the input is a known JSFunction.
        let m = HeapObjectMatcher::new(this_function);
        if !m.has_resolved_value() || !m.ref_(self.broker()).is_js_function() {
            return Reducer::no_change();
        }
        let this_function_ref = m.ref_(self.broker()).as_js_function();
        let function_map = this_function_ref.map(self.broker());
        let mut current = function_map.prototype(self.broker());
        // The uppermost JSFunction on the class hierarchy (above it, there can be
        // other JSObjects, e.g., Proxies).
        let mut last_function = OptionalJSObjectRef::new();
        let mut return_value = Ptr::<Node>::null();
        let mut ctor_or_instance = Ptr::<Node>::null();
        // Walk the class inheritance tree until we find a ctor which is not a default
        // derived ctor.
        loop {
            if !current.is_js_function() {
                return Reducer::no_change();
            }
            let current_function = current.as_js_function();
            // If there are class fields, bail out. TODO(v8:13091): Handle them here.
            if current_function.shared(self.broker()).requires_instance_members_initializer() {
                return Reducer::no_change();
            }
            // If there are private methods, bail out. TODO(v8:13091): Handle them here.
            if current_function.context(self.broker()).scope_info(self.broker()).class_scope_has_private_brand() {
                return Reducer::no_change();
            }
            let kind = current_function.shared(self.broker()).kind();
            if !matches!(kind, FunctionKind::DefaultDerivedConstructor) {
                // The hierarchy walk will end here; this is the last change to bail out
                // before creating new nodes.
                if !self.dependencies().depend_on_array_iterator_protector() {
                    return Reducer::no_change();
                }
                last_function = OptionalJSObjectRef::from_ref_js_function_ref(current_function);
                if matches!(kind, FunctionKind::DefaultBaseConstructor) {
                    return_value = self.jsgraph().boolean_constant(true).to_node_ptr();
                    // Generate a builtin call for creating the instance.
                    let constructor =
                        self.jsgraph().constant_no_hole_object_ref(current_function.base.base.base.base, self.broker());
                    // In the current FrameState setup, the two outputs of this bytecode are
                    // poked at indices slot(index(reg_2)) (boolean_output) and
                    // slot(index(reg_2) + 1) (object_output). Now we're reducing this
                    // bytecode to a builtin call which only has one output (object_output).
                    // Change where in the FrameState the output is poked at.

                    // The current poke location points to the location for boolean_ouput.
                    // We move the poke location by -1, since the poke location decreases
                    // when the register index increases (see
                    // BytecodeGraphBuilder::Environment::bind_registers_to_projections).

                    // The location for boolean_output is already hard-wired to true (which
                    // is the correct value here) in
                    // BytecodeGraphBuilder::visit_find_non_default_constructor_or_construct.

                    let old_frame_state = n.frame_state();
                    let old_poke_offset = old_frame_state.frame_state_info().state_combine().get_offset_to_poke_at();
                    let new_frame_state = clone_frame_state(
                        self.jsgraph(),
                        old_frame_state,
                        OutputFrameStateCombine::poke_at(old_poke_offset.wrapping_sub(1)),
                    );
                    ctor_or_instance = self.graph().new_node_node_object_node(
                        self.jsgraph().javascript().create(),
                        constructor,
                        new_target,
                        n.context(),
                        new_frame_state,
                        effect,
                        control,
                    );
                    effect = ctor_or_instance;
                } else {
                    return_value = self.jsgraph().boolean_constant(false).to_node_ptr();
                    ctor_or_instance =
                        self.jsgraph().constant_no_hole_object_ref(current_function.base.base.base.base, self.broker());
                }
                break;
            }
            // Keep walking up the class tree.
            current = current_function.map(self.broker()).prototype(self.broker());
        }
        self.dependencies().depend_on_stable_prototype_chain(
            function_map,
            WhereToStart::StartAtReceiver,
            last_function,
        );
        // Update the uses of {node}.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            let user = edge.from();
            if NodeProperties::is_effect_edge(edge) {
                edge.update_to(effect);
            } else if NodeProperties::is_control_edge(edge) {
                edge.update_to(control.to_node_ptr());
            } else {
                rt::dcheck!(NodeProperties::is_value_edge(edge));
                match projection_index_of(user.op()) {
                    0 => {
                        self.replace_with_replacement(user, return_value);
                    }
                    1 => {
                        self.replace_with_replacement(user, ctor_or_instance);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            begin.inc();
        }
        node.kill();
        AdvancedReducer::replace(return_value)
    }

    pub unsafe fn reduce_js_instance_of(&self, node: Ptr<Node>) -> Reduction {
        let n = JSBinaryOpNode::new(node);
        let p = n.parameters();
        let object = n.left().to_node_ptr();
        let mut constructor = n.right().to_node_ptr();
        let context = n.context();
        let frame_state = n.frame_state();
        let mut effect = n.effect();
        let control = n.control();
        // Check if the right hand side is a known {receiver}, or
        // we have feedback from the InstanceOfIC.
        let m = HeapObjectMatcher::new(constructor);
        let receiver: OptionalJSObjectRef = if m.has_resolved_value() && m.ref_(self.broker()).is_js_object() {
            OptionalJSObjectRef::from_ref_js_object_ref(m.ref_(self.broker()).as_js_object())
        } else if p.feedback().is_valid() {
            let feedback = self.broker().get_feedback_for_instance_of(Ptr::to(&mut { *p.feedback() }));
            if feedback.is_insufficient() {
                return Reducer::no_change();
            }
            feedback.as_instance_of().value()
        } else {
            return Reducer::no_change();
        };
        if !receiver.has_value() {
            return Reducer::no_change();
        }
        let receiver_map = Ptr::to(&mut receiver.arrow()).arrow().map(self.broker());
        let name = self.broker().has_instance_symbol().base;
        rt::local!(
            PropertyAccessInfo,
            access_info =
                self.broker().get_property_access_info(receiver_map, name, AccessMode::Load, OptionalObjectRef::new())
        );
        // TODO(v8:11457) Support dictionary mode holders here.
        if access_info.is_invalid() || access_info.has_dictionary_holder() {
            return Reducer::no_change();
        }
        access_info.record_dependencies(self.dependencies());
        let access_builder = PropertyAccessBuilder::new(self.jsgraph(), self.broker());
        if access_info.is_not_found() {
            // If there's no @@hasInstance handler, the OrdinaryHasInstance operation
            // takes over, but that requires the constructor to be callable.
            if !receiver_map.is_callable() {
                return Reducer::no_change();
            }
            self.dependencies().depend_on_stable_prototype_chains(
                access_info.lookup_start_object_maps(),
                WhereToStart::StartAtPrototype,
                OptionalJSObjectRef::new(),
            );
            // Monomorphic property access.
            access_builder.build_check_maps(
                constructor,
                effect.p(),
                control,
                access_info.lookup_start_object_maps(),
                false,
            );
            // Lower to OrdinaryHasInstance(C, O).
            NodeProperties::replace_value_input(node, constructor, 0);
            NodeProperties::replace_value_input(node, object, 1);
            NodeProperties::replace_effect_input(node, effect.to_node_ptr(), 0);
            node.remove_input(JSBinaryOpNode::feedback_vector_index());
            NodeProperties::change_op(node, self.javascript().ordinary_has_instance());
            return Reducer::changed(node).followed_by(self.reduce_js_ordinary_has_instance(node));
        }
        if access_info.is_fast_data_constant() {
            let holder = access_info.holder();
            let found_on_proto = holder.has_value();
            let holder_ref: JSObjectRef = if found_on_proto { holder.value() } else { receiver.value() };
            if access_info.field_representation().is_double() {
                return Reducer::no_change();
            }
            let constant = holder_ref.get_own_fast_constant_data_property(
                self.broker(),
                access_info.field_representation(),
                access_info.field_index(),
                self.dependencies(),
            );
            if !constant.has_value()
                || !Ptr::to(&mut constant.arrow_object_ref()).arrow().is_heap_object()
                || !Ptr::to(&mut constant.arrow_object_ref()).arrow().as_heap_object().map(self.broker()).is_callable()
            {
                return Reducer::no_change();
            }
            if found_on_proto {
                self.dependencies().depend_on_stable_prototype_chains(
                    access_info.lookup_start_object_maps(),
                    WhereToStart::StartAtPrototype,
                    OptionalJSObjectRef::from_ref_js_object_ref(holder.value()),
                );
            }
            // Check that {constructor} is actually {receiver}.
            constructor =
                access_builder.build_check_value(constructor, effect.p(), control, receiver.deref().base.base.base);
            // Monomorphic property access.
            access_builder.build_check_maps(
                constructor,
                effect.p(),
                control,
                access_info.lookup_start_object_maps(),
                false,
            );
            // Create a nested frame state inside the current method's most-recent frame
            // state that will ensure that deopts that happen after this point will not
            // fallback to the last Checkpoint--which would completely re-execute the
            // instanceof logic--but rather create an activation of a version of the
            // ToBoolean stub that finishes the remaining work of instanceof and returns
            // to the caller without duplicating side-effects upon a lazy deopt.
            let continuation_frame_state = create_stub_builtin_continuation_frame_state(
                self.jsgraph(),
                builtin::ToBooleanLazyDeoptContinuation,
                context.to_node_ptr(),
                Ptr::null(),
                0,
                frame_state.to_node_ptr(),
                ContinuationFrameStateMode::LAZY,
                Ptr::null(),
            )
            .to_node_ptr();
            // Call the @@hasInstance handler.
            let target = self.jsgraph().constant_no_hole_object_ref(constant.deref_object_ref(), self.broker());
            let feedback = self.jsgraph().undefined_constant().to_node_ptr();
            // Value inputs plus context, frame state, effect, control.
            const { assert!(1 + JSCallOrConstructNode::EXTRA_INPUT_COUNT + 4 == 8) };
            node.ensure_input_count(self.graph().zone(), 8);
            node.replace_input(JSCallNode::target_index(), target);
            node.replace_input(JSCallNode::receiver_index(), constructor);
            node.replace_input(JSCallOrConstructNode::argument_index(0), object);
            node.replace_input(3, feedback);
            node.replace_input(4, context.to_node_ptr());
            node.replace_input(5, continuation_frame_state);
            node.replace_input(6, effect.to_node_ptr());
            node.replace_input(7, control.to_node_ptr());
            NodeProperties::change_op(
                node,
                self.javascript().call(
                    JSCallOrConstructNode::arity_for_argc(1) as usize,
                    Ptr::to(&mut CallFrequency::new()),
                    Ptr::to(&mut FeedbackSource::new()),
                    ConvertReceiverMode::NotNullOrUndefined,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
                ),
            );
            // Rewire the value uses of {node} to ToBoolean conversion of the result.
            let value = self.graph().new_node_with_node(self.simplified().to_boolean(), node);
            let range = node.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let edge = begin.deref();
                if NodeProperties::is_value_edge(edge) && edge.from() != value {
                    edge.update_to(value);
                    self.revisit(edge.from());
                }
                begin.inc();
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn infer_has_in_prototype_chain(
        &self,
        receiver: Ptr<Node>,
        effect: Effect,
        prototype: HeapObjectRef,
    ) -> JSNativeContextSpecializationInferHasInPrototypeChainResult {
        let mut receiver_maps = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::infer_maps_unsafe(self.broker(), receiver, effect, receiver_maps.p());
        if matches!(result, InferMapsResult::NoMaps) {
            return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
        }
        let receiver_map_refs = ZoneVector::<MapRef>::new(self.zone());
        // Try to determine either that all of the {receiver_maps} have the given
        // {prototype} in their chain, or that none do. If we can't tell, return
        // MayBeInPrototypeChain.
        let mut all = true;
        let mut none = true;
        let begin = receiver_maps.begin();
        let end = receiver_maps.end();
        while begin.ne(end) {
            let mut map = begin.deref();
            receiver_map_refs.push_back_copy(map.p());
            if matches!(result, InferMapsResult::UnreliableMaps) && !map.is_stable() {
                return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
            }
            loop {
                if is_special_receiver_instance_type(map.instance_type()) {
                    return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
                }
                if !map.is_js_object_map() {
                    all = false;
                    break;
                }
                let map_prototype = map.prototype(self.broker());
                if map_prototype.equals(prototype.base) {
                    none = false;
                    break;
                }
                map = map_prototype.map(self.broker());
                // TODO(v8:11457) Support dictionary mode protoypes here.
                if !map.is_stable() || map.is_dictionary_map() {
                    return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
                }
                if matches!(map.oddball_type(self.broker()), OddballType::Null) {
                    all = false;
                    break;
                }
            }
            begin.inc();
        }
        rt::dcheck!(!all || !none);
        if !all && !none {
            return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
        }
        let mut last_prototype = OptionalJSObjectRef::new();
        if all {
            // We don't need to protect the full chain if we found the prototype, we
            // can stop at {prototype}.  In fact we could stop at the one before
            // {prototype} but since we're dealing with multiple receiver maps this
            // might be a different object each time, so it's much simpler to include
            // {prototype}. That does, however, mean that we must check {prototype}'s
            // map stability.
            if !prototype.is_js_object() || !prototype.map(self.broker()).is_stable() {
                return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
            }
            last_prototype = OptionalJSObjectRef::from_ref_js_object_ref(prototype.as_js_object());
        }
        let start: WhereToStart = if matches!(result, InferMapsResult::UnreliableMaps) {
            WhereToStart::StartAtReceiver
        } else {
            WhereToStart::StartAtPrototype
        };
        self.dependencies().depend_on_stable_prototype_chains(receiver_map_refs.p(), start, last_prototype);
        rt::dcheck!(all == !none);
        if all {
            JSNativeContextSpecializationInferHasInPrototypeChainResult::IsInPrototypeChain
        } else {
            JSNativeContextSpecializationInferHasInPrototypeChainResult::IsNotInPrototypeChain
        }
    }

    pub unsafe fn reduce_js_has_in_prototype_chain(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSHasInPrototypeChain));
        let value = NodeProperties::get_value_input(node, 0);
        let prototype = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        // Check if we can constant-fold the prototype chain walk
        // for the given {value} and the {prototype}.
        let m = HeapObjectMatcher::new(prototype);
        if m.has_resolved_value() {
            let result = self.infer_has_in_prototype_chain(value, effect, m.ref_(self.broker()));
            if !matches!(result, JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain) {
                let result_in_chain = self
                    .jsgraph()
                    .boolean_constant(matches!(
                        result,
                        JSNativeContextSpecializationInferHasInPrototypeChainResult::IsInPrototypeChain
                    ))
                    .to_node_ptr();
                self.replace_with_value(node, result_in_chain, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(result_in_chain);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_ordinary_has_instance(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSOrdinaryHasInstance));
        let constructor = NodeProperties::get_value_input(node, 0);
        let object = NodeProperties::get_value_input(node, 1);
        // Check if the {constructor} is known at compile time.
        let m = HeapObjectMatcher::new(constructor);
        if !m.has_resolved_value() {
            return Reducer::no_change();
        }
        if m.ref_(self.broker()).is_js_bound_function() {
            // OrdinaryHasInstance on bound functions turns into a recursive invocation
            // of the instanceof operator again.
            let function = m.ref_(self.broker()).as_js_bound_function();
            let feedback = self.jsgraph().undefined_constant().to_node_ptr();
            NodeProperties::replace_value_input(node, object, JSBinaryOpNode::left_index());
            NodeProperties::replace_value_input(
                node,
                self.jsgraph().constant_no_hole_object_ref(
                    function.bound_target_function(self.broker()).base.base,
                    self.broker(),
                ),
                JSBinaryOpNode::right_index(),
            );
            node.insert_input(self.zone(), JSBinaryOpNode::feedback_vector_index(), feedback);
            NodeProperties::change_op(node, self.javascript().instance_of(Ptr::to(&mut FeedbackSource::new())));
            return Reducer::changed(node).followed_by(self.reduce_js_instance_of(node));
        }
        if m.ref_(self.broker()).is_js_function_with_prototype() {
            // Optimize if we currently know the "prototype" property.

            let function = m.ref_(self.broker()).as_js_function();
            if !function.has_instance_prototype(self.broker())
                || function.prototype_requires_runtime_lookup(self.broker())
            {
                return Reducer::no_change();
            }
            let prototype = self.dependencies().depend_on_prototype_property(function);
            let prototype_constant = self.jsgraph().constant_no_hole_object_ref(prototype.base, self.broker());
            // Lower the {node} to JSHasInPrototypeChain.
            NodeProperties::replace_value_input(node, object, 0);
            NodeProperties::replace_value_input(node, prototype_constant, 1);
            NodeProperties::change_op(node, self.javascript().has_in_prototype_chain());
            return Reducer::changed(node).followed_by(self.reduce_js_has_in_prototype_chain(node));
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-promise-resolve
    pub unsafe fn reduce_js_promise_resolve(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSPromiseResolve));
        let constructor = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        // Check if the {constructor} is the %Promise% function.
        let m = HeapObjectMatcher::new(constructor);
        if !m.has_resolved_value()
            || !m.ref_(self.broker()).equals(self.native_context().promise_function(self.broker()).base.base.base.base)
        {
            return Reducer::no_change();
        }
        // Only optimize if {value} cannot be a JSPromise.
        rt::object!(inference = MapInference::construct(self.broker(), value, effect));
        if !inference.have_maps() || inference.any_of_instance_types_are(instance_types::JS_PROMISE_TYPE) {
            return Reducer::no_change();
        }
        if !self.dependencies().depend_on_promise_hook_protector() {
            return Reducer::no_change();
        }
        // Create a %Promise% instance and resolve it with {value}.
        let promise = effect.assign(self.graph().new_node_effect_node_operator(
            self.javascript().create_promise(),
            context,
            effect,
        ));
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // resolve_promise operation (which yields undefined).
        let mut parameters: [Ptr<Node>; 1] = [promise];
        frame_state = create_stub_builtin_continuation_frame_state(
            self.jsgraph(),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            parameters.p().cast(),
            arraysize_2!(parameters),
            frame_state.to_node_ptr(),
            ContinuationFrameStateMode::LAZY,
            Ptr::null(),
        );
        effect.assign(self.graph().new_node_node_node_frame_state(
            self.javascript().resolve_promise(),
            promise,
            value,
            context,
            frame_state,
            effect,
            control,
        ));
        self.replace_with_value(node, promise, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(promise)
    }

    /// https://tc39.es/ecma262/#sec-promise-resolve-functions
    pub unsafe fn reduce_js_resolve_promise(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSResolvePromise));
        let promise = NodeProperties::get_value_input(node, 0);
        let resolution = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        // Check if we know something about the {resolution}.
        rt::object!(inference = MapInference::construct(self.broker(), resolution, effect));
        if !inference.have_maps() {
            return Reducer::no_change();
        }
        let resolution_maps = inference.get_maps();
        // Compute property access info for "then" on {resolution}.
        let access_infos = ZoneVector::<PropertyAccessInfo>::new(self.graph().zone());
        rt::local!(access_info_factory = AccessInfoFactory::construct(self.broker(), self.graph().zone()));
        let begin = resolution_maps.begin();
        let end = resolution_maps.end();
        while begin.ne(end) {
            {
                let map = begin.deref();
                // Reducing to FulfillPromise skips the SameValue(resolution, promise)
                // self-resolution cycle check, which precedes the "then" lookup in the
                // spec. That is only sound because a promise resolution would carry a
                // "then" property; a JSPromise whose prototype chain was mutated to drop
                // "then" breaks that reasoning, so refuse promise values explicitly.
                // Instance types are immutable per object, so this needs no stability
                // dependency.
                if map.is_js_promise_map() {
                    return inference.no_change();
                }
                rt::local!(t, PropertyAccessInfo);
                access_infos.push_back_property_access_info({
                    self.broker().get_property_access_info(
                        t,
                        map,
                        self.broker().then_string().base.base,
                        AccessMode::Load,
                        OptionalObjectRef::new(),
                    );
                    t
                });
            }
            begin.inc();
        }
        rt::local!(access_info, PropertyAccessInfo);
        {
            rt::local!(t, ZoneVector<PropertyAccessInfo>);
            access_info_factory.finalize_property_access_infos_as_one(
                access_info,
                {
                    t.construct_copy(access_infos.p());
                    t
                },
                AccessMode::Load,
            );
        }
        // TODO(v8:11457) Support dictionary mode prototypes here.
        if access_info.is_invalid() || access_info.has_dictionary_holder() {
            return inference.no_change();
        }
        // Only optimize when {resolution} definitely doesn't have a "then" property.
        if !access_info.is_not_found() {
            return inference.no_change();
        }
        if !inference.rely_on_maps_via_stability(self.dependencies()) {
            return inference.no_change();
        }
        self.dependencies().depend_on_stable_prototype_chains(
            access_info.lookup_start_object_maps(),
            WhereToStart::StartAtPrototype,
            OptionalJSObjectRef::new(),
        );
        // Simply fulfill the {promise} with the {resolution}.
        let value = effect.assign(self.graph().new_node_node_node_effect_2(
            self.javascript().fulfill_promise(),
            promise,
            resolution,
            context,
            effect,
            control,
        ));
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn for_property_cell_value(
    representation: MachineRepresentation,
    type_: Type,
    map: OptionalMapRef,
    name: NameRef,
) -> FieldAccess {
    let mut kind = WriteBarrierKind::FullWriteBarrier;
    if matches!(representation, MachineRepresentation::TaggedSigned) {
        kind = WriteBarrierKind::NoWriteBarrier;
    } else if matches!(representation, MachineRepresentation::TaggedPointer) {
        kind = WriteBarrierKind::PointerWriteBarrier;
    }
    let r = MachineType::TypeForRepresentation(representation, true);
    rt::local!(
        access = FieldAccess::construct(
            BaseTaggedness::TaggedBase,
            offset_of!(PropertyCell, value) as i32,
            MaybeHandle::from_handle(name.object()),
            map,
            type_,
            r,
            kind,
            c"PropertyCellValue".p(),
            ConstFieldInfo::none(),
            false,
            EXTERNAL_POINTER_NULL_TAG,
            TRUSTED_POINTER_NULL_TAG,
            false,
            false,
            SharedFlag::new(false)
        )
    );
    *access
}

impl JSNativeContextSpecialization {
    /// TODO(neis): Try to merge this with reduce_named_access by introducing a new
    /// PropertyAccessInfo kind for global accesses and using the existing mechanism
    /// for building loads/stores.
    /// Note: The "receiver" parameter is only used for DCHECKS, but that's on
    /// purpose. This way we can assert the super property access cases won't hit the
    /// code which hasn't been modified to support super property access.
    pub unsafe fn reduce_global_access(
        &self,
        node: Ptr<Node>,
        lookup_start_object: Ptr<Node>,
        receiver: Ptr<Node>,
        mut value: Ptr<Node>,
        name: NameRef,
        access_mode: AccessMode,
        key: Ptr<Node>,
        property_cell: PropertyCellRef,
        mut effect: Ptr<Node>,
    ) -> Reduction {
        if !property_cell.cache(self.broker()) {
            if self.broker().tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker().trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 55>(
                                shl::<_, 3>(
                                    shl_property_cell_ref(
                                        shl::<_, 17>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"usable data for \0")),
                                        ),
                                        property_cell,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/js-native-context-specialization.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        1018,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Reducer::no_change();
        }
        let property_cell_value = property_cell.value(self.broker());
        if property_cell_value.is_property_cell_hole() {
            // The property cell is no longer valid.
            return Reducer::no_change();
        }
        let property_details = property_cell.property_details();
        let property_cell_type = property_details.cell_type();
        rt::dcheck!(matches!(property_details.kind(), PropertyKind::Data));
        let mut control = Control::new(NodeProperties::get_control_input(node, 0));
        if effect.is_null() {
            effect = NodeProperties::get_effect_input(node, 0);
        }
        // We have additional constraints for stores.
        if matches!(access_mode, AccessMode::Store) {
            rt::dcheck!(receiver == lookup_start_object);
            if property_details.is_read_only() {
                // Don't even bother trying to lower stores to read-only data properties.
                // TODO(neis): We could generate code that checks if the new value equals
                // the old one and then does nothing or deopts, respectively.
                return Reducer::no_change();
            } else if matches!(property_cell_type, PropertyCellType::Undefined) {
                return Reducer::no_change();
            } else if matches!(property_cell_type, PropertyCellType::ConstantType) {
                // We rely on stability further below.
                if property_cell_value.is_heap_object()
                    && !property_cell_value.as_heap_object().map(self.broker()).is_stable()
                {
                    return Reducer::no_change();
                }
            }
        } else if matches!(access_mode, AccessMode::Has) {
            rt::dcheck!(receiver == lookup_start_object);
            // has checks cannot follow the fast-path used by loads when these
            // conditions hold.
            if (property_details.is_configurable() || !property_details.is_read_only())
                && !matches!(property_details.cell_type(), PropertyCellType::Constant)
                && !matches!(property_details.cell_type(), PropertyCellType::Undefined)
            {
                return Reducer::no_change();
            }
        }
        // Ensure that {key} matches the specified {name} (if {key} is given).
        if !key.is_null() {
            effect = self.build_check_equals_name(name, key, effect, control.p());
        }
        // If we have a {lookup_start_object} to validate, we do so by checking that
        // its map is the (target) global proxy's map. This guarantees that in fact
        // the lookup start object is the global proxy.
        // Note: we rely on the map constant below being the same as what is used in
        // NativeContextRef::global_is_detached().
        if !lookup_start_object.is_null() {
            effect = self.graph().new_node_node_control_node(
                self.simplified().check_maps(
                    CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(
                        self.native_context().global_proxy_object(self.broker()).map(self.broker()),
                    ),
                    Ptr::to(&mut FeedbackSource::new()),
                ),
                lookup_start_object,
                effect,
                control,
            );
        }
        if matches!(access_mode, AccessMode::Load | AccessMode::Has) {
            // Load from non-configurable, read-only data property on the global
            // object can be constant-folded, even without deoptimization support.
            if !property_details.is_configurable() && property_details.is_read_only() {
                value = if matches!(access_mode, AccessMode::Has) {
                    self.jsgraph().true_constant().to_node_ptr()
                } else {
                    self.jsgraph().constant_no_hole_object_ref(property_cell_value, self.broker())
                };
            } else {
                // Record a code dependency on the cell if we can benefit from the
                // additional feedback, or the global property is configurable (i.e.
                // can be deleted or reconfigured to an accessor property).
                if !matches!(property_details.cell_type(), PropertyCellType::Mutable)
                    || property_details.is_configurable()
                {
                    self.dependencies().depend_on_global_property(property_cell);
                }
                // Load from constant/undefined global property can be constant-folded.
                if matches!(property_details.cell_type(), PropertyCellType::Constant)
                    || matches!(property_details.cell_type(), PropertyCellType::Undefined)
                {
                    value = if matches!(access_mode, AccessMode::Has) {
                        self.jsgraph().true_constant().to_node_ptr()
                    } else {
                        self.jsgraph().constant_no_hole_object_ref(property_cell_value, self.broker())
                    };
                    rt::dcheck!(!property_cell_value.is_heap_object() || !property_cell_value.is_property_cell_hole());
                } else {
                    rt::dcheck!(!matches!(access_mode, AccessMode::Has));
                    // Load from constant type cell can benefit from type feedback.
                    let mut map = OptionalMapRef::new();
                    let mut property_cell_value_type = Type::non_internal();
                    let mut representation = MachineRepresentation::Tagged;
                    if matches!(property_details.cell_type(), PropertyCellType::ConstantType) {
                        // Compute proper type based on the current value in the cell.
                        if property_cell_value.is_smi() {
                            property_cell_value_type = Type::signed_small();
                            representation = MachineRepresentation::TaggedSigned;
                        } else if property_cell_value.is_heap_number() {
                            property_cell_value_type = Type::number();
                            representation = MachineRepresentation::TaggedPointer;
                        } else {
                            let property_cell_value_map = property_cell_value.as_heap_object().map(self.broker());
                            property_cell_value_type = Type::for_(property_cell_value_map, self.broker());
                            representation = MachineRepresentation::TaggedPointer;
                            // We can only use the property cell value map for map check
                            // elimination if it's stable, i.e. the HeapObject wasn't
                            // mutated without the cell state being updated.
                            if property_cell_value_map.is_stable() {
                                self.dependencies().depend_on_stable_map(property_cell_value_map);
                                map = OptionalMapRef::from_ref_map_ref(property_cell_value_map);
                            }
                        }
                    }
                    effect = self.graph().new_node_node_control_node(
                        self.simplified().load_field(Ptr::to(&mut for_property_cell_value(
                            representation,
                            property_cell_value_type,
                            map,
                            name,
                        ))),
                        self.jsgraph().constant_no_hole_object_ref(property_cell.base.base, self.broker()),
                        effect,
                        control,
                    );
                    value = effect;
                }
            }
        } else if matches!(access_mode, AccessMode::Store) {
            rt::dcheck!(receiver == lookup_start_object);
            rt::dcheck!(!property_details.is_read_only());
            match property_details.cell_type() {
                PropertyCellType::Constant => {
                    // Record a code dependency on the cell, and just deoptimize if the new
                    // value doesn't match the previous value stored inside the cell.
                    self.dependencies().depend_on_global_property(property_cell);
                    let check = self.graph().new_node_with_2_nodes(
                        self.simplified().reference_equal(),
                        value,
                        self.jsgraph().constant_no_hole_object_ref(property_cell_value, self.broker()),
                    );
                    effect = self.graph().new_node_node_control_node(
                        self.simplified()
                            .check_if(DeoptimizeReason::ValueMismatch, Ptr::to(&mut FeedbackSource::new())),
                        check,
                        effect,
                        control,
                    );
                }
                PropertyCellType::ConstantType => {
                    // Record a code dependency on the cell, and just deoptimize if the new
                    // value's type doesn't match the type of the previous value in the
                    // cell.
                    self.dependencies().depend_on_global_property(property_cell);
                    let property_cell_value_type: Type;
                    let representation: MachineRepresentation;
                    if property_cell_value.is_heap_object() {
                        let property_cell_value_map = property_cell_value.as_heap_object().map(self.broker());
                        self.dependencies().depend_on_stable_map(property_cell_value_map);
                        // Check that the {value} is a HeapObject.
                        effect = self.graph().new_node_node_control_node(
                            self.simplified().check_heap_object(),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        // Check {value} map against the {property_cell_value} map.
                        effect = self.graph().new_node_node_control_node(
                            self.simplified().check_maps(
                                CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                                ZoneCompactSet::<MapRef>::with_handle(property_cell_value_map),
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            value,
                            effect,
                            control,
                        );
                        property_cell_value_type = Type::other_internal();
                        representation = MachineRepresentation::TaggedPointer;
                    } else {
                        // Check that the {value} is a Smi.
                        effect = self.graph().new_node_node_control_node(
                            self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        property_cell_value_type = Type::signed_small();
                        representation = MachineRepresentation::TaggedSigned;
                    }
                    effect = self.graph().new_node_node_node_control(
                        self.simplified().store_field(
                            Ptr::to(&mut for_property_cell_value(
                                representation,
                                property_cell_value_type,
                                OptionalMapRef::new(),
                                name,
                            )),
                            true,
                        ),
                        self.jsgraph().constant_no_hole_object_ref(property_cell.base.base, self.broker()),
                        value,
                        effect,
                        control,
                    );
                }
                PropertyCellType::Mutable => {
                    // Record a code dependency on the cell, and just deoptimize if the
                    // property ever becomes read-only.
                    self.dependencies().depend_on_global_property(property_cell);
                    effect = self.graph().new_node_node_node_control(
                        self.simplified().store_field(
                            Ptr::to(&mut for_property_cell_value(
                                MachineRepresentation::Tagged,
                                Type::non_internal(),
                                OptionalMapRef::new(),
                                name,
                            )),
                            true,
                        ),
                        self.jsgraph().constant_no_hole_object_ref(property_cell.base.base, self.broker()),
                        value,
                        effect,
                        control,
                    );
                }
                PropertyCellType::Undefined | PropertyCellType::InTransition => {
                    unreachable!();
                }
            }
        } else {
            return Reducer::no_change();
        }
        self.replace_with_value(node, value, effect, control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_load_global(&self, node: Ptr<Node>) -> Reduction {
        let n = JSLoadGlobalNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        let processed = self.broker().get_feedback_for_global_access(Ptr::to(&mut { *p.feedback() }));
        if processed.is_insufficient() {
            return Reducer::no_change();
        }
        let feedback = processed.as_global_access();
        if feedback.is_script_context_slot() {
            let effect = n.effect();
            let control = n.control();
            let script_context_ref = feedback.script_context();
            let script_context =
                self.jsgraph().constant_no_hole_object_ref(script_context_ref.base.base, self.broker());
            let value: Ptr<Node> =
                if script_context_ref.scope_info(self.broker()).has_context_cells() && !feedback.immutable() {
                    // We collect feedback only for mutable context slots.
                    effect.assign(control.assign(self.graph().new_node_effect_node_control(
                        self.javascript().load_context(0, feedback.slot_index() as usize),
                        script_context,
                        effect,
                        control,
                    )))
                } else {
                    effect.assign(self.graph().new_node_effect_node_control(
                        self.javascript().load_context_no_cell(0, feedback.slot_index() as usize, feedback.immutable()),
                        script_context,
                        effect,
                        control,
                    ))
                };
            self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
            AdvancedReducer::replace(value)
        } else if feedback.is_property_cell() {
            self.reduce_global_access(
                node,
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                p.name(),
                AccessMode::Load,
                Ptr::null(),
                feedback.property_cell(),
                Ptr::null(),
            )
        } else {
            Reducer::no_change()
        }
    }

    pub unsafe fn reduce_js_store_global(&self, node: Ptr<Node>) -> Reduction {
        let n = JSStoreGlobalNode::new(node);
        let p = n.parameters();
        let value = n.value().to_node_ptr();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        let processed = self.broker().get_feedback_for_global_access(Ptr::to(&mut { *p.feedback() }));
        if processed.is_insufficient() {
            return Reducer::no_change();
        }
        let feedback = processed.as_global_access();
        if feedback.is_script_context_slot() {
            if feedback.immutable() {
                return Reducer::no_change();
            }
            let mut effect = n.effect().to_node_ptr();
            let mut control = n.control().to_node_ptr();
            let frame_state = n.frame_state().to_node_ptr();
            let script_context_ref = feedback.script_context();
            let script_context =
                self.jsgraph().constant_no_hole_object_ref(script_context_ref.base.base, self.broker());
            if script_context_ref.scope_info(self.broker()).has_context_cells() {
                control = self.graph().new_node_with_5_nodes(
                    self.javascript().store_context(0, feedback.slot_index() as usize),
                    value,
                    script_context,
                    frame_state,
                    effect,
                    control,
                );
                effect = control;
            } else {
                effect = self.graph().new_node_with_4_nodes(
                    self.javascript().store_context_no_cell(0, feedback.slot_index() as usize),
                    value,
                    script_context,
                    effect,
                    control,
                );
            }
            self.replace_with_value(node, value, effect, control);
            AdvancedReducer::replace(value)
        } else if feedback.is_property_cell() {
            self.reduce_global_access(
                node,
                Ptr::null(),
                Ptr::null(),
                value,
                p.name(),
                AccessMode::Store,
                Ptr::null(),
                feedback.property_cell(),
                Ptr::null(),
            )
        } else {
            Reducer::no_change()
        }
    }

    pub unsafe fn reduce_mega_dom_property_access(
        &self,
        node: Ptr<Node>,
        mut value: Ptr<Node>,
        feedback: Ptr<MegaDOMPropertyAccessFeedback>,
        source: Ptr<FeedbackSource>,
    ) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadNamed)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadProperty)
        );
        // TODO(mslekova): Add support and tests for JSLoadNamedFromSuper.
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let lookup_start_object = NodeProperties::get_value_input(node, 0);
        if !self.dependencies().depend_on_mega_dom_protector() {
            return Reducer::no_change();
        }
        let function_template_info = feedback.info();
        // TODO(mslekova): This could be a new InstanceTypeCheck operator
        // that gets lowered later on (e.g. during generic lowering).
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            lookup_start_object,
            effect,
            control,
        );
        let receiver_map = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_instance_type())),
            receiver_map,
            effect,
            control,
        );
        let receiver_instance_type = effect;
        if function_template_info.is_signature_undefined(self.broker()) {
            // Signature is undefined, enough to check if the receiver is a JSApiObject.
            let check = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                receiver_instance_type,
                self.jsgraph().constant_no_hole(instance_types::JS_API_OBJECT_TYPE as f64),
            );
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_if(DeoptimizeReason::WrongInstanceType, Ptr::to(&mut FeedbackSource::new())),
                check,
                effect,
                control,
            );
        } else {
            // Calling out to builtin to do signature check.
            let callable = Builtins::CallableFor(self.isolate(), builtin::CallFunctionTemplate_CheckCompatibleReceiver);
            // implicit receiver
            let stack_arg_count = callable.descriptor().get_stack_parameter_count().wrapping_add(1);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                stack_arg_count,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            let mut inputs: [Ptr<Node>; 8] = [
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())),
                self.jsgraph().constant_no_hole_object_ref(function_template_info.base.base, self.broker()),
                self.jsgraph().int32_constant(stack_arg_count),
                lookup_start_object,
                self.jsgraph().constant_no_hole_object_ref(self.native_context().base.base.base, self.broker()),
                frame_state,
                effect,
                control,
            ];
            control = self.graph().new_node_with_input_count(
                self.common().call(call_descriptor),
                8,
                inputs.p().cast(),
                false,
            );
            effect = control;
            value = effect;
            return AdvancedReducer::replace(value);
        }
        // value
        value = self.inline_api_call(
            lookup_start_object,
            frame_state,
            Ptr::null(),
            effect.p(),
            control.p(),
            function_template_info,
            source,
        );
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_named_access(
        &self,
        node: Ptr<Node>,
        mut value: Ptr<Node>,
        feedback: Ptr<NamedAccessFeedback>,
        access_mode: AccessMode,
        source: Ptr<FeedbackSource>,
        key: Ptr<Node>,
    ) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadNamed)
                || matches!(node.opcode(), IrOpcodeValue::JSSetNamedProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSSetKeyedProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineNamedOwnProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral)
                || matches!(node.opcode(), IrOpcodeValue::JSHasProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadNamedFromSuper)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineKeyedOwnProperty)
        );
        let context = NodeProperties::get_context_input(node);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let mut control = Control::new(NodeProperties::get_control_input(node, 0));
        // receiver = the object we pass to the accessor (if any) as the "this" value.
        let mut receiver = NodeProperties::get_value_input(node, 0);
        // lookup_start_object = the object where we start looking for the property.
        let mut lookup_start_object: Ptr<Node> = if matches!(node.opcode(), IrOpcodeValue::JSLoadNamedFromSuper) {
            // DCHECK(v8_flags.super_ic);
            let n = JSLoadNamedFromSuperNode::new(node);
            // Lookup start object is the __proto__ of the home object.
            effect.assign(self.build_load_prototype_from_object(
                n.home_object().to_node_ptr(),
                effect.to_node_ptr(),
                control.to_node_ptr(),
            ))
        } else {
            receiver
        };
        // Either infer maps from the graph or use the feedback.
        let mut inferred_maps = ZoneVector::<MapRef>::new(self.zone());
        if !self.infer_maps(lookup_start_object, effect, inferred_maps.p()) {
            let range = feedback.maps();
            for map in rt::values(range.begin(), range.end()) {
                inferred_maps.push_back_copy(map.p());
            }
        }
        self.remove_impossible_maps(lookup_start_object, inferred_maps.p());
        // Check if we have an access o.x or o.x=v where o is the target native
        // contexts' global proxy, and turn that into a direct access to the
        // corresponding global object instead.
        if inferred_maps.size() == 1 {
            let lookup_start_object_map = *inferred_maps.index_mut(0);
            if lookup_start_object_map
                .equals(self.native_context().global_proxy_object(self.broker()).map(self.broker()).base.base)
            {
                if !self.native_context().global_is_detached(self.broker()) {
                    let cell = self.native_context().global_object(self.broker()).get_property_cell(
                        self.broker(),
                        feedback.name(),
                        access_mode,
                    );
                    if !cell.has_value() {
                        return Reducer::no_change();
                    }
                    // Note: The map check generated by ReduceGlobalAccesses ensures that we
                    // will deopt when/if global_is_detached becomes true.
                    return self.reduce_global_access(
                        node,
                        lookup_start_object,
                        receiver,
                        value,
                        feedback.name(),
                        access_mode,
                        key,
                        cell.deref(),
                        effect.to_node_ptr(),
                    );
                }
            }
        }
        let mut access_infos = ZoneVector::<PropertyAccessInfo>::new(self.zone());
        {
            let access_infos_for_feedback = ZoneVector::<PropertyAccessInfo>::new(self.zone());
            for map in rt::values(inferred_maps.begin_mut(), inferred_maps.end_mut()) {
                if map.is_deprecated() {
                    continue;
                }
                let mut handler = OptionalObjectRef::new();
                let range = zip_map_ref(feedback.maps(), feedback.handlers());
                let begin = range.begin();
                let end = range.end();
                while begin.ne(end.p()) {
                    let (m, h) = begin.deref().parts();
                    if m.equals(map.base.base) {
                        handler = *h;
                        break;
                    }
                    begin.inc();
                }
                rt::local!(
                    PropertyAccessInfo,
                    access_info = self.broker().get_property_access_info(map, feedback.name(), access_mode, handler)
                );
                access_infos_for_feedback.push_back_copy_property_access_info(access_info);
            }
            rt::local!(access_info_factory = AccessInfoFactory::construct(self.broker(), self.graph().zone()));
            if {
                rt::local!(t, ZoneVector<PropertyAccessInfo>);
                !access_info_factory.finalize_property_access_infos(
                    {
                        t.construct_copy(access_infos_for_feedback.p());
                        t
                    },
                    access_mode,
                    access_infos.p(),
                )
            } {
                return Reducer::no_change();
            }
        }
        // Ensure that {key} matches the specified name (if {key} is given).
        if !key.is_null() {
            effect.assign(self.build_check_equals_name(feedback.name(), key, effect.to_node_ptr(), control.p()));
        }
        // Collect call nodes to rewire exception edges.
        let mut if_exception_nodes = NodeVector::new(self.zone());
        let mut if_exceptions: Ptr<NodeVector> = Ptr::null();
        let mut if_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, if_exception.p()) {
            if_exceptions = if_exception_nodes.p();
        }
        let access_builder = PropertyAccessBuilder::new(self.jsgraph(), self.broker());
        // Check for the monomorphic cases.
        if access_infos.size() == 1 {
            let access_info = access_infos.front_mut();
            if receiver != lookup_start_object {
                // Super property access. lookup_start_object is a JSReceiver or
                // null. It can't be a number, a string etc. So trying to build the
                // checks in the "else if" branch doesn't make sense.

                access_builder.build_check_maps(
                    lookup_start_object,
                    effect.p(),
                    control,
                    access_info.lookup_start_object_maps(),
                    feedback.has_deprecated_map_without_migration_target(),
                );
                if has_only_string_wrapper_maps(self.broker(), access_info.lookup_start_object_maps()) {
                    // In order to be able to use string_wrapper_length, we need a type_guard
                    // when all input maps are string_wrapper maps.
                    lookup_start_object = effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::string_wrapper()),
                        lookup_start_object,
                        effect,
                        control,
                    ));
                } else if has_only_non_resizable_typed_array_maps(self.broker(), access_info.lookup_start_object_maps())
                {
                    // In order to be able to use typed_array_length, we need a type_guard
                    // when all input maps are TypedArray maps. We need this only when
                    // all maps are non-RAB/GSAB maps, since typed_array_length only handles
                    // non-RAB/GSAB maps.
                    lookup_start_object = effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::typed_array()),
                        lookup_start_object,
                        effect,
                        control,
                    ));
                }
            } else if !access_builder.try_build_string_check(
                self.broker(),
                access_info.lookup_start_object_maps(),
                receiver.p(),
                effect.p(),
                control,
            ) && !access_builder.try_build_number_check(
                self.broker(),
                access_info.lookup_start_object_maps(),
                receiver.p(),
                effect.p(),
                control,
            ) {
                // Try to build string check or number check if possible. Otherwise build
                // a map check.

                // try_build_string_check and try_build_number_check don't update the receiver
                // if they fail.
                rt::dcheck!(receiver == lookup_start_object);
                if has_number_maps(self.broker(), access_info.lookup_start_object_maps()) {
                    // We need to also let Smi {receiver}s through in this case, so
                    // we construct a diamond, guarded by the Sminess of the {receiver}
                    // and if {receiver} is not a Smi just emit a sequence of map checks.
                    let check = self.graph().new_node_with_node(self.simplified().object_is_smi(), receiver);
                    let branch = self.graph().new_node_control_node(
                        self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                        check,
                        control,
                    );
                    let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                    let etrue = effect.to_node_ptr();
                    let if_false = Control::new(self.graph().new_node_with_node(self.common().if_false(), branch));
                    let mut efalse = effect;
                    access_builder.build_check_maps(
                        receiver,
                        efalse.p(),
                        if_false,
                        access_info.lookup_start_object_maps(),
                        feedback.has_deprecated_map_without_migration_target(),
                    );
                    control.assign(self.graph().new_node_control_node(self.common().merge(2), if_true, if_false));
                    effect.assign(self.graph().new_node_effect_node_control(
                        self.common().effect_phi(2),
                        etrue,
                        efalse,
                        control,
                    ));
                } else {
                    access_builder.build_check_maps(
                        receiver,
                        effect.p(),
                        control,
                        access_info.lookup_start_object_maps(),
                        feedback.has_deprecated_map_without_migration_target(),
                    );
                }
                if has_only_string_wrapper_maps(self.broker(), access_info.lookup_start_object_maps()) {
                    // In order to be able to use string_wrapper_length, we need a type_guard
                    // when all input maps are string_wrapper maps. Note that, alternatively,
                    // we could have a CheckStringWrapper, but it makes things simpler to
                    // just rely on CheckMaps. This is slightly suboptimal in case the code
                    // contains multiple string wrappers with different properties, but this
                    // should be a rare case.
                    receiver = effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::string_wrapper()),
                        lookup_start_object,
                        effect,
                        control,
                    ));
                    lookup_start_object = receiver;
                } else if has_only_non_resizable_typed_array_maps(self.broker(), access_info.lookup_start_object_maps())
                {
                    // In order to be able to use typed_array_length, we need a type_guard
                    // when all input maps are TypedArray maps. We need this only when
                    // all maps are non-RAB/GSAB maps, since typed_array_length only handles
                    // non-RAB/GSAB maps.
                    receiver = effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::typed_array()),
                        lookup_start_object,
                        effect,
                        control,
                    ));
                    lookup_start_object = receiver;
                }
            } else {
                // At least one of try_build_string_check & try_build_number_check succeeded
                // and updated the receiver. Update lookup_start_object to match (they
                // should be the same).
                lookup_start_object = receiver;
            }
            // Extract feedback vector node.
            // Generate the actual property access.
            let continuation = self.build_property_access(
                lookup_start_object,
                receiver,
                value,
                context,
                frame_state.to_node_ptr(),
                effect.to_node_ptr(),
                control.to_node_ptr(),
                feedback.name(),
                if_exceptions,
                access_info,
                access_mode,
                source,
            );
            if !continuation.to_bool_2() {
                // At this point we maybe have added nodes into the graph (e.g. via
                // new_node or build_check_maps) in some cases but we haven't connected them
                // to End since we haven't called replace_with_value. Since they are nodes
                // which are not connected with End, they will be removed by graph
                // trimming.
                return Reducer::no_change();
            }
            value = continuation.arrow_mut_2().value();
            effect.assign(continuation.arrow_mut_2().effect());
            control.assign(continuation.arrow_mut_2().control());
        } else {
            // The final states for every polymorphic branch. We join them with
            // Merge+Phi+effect_phi at the bottom.
            let values = NodeVector::new(self.zone());
            let effects = NodeVector::new(self.zone());
            let controls = NodeVector::new(self.zone());
            let mut receiverissmi_control: Ptr<Node> = Ptr::null();
            let mut receiverissmi_effect = effect.to_node_ptr();
            if receiver == lookup_start_object {
                // Check if {receiver} may be a number.
                let mut receiverissmi_possible = false;
                for access_info in rt::each(access_infos.begin_mut(), access_infos.end_mut()) {
                    if has_number_maps(self.broker(), access_info.lookup_start_object_maps()) {
                        receiverissmi_possible = true;
                        break;
                    }
                }
                // Handle the case that {receiver} may be a number.
                if receiverissmi_possible {
                    let check = self.graph().new_node_with_node(self.simplified().object_is_smi(), receiver);
                    let branch = self.graph().new_node_control_node(
                        self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                        check,
                        control,
                    );
                    control.assign(self.graph().new_node_with_node(self.common().if_false(), branch));
                    receiverissmi_control = self.graph().new_node_with_node(self.common().if_true(), branch);
                    receiverissmi_effect = effect.to_node_ptr();
                }
            }
            // Generate code for the various different property access patterns.
            let mut fallthrough_control = control.to_node_ptr();
            let mut j: usize = 0;
            while j < access_infos.size() {
                let access_info = access_infos.index_mut(j);
                let this_value = value;
                let mut this_lookup_start_object = lookup_start_object;
                let mut this_receiver = receiver;
                let mut this_effect = effect;
                let this_control = Control::new(fallthrough_control);
                // Perform map check on {lookup_start_object}.
                let lookup_start_object_maps = access_info.lookup_start_object_maps();
                // Whether to insert a dedicated map_guard node into the
                // effect to be able to learn from the control flow.
                let mut insert_map_guard = true;
                // Check maps for the {lookup_start_object}s.
                if j == access_infos.size().wrapping_sub(1) {
                    // Last map check on the fallthrough control path, do a
                    // conditional eager deoptimization exit here.
                    access_builder.build_check_maps(
                        lookup_start_object,
                        this_effect.p(),
                        this_control,
                        lookup_start_object_maps,
                        feedback.has_deprecated_map_without_migration_target(),
                    );
                    fallthrough_control = Ptr::null();
                    // Don't insert a map_guard in this case, as the CheckMaps
                    // node already gives you all the information you need
                    // along the effect chain.
                    insert_map_guard = false;
                } else {
                    // Explicitly branch on the {lookup_start_object_maps}.
                    let maps = ZoneCompactSet::with_first(
                        lookup_start_object_maps.begin(),
                        lookup_start_object_maps.end(),
                        self.graph().zone(),
                    );
                    let check = this_effect.assign(self.graph().new_node_effect_node_control(
                        self.simplified().compare_maps(maps),
                        lookup_start_object,
                        this_effect,
                        this_control,
                    ));
                    let branch = self.graph().new_node_control_node(
                        self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                        check,
                        this_control,
                    );
                    fallthrough_control = self.graph().new_node_with_node(self.common().if_false(), branch);
                    this_control.assign(self.graph().new_node_with_node(self.common().if_true(), branch));
                }
                // The Number case requires special treatment to also deal with Smis.
                if has_number_maps(self.broker(), lookup_start_object_maps) {
                    // Join this check with the "receiver is smi" check above.
                    rt::dcheck!(receiver == lookup_start_object);
                    rt::dcheck!(!receiverissmi_effect.is_null());
                    rt::dcheck!(!receiverissmi_control.is_null());
                    this_control.assign(self.graph().new_node_node_operator_control(
                        self.common().merge(2),
                        this_control,
                        receiverissmi_control,
                    ));
                    this_effect.assign(self.graph().new_node_node_control_effect(
                        self.common().effect_phi(2),
                        this_effect,
                        receiverissmi_effect,
                        this_control,
                    ));
                    receiverissmi_control = Ptr::null();
                    receiverissmi_effect = Ptr::null();
                    // The {lookup_start_object} can also be a Smi in this case, so
                    // a map_guard doesn't make sense for this at all.
                    insert_map_guard = false;
                }
                // Introduce a map_guard to learn from this on the effect chain.
                if insert_map_guard {
                    let maps = ZoneCompactSet::with_first(
                        lookup_start_object_maps.begin(),
                        lookup_start_object_maps.end(),
                        self.graph().zone(),
                    );
                    this_effect.assign(self.graph().new_node_effect_node_control(
                        self.simplified().map_guard(maps),
                        lookup_start_object,
                        this_effect,
                        this_control,
                    ));
                }
                // If all {lookup_start_object_maps} are Strings we also need to rename
                // the {lookup_start_object} here to make sure that TurboFan knows that
                // along this path the {this_lookup_start_object} is a String. This is
                // because we want strict checking of types, for example for
                // StringLength operators.
                if has_only_string_maps(self.broker(), lookup_start_object_maps) {
                    rt::dcheck!(receiver == lookup_start_object);
                    this_receiver = this_effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::string()),
                        lookup_start_object,
                        this_effect,
                        this_control,
                    ));
                    this_lookup_start_object = this_receiver;
                } else if has_only_string_wrapper_maps(self.broker(), lookup_start_object_maps) {
                    let receiver_is_lookup_start = this_lookup_start_object == this_receiver;
                    rt::dcheck!(!!matches!(access_mode, AccessMode::Load) || receiver_is_lookup_start);
                    this_lookup_start_object = this_effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::string_wrapper()),
                        lookup_start_object,
                        this_effect,
                        this_control,
                    ));
                    if receiver_is_lookup_start {
                        this_receiver = this_lookup_start_object;
                    }
                } else if has_only_non_resizable_typed_array_maps(self.broker(), lookup_start_object_maps) {
                    let receiver_is_lookup_start = this_lookup_start_object == this_receiver;
                    rt::dcheck!(!!matches!(access_mode, AccessMode::Load) || receiver_is_lookup_start);
                    this_lookup_start_object = this_effect.assign(self.graph().new_node_effect_node_control(
                        self.common().type_guard(Type::typed_array()),
                        lookup_start_object,
                        this_effect,
                        this_control,
                    ));
                    if receiver_is_lookup_start {
                        this_receiver = this_lookup_start_object;
                    }
                }
                // Generate the actual property access.
                let continuation = self.build_property_access(
                    this_lookup_start_object,
                    this_receiver,
                    this_value,
                    context,
                    frame_state.to_node_ptr(),
                    this_effect.to_node_ptr(),
                    this_control.to_node_ptr(),
                    feedback.name(),
                    if_exceptions,
                    access_info,
                    access_mode,
                    source,
                );
                if !continuation.to_bool_2() {
                    // At this point we maybe have added nodes into the graph (e.g. via
                    // new_node or build_check_maps) in some cases but we haven't connected
                    // them to End since we haven't called replace_with_value. Since they are
                    // nodes which are not connected with End, they will be removed by graph
                    // trimming.
                    return Reducer::no_change();
                }
                values.push_back(Ptr::to(&mut continuation.arrow_mut_2().value()));
                effects.push_back(Ptr::to(&mut continuation.arrow_mut_2().effect()));
                controls.push_back(Ptr::to(&mut continuation.arrow_mut_2().control()));
                j += 1;
            }
            rt::dcheck!(fallthrough_control.is_null());
            // Generate the final merge point for all (polymorphic) branches.
            let control_count = controls.size() as i32;
            if control_count == 0 {
                value = effect.assign(control.assign(self.jsgraph().dead()));
            } else if control_count == 1 {
                value = *values.front_mut();
                effect.assign(*effects.front_mut());
                control.assign(*controls.front_mut());
            } else {
                control.assign(self.graph().new_node_with_input_count(
                    self.common().merge(control_count),
                    control_count,
                    controls.front_mut(),
                    false,
                ));
                values.push_back(Ptr::to(&mut control.to_node_ptr()));
                value = self.graph().new_node_with_input_count(
                    self.common().phi(MachineRepresentation::Tagged, control_count),
                    control_count.wrapping_add(1),
                    values.front_mut(),
                    false,
                );
                effects.push_back(Ptr::to(&mut control.to_node_ptr()));
                effect.assign(self.graph().new_node_with_input_count(
                    self.common().effect_phi(control_count),
                    control_count.wrapping_add(1),
                    effects.front_mut(),
                    false,
                ));
            }
        }
        // Properly rewire if_exception edges if {node} is inside a try-block.
        if !if_exception_nodes.empty() {
            rt::dcheck!(!if_exception.is_null());
            rt::dcheck!(if_exceptions == if_exception_nodes.p());
            let if_exception_count = if_exceptions.size() as i32;
            let merge = self.graph().new_node_with_input_count(
                self.common().merge(if_exception_count),
                if_exception_count,
                if_exceptions.front_mut(),
                false,
            );
            if_exceptions.push_back_copy(merge.p());
            let ephi = self.graph().new_node_with_input_count(
                self.common().effect_phi(if_exception_count),
                if_exception_count.wrapping_add(1),
                if_exceptions.front_mut(),
                false,
            );
            let phi = self.graph().new_node_with_input_count(
                self.common().phi(MachineRepresentation::Tagged, if_exception_count),
                if_exception_count.wrapping_add(1),
                if_exceptions.front_mut(),
                false,
            );
            self.replace_with_value(if_exception, phi, ephi, merge);
        }
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_homomorphic_access(
        &self,
        node: Ptr<Node>,
        value: Ptr<Node>,
        feedback: Ptr<HomomorphicPropertyAccessFeedback>,
        access_mode: AccessMode,
        key: Ptr<Node>,
    ) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadNamed)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadNamedFromSuper)
        );
        if !matches!(access_mode, AccessMode::Load) {
            return Reducer::no_change();
        }
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut lookup_start_object: Ptr<Node> = if matches!(node.opcode(), IrOpcodeValue::JSLoadNamedFromSuper) {
            // DCHECK(v8_flags.super_ic);
            let n = JSLoadNamedFromSuperNode::new(node);
            effect = self.build_load_prototype_from_object(n.home_object().to_node_ptr(), effect, control);
            effect
        } else {
            NodeProperties::get_value_input(node, 0)
        };
        let handler = feedback.handler();
        let is_inobject =
            <BitField<bool, 17, 1>>::decode::<{ <BitField<bool, 17, 1>>::MASK_BOOL }>(handler.value() as u32);
        let is_double =
            <BitField<bool, 18, 1>>::decode::<{ <BitField<bool, 18, 1>>::MASK_BOOL }>(handler.value() as u32);
        let offset_in_words = BitField::<u32, 6, 11, u32>::decode::<
            { BitField::<u32, 6, 11, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_6 },
        >(handler.value() as u32) as i32;
        let descriptor_index = BitField::<u32, 19, 11, u32>::decode::<
            { BitField::<u32, 19, 11, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_19 },
        >(handler.value() as u32) as i32;
        if descriptor_index as u32 == LoadHandler::ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX {
            // Emit Smi check
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_heap_object(),
                lookup_start_object,
                effect,
                control,
            );
            lookup_start_object = effect;
            // Emit instance type check for JS_ARRAY_TYPE
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    SharedFlag::new(false),
                ))),
                lookup_start_object,
                effect,
                control,
            );
            let receiver_map = effect;
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_instance_type())),
                receiver_map,
                effect,
                control,
            );
            let receiver_instance_type = effect;
            let check = self.graph().new_node_with_2_nodes(
                self.simplified().number_equal(),
                receiver_instance_type,
                self.jsgraph().constant_no_hole(instance_types::JS_ARRAY_TYPE as f64),
            );
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_if(DeoptimizeReason::WrongInstanceType, Ptr::to(&mut FeedbackSource::new())),
                check,
                effect,
                control,
            );
            // Load JSArray length
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_length())),
                lookup_start_object,
                effect,
                control,
            );
            let result_value = effect;
            self.replace_with_value(node, result_value, effect, control);
            return AdvancedReducer::replace(result_value);
        }
        check_eq!(
            *Ptr::to(&mut feedback.homomorphic_array().length()).value_move(),
            V8_FLAGS.homomorphic_ic_count.to_value(),
            c"feedback.homomorphic_array().length().value() == static_cast<uint32_t>(v8_flags.homomorphic_ic_count)"
        );
        let check = self.graph().new_node_with_3_nodes(
            self.simplified().check_homomorphic(
                feedback.name(),
                feedback.homomorphic_array(),
                handler.value(),
                true,
                Ptr::to(&mut FeedbackSource::new()),
            ),
            lookup_start_object,
            effect,
            control,
        );
        effect = check;
        let mut holder = lookup_start_object;
        if !is_inobject {
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash())),
                holder,
                effect,
                control,
            );
            holder = effect;
        }
        let mut field_access = AccessBuilder::for_js_object_offset(
            TAGGED_SIZE.wrapping_mul(offset_in_words),
            WriteBarrierKind::FullWriteBarrier,
        );
        if is_double {
            // A mutable HeapNumber should be typed as Type::other_internal(). However,
            // with in-place field representation changes, this might no longer be a
            // HeapNumber (it could have been generalized to Tagged in-place and now
            // contain any JS value), and the type would then be Type::non_internal(). We
            // therefore type as the union of the two, and a few lines down emit checks
            // that the value is actually a HeapNumber.
            //
            // TODO(leszeks): This only happens on a homomorphic cache hit, otherwise on
            // a cache miss we would have verified the representation in the descriptor
            // array. We could elide this check in cases where we already verified the
            // representation.
            field_access.type_ = Type::union_(Type::non_internal(), Type::other_internal(), self.zone());
        }
        effect =
            self.graph().new_node_with_3_nodes(self.simplified().load_field(field_access.p()), holder, effect, control);
        let mut result = effect;
        if is_double {
            effect = self.graph().new_node_with_3_nodes(self.simplified().check_heap_object(), result, effect, control);
            result = effect;
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    SharedFlag::new(false),
                ))),
                result,
                effect,
                control,
            );
            let map = effect;
            let is_heap_number = self.graph().new_node(
                self.simplified().reference_equal(),
                map,
                self.jsgraph().heap_number_map_constant(),
            );
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_if(DeoptimizeReason::NotAHeapNumber, Ptr::to(&mut FeedbackSource::new())),
                is_heap_number,
                effect,
                control,
            );
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_heap_number_value())),
                result,
                effect,
                control,
            );
            result = effect;
        }
        self.replace_with_value(node, result, effect, control);
        Reducer::changed(result)
    }

    pub unsafe fn reduce_js_load_named(&self, node: Ptr<Node>) -> Reduction {
        let n = JSLoadNamedNode::new(node);
        let p = n.parameters();
        let receiver = n.object().to_node_ptr();
        let name = p.name();
        // Check if we have a constant receiver.
        let m = HeapObjectMatcher::new(receiver);
        if m.has_resolved_value() {
            let object = m.ref_(self.broker()).base;
            if object.is_js_function_with_prototype()
                && name.equals(self.broker().prototype_string().base.base.base.base)
            {
                // Optimize "prototype" property of functions.
                let function = object.as_js_function();
                if !function.has_instance_prototype(self.broker())
                    || function.prototype_requires_runtime_lookup(self.broker())
                {
                    return Reducer::no_change();
                }
                let prototype = self.dependencies().depend_on_prototype_property(function);
                let value = self.jsgraph().constant_no_hole_object_ref(prototype.base, self.broker());
                self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(value);
            } else if object.is_string() && name.equals(self.broker().length_string().base.base.base.base) {
                // Constant-fold "length" property on constant strings.
                let value = self.jsgraph().constant_no_hole(object.as_string().length() as f64);
                self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(value);
            }
        }
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            Ptr::null(),
            OptionalNameRef::from_ref_name_ref(name),
            self.jsgraph().dead(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Load,
        )
    }

    pub unsafe fn reduce_js_load_named_from_super(&self, node: Ptr<Node>) -> Reduction {
        let n = JSLoadNamedFromSuperNode::new(node);
        let p = n.parameters();
        let name = p.name();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            Ptr::null(),
            OptionalNameRef::from_ref_name_ref(name),
            self.jsgraph().dead(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Load,
        )
    }

    pub unsafe fn reduce_js_get_iterator(&self, node: Ptr<Node>) -> Reduction {
        let n = JSGetIteratorNode::new(node);
        let p = n.parameters();
        let receiver = n.receiver();
        let context = n.context();
        let frame_state = n.frame_state();
        let effect = n.effect();
        let control = n.control();
        let mut iterator_exception_node: Ptr<Node> = Ptr::null();
        let mut if_exception_merge: Ptr<Node> = Ptr::null();
        let mut if_exception_effect_phi: Ptr<Node> = Ptr::null();
        let mut if_exception_phi: Ptr<Node> = Ptr::null();
        let has_exception_node = NodeProperties::is_exceptional_call(node, iterator_exception_node.p());
        let mut exception_node_index: i32 = 0;
        if has_exception_node {
            rt::dcheck!(!iterator_exception_node.is_null());
            // If there exists an if_exception node for the iterator node, we need
            // to merge all the desugared nodes exception. The iterator node will be
            // desugared to load_named, Call, CallRuntime, we can pre-allocate the
            // nodes with 4 inputs here and we use dead_node as a placeholder for the
            // input, which will be replaced.
            // We use dead_node as a placeholder for the original exception node before
            // it's uses are rewired.

            let dead_node = self.jsgraph().dead();
            if_exception_merge = self.graph().new_node_with_5_nodes(
                self.common().merge(5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
            );
            if_exception_effect_phi = self.graph().new_node_with_6_nodes(
                self.common().effect_phi(5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                if_exception_merge,
            );
            if_exception_phi = self.graph().new_node_with_6_nodes(
                self.common().phi(MachineRepresentation::Tagged, 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                if_exception_merge,
            );
            // Rewire the original exception node uses.
            self.replace_with_value(
                iterator_exception_node,
                if_exception_phi,
                if_exception_effect_phi,
                if_exception_merge,
            );
            if_exception_merge.replace_input(exception_node_index, iterator_exception_node);
            if_exception_effect_phi.replace_input(exception_node_index, iterator_exception_node);
            if_exception_phi.replace_input(exception_node_index, iterator_exception_node);
            exception_node_index = exception_node_index.wrapping_add(1);
        }
        // Load iterator property operator
        let iterator_symbol = self.broker().iterator_symbol().base;
        let load_op = self.javascript().load_named(iterator_symbol, p.load_feedback());
        // Lazy deopt of the load iterator property
        // TODO(v8:10047): Use TaggedIndexConstant here once deoptimizer supports it.
        let call_slot = self.jsgraph().smi_constant(p.call_feedback().slot.to_int());
        let call_feedback = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(p.call_feedback().vector));
        let mut lazy_deopt_parameters: [Ptr<Node>; 3] = [receiver.to_node_ptr(), call_slot, call_feedback];
        let lazy_deopt_frame_state = create_stub_builtin_continuation_frame_state(
            self.jsgraph(),
            builtin::GetIteratorWithFeedbackLazyDeoptContinuation,
            context.to_node_ptr(),
            lazy_deopt_parameters.p().cast(),
            arraysize_2!(lazy_deopt_parameters),
            frame_state.to_node_ptr(),
            ContinuationFrameStateMode::LAZY,
            Ptr::null(),
        )
        .to_node_ptr();
        let load_property = self.graph().new_node_t_node_object(
            load_op,
            receiver,
            n.feedback_vector(),
            context,
            lazy_deopt_frame_state,
            effect,
            control,
        );
        effect.assign(load_property);
        control.assign(load_property);
        // Merge the exception path for load_named.
        if has_exception_node {
            let if_exception = self.graph().new_node_control_effect(self.common().if_exception(), effect, control);
            if_exception_merge.replace_input(exception_node_index, if_exception);
            if_exception_phi.replace_input(exception_node_index, if_exception);
            if_exception_effect_phi.replace_input(exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control.assign(self.graph().new_node_operator_control(self.common().if_success(), control));
        }
        let check = self.graph().new_node(
            self.simplified().reference_equal(),
            load_property,
            self.jsgraph().undefined_constant(),
        );
        let branch = self.graph().new_node_control_node(
            self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_not_iterator = self.graph().new_node_with_node(self.common().if_true(), branch);
        let mut effect_not_iterator = effect.to_node_ptr();
        let mut control_not_iterator = if_not_iterator;
        control_not_iterator = self.graph().new_node_object_node(
            self.javascript().call_runtime_with_arity(
                FunctionId::ThrowIteratorError,
                1,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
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
            let if_exception = self.graph().new_node_with_2_nodes(
                self.common().if_exception(),
                effect_not_iterator,
                control_not_iterator,
            );
            if_exception_merge.replace_input(exception_node_index, if_exception);
            if_exception_phi.replace_input(exception_node_index, if_exception);
            if_exception_effect_phi.replace_input(exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control_not_iterator = self.graph().new_node_with_node(self.common().if_success(), control_not_iterator);
        }
        let throw_node = self.graph().new_node_with_2_nodes(self.common().throw(), call_runtime, control_not_iterator);
        self.merge_control_to_end(self.graph(), self.common(), throw_node);
        control.assign(self.graph().new_node_with_node(self.common().if_false(), branch));
        // Eager deopt of call iterator property
        let mut parameters: [Ptr<Node>; 4] = [receiver.to_node_ptr(), load_property, call_slot, call_feedback];
        let eager_deopt_frame_state = create_stub_builtin_continuation_frame_state(
            self.jsgraph(),
            builtin::CallIteratorWithFeedback,
            context.to_node_ptr(),
            parameters.p().cast(),
            arraysize_2!(parameters),
            frame_state.to_node_ptr(),
            ContinuationFrameStateMode::EAGER,
            Ptr::null(),
        )
        .to_node_ptr();
        let deopt_checkpoint = self.graph().new_node_effect_node_control(
            self.common().checkpoint(),
            eager_deopt_frame_state,
            effect,
            control,
        );
        effect.assign(deopt_checkpoint);
        // Call iterator property operator
        let feedback = self.broker().get_feedback_for_call(p.call_feedback());
        let mode: SpeculationMode = if feedback.is_insufficient() {
            SpeculationMode::DisallowSpeculation
        } else {
            feedback.as_call().speculation_mode()
        };
        let call_op = self.javascript().call(
            JSCallOrConstructNode::arity_for_argc(0) as usize,
            Ptr::to(&mut CallFrequency::new()),
            p.call_feedback(),
            ConvertReceiverMode::NotNullOrUndefined,
            mode,
            CallFeedbackRelation::Target,
        );
        // Lazy deopt to check the call result is JSReceiver.
        let call_lazy_deopt_frame_state = create_stub_builtin_continuation_frame_state(
            self.jsgraph(),
            builtin::CallIteratorWithFeedbackLazyDeoptContinuation,
            context.to_node_ptr(),
            Ptr::null(),
            0,
            frame_state.to_node_ptr(),
            ContinuationFrameStateMode::LAZY,
            Ptr::null(),
        )
        .to_node_ptr();
        let call_property = effect.assign(control.assign(self.graph().new_node_object_heap_object(
            call_op,
            load_property,
            receiver,
            n.feedback_vector(),
            context,
            call_lazy_deopt_frame_state,
            effect,
            control,
        )));
        // Merge the exception path for Call.
        if has_exception_node {
            let if_exception = self.graph().new_node_control_effect(self.common().if_exception(), effect, control);
            if_exception_merge.replace_input(exception_node_index, if_exception);
            if_exception_phi.replace_input(exception_node_index, if_exception);
            if_exception_effect_phi.replace_input(exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control.assign(self.graph().new_node_operator_control(self.common().if_success(), control));
        }
        // If the result is not JSReceiver, throw invalid iterator exception.
        let is_receiver = self.graph().new_node_with_node(self.simplified().object_is_receiver(), call_property);
        let branch_node = self.graph().new_node_control_node(
            self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
            is_receiver,
            control,
        );
        let if_not_receiver = self.graph().new_node_with_node(self.common().if_false(), branch_node);
        let mut effect_not_receiver = effect.to_node_ptr();
        let mut control_not_receiver = if_not_receiver;
        control_not_receiver = self.graph().new_node_frame_state(
            self.javascript().call_runtime_with_arity(
                FunctionId::ThrowSymbolIteratorInvalid,
                0,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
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
            let if_exception = self.graph().new_node_with_2_nodes(
                self.common().if_exception(),
                effect_not_receiver,
                control_not_receiver,
            );
            if_exception_merge.replace_input(exception_node_index, if_exception);
            if_exception_phi.replace_input(exception_node_index, if_exception);
            if_exception_effect_phi.replace_input(exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control_not_receiver = self.graph().new_node_with_node(self.common().if_success(), control_not_receiver);
        }
        let throw_node = self.graph().new_node_with_2_nodes(self.common().throw(), call_runtime, control_not_receiver);
        self.merge_control_to_end(self.graph(), self.common(), throw_node);
        let if_receiver = self.graph().new_node_with_node(self.common().if_true(), branch_node);
        self.replace_with_value(node, call_property, effect.to_node_ptr(), if_receiver);
        AdvancedReducer::replace(if_receiver)
    }

    pub unsafe fn reduce_js_set_named_property(&self, node: Ptr<Node>) -> Reduction {
        let n = JSSetNamedPropertyNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            Ptr::null(),
            OptionalNameRef::from_ref_name_ref(p.name()),
            n.value().to_node_ptr(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Store,
        )
    }

    pub unsafe fn reduce_js_define_named_own_property(&self, node: Ptr<Node>) -> Reduction {
        let n = JSDefineNamedOwnPropertyNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            Ptr::null(),
            OptionalNameRef::from_ref_name_ref(p.name()),
            n.value().to_node_ptr(),
            Ptr::to(&mut { *p.feedback() }),
            if p.in_literal() { AccessMode::StoreInLiteral } else { AccessMode::Define },
        )
    }

    pub unsafe fn reduce_element_access_on_string(
        &self,
        node: Ptr<Node>,
        index: Ptr<Node>,
        mut value: Ptr<Node>,
        keyed_mode: Ptr<KeyedAccessMode>,
    ) -> Reduction {
        let mut receiver = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Strings are immutable in JavaScript.
        if matches!(keyed_mode.access_mode(), AccessMode::Store) {
            return Reducer::no_change();
        }
        // `in` cannot be used on strings.
        if matches!(keyed_mode.access_mode(), AccessMode::Has) {
            return Reducer::no_change();
        }
        // Ensure that the {receiver} is actually a String.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
            receiver,
            effect,
            control,
        );
        receiver = effect;
        // Determine the {receiver} length.
        let length = self.graph().new_node_with_node(self.simplified().string_length(), receiver);
        // Load the single character string from {receiver} or yield undefined
        // if the {index} is out of bounds (depending on the {load_mode}).
        value =
            self.build_indexed_string_load(receiver, index, length, effect.p(), control.p(), keyed_mode.load_mode());
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn get_typed_array_constant(broker: Ptr<JSHeapBroker>, receiver: Ptr<Node>) -> OptionalJSTypedArrayRef {
    let m = HeapObjectMatcher::new(receiver);
    if !m.has_resolved_value() {
        return OptionalJSTypedArrayRef::from_nullopt_t(NULLOPT);
    }
    let object = m.ref_(broker).base;
    if !object.is_js_typed_array() {
        return OptionalJSTypedArrayRef::from_nullopt_t(NULLOPT);
    }
    let typed_array = object.as_js_typed_array();
    if typed_array.is_on_heap() {
        return OptionalJSTypedArrayRef::from_nullopt_t(NULLOPT);
    }
    OptionalJSTypedArrayRef::from_ref_js_typed_array_ref(typed_array)
}

impl JSNativeContextSpecialization {
    pub unsafe fn remove_impossible_maps(&self, object: Ptr<Node>, maps: Ptr<ZoneVector<MapRef>>) {
        let root_map = self.infer_root_map(object);
        if root_map.has_value() && !Ptr::to(&mut root_map.arrow()).arrow().is_abandoned_prototype_map() {
            maps.erase_with_last(
                remove_if_map_ref(maps.begin_mut(), maps.end_mut(), move |map: MapRef| {
                    map.is_abandoned_prototype_map()
                        || !map.find_root_map(self.broker()).equals(root_map.deref().base.base)
                }),
                maps.end_mut(),
            );
        }
    }

    /// Possibly refine the feedback using inferred map information from the graph.
    pub unsafe fn try_refine_element_access_feedback(
        &self,
        feedback: Ptr<ElementAccessFeedback>,
        receiver: Ptr<Node>,
        effect: Effect,
    ) -> Ptr<ElementAccessFeedback> {
        let access_mode = feedback.keyed_mode().access_mode();
        let use_inference = matches!(access_mode, AccessMode::Load | AccessMode::Has);
        if !use_inference {
            return feedback;
        }
        let mut inferred_maps = ZoneVector::<MapRef>::new(self.zone());
        if !self.infer_maps(receiver, effect, inferred_maps.p()) {
            return feedback;
        }
        self.remove_impossible_maps(receiver, inferred_maps.p());
        // TODO(neis): After Refine, the resulting feedback can still contain
        // impossible maps when a target is kept only because more than one of its
        // sources was inferred. Think of a way to completely rule out impossible
        // maps.
        feedback.refine(self.broker(), inferred_maps.p())
    }

    pub unsafe fn reduce_element_access(
        &self,
        node: Ptr<Node>,
        index: Ptr<Node>,
        mut value: Ptr<Node>,
        feedback: Ptr<ElementAccessFeedback>,
    ) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSSetKeyedProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSStoreInArrayLiteral)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral)
                || matches!(node.opcode(), IrOpcodeValue::JSHasProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineKeyedOwnProperty)
        );
        let receiver = NodeProperties::get_value_input(node, 0);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        let context = NodeProperties::get_context_input(node);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        // TODO(neis): It's odd that we do optimizations below that don't really care
        // about the feedback, but we don't do them when the feedback is megamorphic.
        if feedback.transition_groups().empty() {
            return Reducer::no_change();
        }
        let refined_feedback = self.try_refine_element_access_feedback(feedback, receiver, effect);
        let mut language_mode = LanguageMode::Sloppy;
        // Only stores (via Proxy) care about strict mode.
        if matches!(node.opcode(), IrOpcodeValue::JSSetKeyedProperty) {
            language_mode = JSSetKeyedPropertyNode::new(node).parameters().language_mode();
        }
        let access_mode = refined_feedback.keyed_mode().access_mode();
        if matches!(access_mode, AccessMode::Load | AccessMode::Has)
            && matches!(receiver.opcode(), IrOpcodeValue::HeapConstant)
        {
            let reduction = self.reduce_element_load_from_heap_constant(
                node,
                index,
                access_mode,
                refined_feedback.keyed_mode().load_mode(),
            );
            if reduction.changed() {
                return reduction;
            }
        }
        if !refined_feedback.transition_groups().empty() && refined_feedback.has_only_string_maps(self.broker()) {
            return self.reduce_element_access_on_string(
                node,
                index,
                value,
                Ptr::to(&mut refined_feedback.keyed_mode()),
            );
        }
        rt::local!(access_info_factory = AccessInfoFactory::construct(self.broker(), self.graph().zone()));
        let mut access_infos = ZoneVector::<ElementAccessInfo>::new(self.zone());
        if !access_info_factory.compute_element_access_infos(refined_feedback, access_infos.p()) || access_infos.empty()
        {
            return Reducer::no_change();
        }
        // Do not optimize AccessMode::Define for typed arrays.
        if matches!(access_mode, AccessMode::Define) {
            for access_info in rt::each(access_infos.begin_mut(), access_infos.end_mut()) {
                if is_typed_array_or_rab_gsab_typed_array_elements_kind(access_info.elements_kind()) {
                    return Reducer::no_change();
                }
            }
        }
        // For holey stores or growing stores, we need to check that the prototype
        // chain contains no setters for elements, and we need to guard those checks
        // via code dependencies on the relevant prototype maps.
        if matches!(access_mode, AccessMode::Store) {
            // TODO(turbofan): We could have a fast path here, that checks for the
            // common case of Array or Object prototype only and therefore avoids
            // the zone allocation of this vector.
            let mut prototype_maps = ZoneVector::<MapRef>::new(self.zone());
            for access_info in rt::each(access_infos.begin_mut(), access_infos.end_mut()) {
                let range = access_info.lookup_start_object_maps();
                for receiver_map in rt::values(range.begin(), range.end()) {
                    // If the {receiver_map} has a prototype and its elements backing
                    // store is either holey, or we have a potentially growing store,
                    // then we need to check that all prototypes have stable maps with
                    // no element accessors and no throwing behavior for elements (and we
                    // need to guard against changes to that below).
                    if (is_holey_or_dictionary_elements_kind(receiver_map.elements_kind())
                        || store_mode_can_grow(feedback.keyed_mode().store_mode()))
                        && !access_info.is_proxy_on_prototype()
                        && !receiver_map
                            .prototypes_elements_do_not_have_accessors_or_throw(self.broker(), prototype_maps.p())
                    {
                        return Reducer::no_change();
                    }
                }
            }
            for prototype_map in rt::values(prototype_maps.begin_mut(), prototype_maps.end_mut()) {
                self.dependencies().depend_on_stable_map(prototype_map);
            }
        } else if matches!(access_mode, AccessMode::Has) {
            // If we have any fast arrays, we need to check and depend on
            // NoElementsProtector.
            for access_info in rt::each(access_infos.begin_mut(), access_infos.end_mut()) {
                if is_fast_elements_kind(access_info.elements_kind()) {
                    if !self.dependencies().depend_on_no_elements_protector() {
                        return Reducer::no_change();
                    }
                    break;
                }
            }
        }
        // Collect call nodes to rewire exception edges.
        let mut if_exception_nodes = NodeVector::new(self.zone());
        let mut if_exceptions: Ptr<NodeVector> = Ptr::null();
        let mut if_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, if_exception.p()) {
            if_exceptions = if_exception_nodes.p();
        }
        // Check for the monomorphic case.
        let access_builder = PropertyAccessBuilder::new(self.jsgraph(), self.broker());
        if access_infos.size() == 1 {
            let access_info = access_infos.front_mut();
            if !access_info.transition_sources().empty() {
                // DCHECK_EQ(access_info.lookup_start_object_maps().size(), 1);
                // Perform possible elements kind transitions.
                let transition_target = *access_info.lookup_start_object_maps().front();
                let sources = ZoneCompactSet::with_first(
                    access_info.transition_sources().begin(),
                    access_info.transition_sources().end(),
                    self.graph().zone(),
                );
                effect.assign(self.graph().new_node_effect_node_control(
                    self.simplified().transition_elements_kind_or_check_map(
                        ElementsTransitionWithMultipleSources::new(sources, transition_target, FeedbackSource::new()),
                    ),
                    receiver,
                    effect,
                    control,
                ));
            } else {
                // Perform map check on the {receiver}.
                access_builder.build_check_maps(
                    receiver,
                    effect.p(),
                    control,
                    access_info.lookup_start_object_maps(),
                    false,
                );
            }
            // Access the actual element.
            let continuation = self.build_element_access(
                receiver,
                index,
                value,
                effect.to_node_ptr(),
                control.to_node_ptr(),
                context,
                access_info,
                language_mode,
                Ptr::to(&mut feedback.keyed_mode()),
                if_exceptions,
                frame_state.to_node_ptr(),
            );
            value = continuation.value();
            effect.assign(continuation.effect());
            control.assign(continuation.control());
        } else {
            // The final states for every polymorphic branch. We join them with
            // Merge+Phi+effect_phi at the bottom.
            let values = NodeVector::new(self.zone());
            let effects = NodeVector::new(self.zone());
            let controls = NodeVector::new(self.zone());
            // Generate code for the various different element access patterns.
            let mut fallthrough_control = control.to_node_ptr();
            let mut j: usize = 0;
            while j < access_infos.size() {
                let access_info = access_infos.index_mut(j);
                let this_receiver = receiver;
                let this_value = value;
                let this_index = index;
                let mut this_effect = effect;
                let this_control = Control::new(fallthrough_control);
                // Perform possible elements kind transitions.
                let transition_target = *access_info.lookup_start_object_maps().front();
                let range = access_info.transition_sources();
                for transition_source in rt::values(range.begin(), range.end()) {
                    // DCHECK_EQ(access_info.lookup_start_object_maps().size(), 1);
                    this_effect.assign(self.graph().new_node_effect_node_control(
                        self.simplified().transition_elements_kind(ElementsTransition::new(
                            if is_simple_map_change_transition(
                                transition_source.elements_kind(),
                                transition_target.elements_kind(),
                            ) {
                                ElementsTransitionMode::FastTransition
                            } else {
                                ElementsTransitionMode::SlowTransition
                            },
                            transition_source,
                            transition_target,
                        )),
                        receiver,
                        this_effect,
                        this_control,
                    ));
                }
                // Perform map check(s) on {receiver}.
                let receiver_maps = access_info.lookup_start_object_maps();
                if j == access_infos.size().wrapping_sub(1) {
                    // Last map check on the fallthrough control path, do a
                    // conditional eager deoptimization exit here.
                    access_builder.build_check_maps(receiver, this_effect.p(), this_control, receiver_maps, false);
                    fallthrough_control = Ptr::null();
                } else {
                    // Explicitly branch on the {receiver_maps}.
                    let maps =
                        ZoneCompactSet::with_first(receiver_maps.begin(), receiver_maps.end(), self.graph().zone());
                    let check = this_effect.assign(self.graph().new_node_effect_node_node(
                        self.simplified().compare_maps(maps),
                        receiver,
                        this_effect,
                        fallthrough_control,
                    ));
                    let branch = self.graph().new_node_with_2_nodes(
                        self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                        check,
                        fallthrough_control,
                    );
                    fallthrough_control = self.graph().new_node_with_node(self.common().if_false(), branch);
                    this_control.assign(self.graph().new_node_with_node(self.common().if_true(), branch));
                    // Introduce a map_guard to learn from this on the effect chain.
                    this_effect.assign(self.graph().new_node_effect_node_control(
                        self.simplified().map_guard(maps),
                        receiver,
                        this_effect,
                        this_control,
                    ));
                }
                // Access the actual element.
                let continuation = self.build_element_access(
                    this_receiver,
                    this_index,
                    this_value,
                    this_effect.to_node_ptr(),
                    this_control.to_node_ptr(),
                    context,
                    access_info,
                    language_mode,
                    Ptr::to(&mut feedback.keyed_mode()),
                    if_exceptions,
                    frame_state.to_node_ptr(),
                );
                values.push_back(Ptr::to(&mut continuation.value()));
                effects.push_back(Ptr::to(&mut continuation.effect()));
                controls.push_back(Ptr::to(&mut continuation.control()));
                j += 1;
            }
            rt::dcheck!(fallthrough_control.is_null());
            // Generate the final merge point for all (polymorphic) branches.
            let control_count = controls.size() as i32;
            if control_count == 0 {
                value = effect.assign(control.assign(self.jsgraph().dead()));
            } else if control_count == 1 {
                value = *values.front_mut();
                effect.assign(*effects.front_mut());
                control.assign(*controls.front_mut());
            } else {
                control.assign(self.graph().new_node_with_input_count(
                    self.common().merge(control_count),
                    control_count,
                    controls.front_mut(),
                    false,
                ));
                values.push_back(Ptr::to(&mut control.to_node_ptr()));
                value = self.graph().new_node_with_input_count(
                    self.common().phi(MachineRepresentation::Tagged, control_count),
                    control_count.wrapping_add(1),
                    values.front_mut(),
                    false,
                );
                effects.push_back(Ptr::to(&mut control.to_node_ptr()));
                effect.assign(self.graph().new_node_with_input_count(
                    self.common().effect_phi(control_count),
                    control_count.wrapping_add(1),
                    effects.front_mut(),
                    false,
                ));
            }
        }
        // Properly rewire if_exception edges if {node} is inside a try-block.
        if !if_exception_nodes.empty() {
            rt::dcheck!(!if_exception.is_null());
            rt::dcheck!(if_exceptions == if_exception_nodes.p());
            let if_exception_count = if_exceptions.size() as i32;
            let merge = self.graph().new_node_with_input_count(
                self.common().merge(if_exception_count),
                if_exception_count,
                if_exceptions.front_mut(),
                false,
            );
            if_exceptions.push_back_copy(merge.p());
            let ephi = self.graph().new_node_with_input_count(
                self.common().effect_phi(if_exception_count),
                if_exception_count.wrapping_add(1),
                if_exceptions.front_mut(),
                false,
            );
            let phi = self.graph().new_node_with_input_count(
                self.common().phi(MachineRepresentation::Tagged, if_exception_count),
                if_exception_count.wrapping_add(1),
                if_exceptions.front_mut(),
                false,
            );
            self.replace_with_value(if_exception, phi, ephi, merge);
        }
        self.replace_with_value(node, value, effect.to_node_ptr(), control.to_node_ptr());
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_element_load_from_heap_constant(
        &self,
        node: Ptr<Node>,
        key: Ptr<Node>,
        access_mode: AccessMode,
        load_mode: KeyedAccessLoadMode,
    ) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSHasProperty)
        );
        let receiver = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        let mreceiver = HeapObjectMatcher::new(receiver);
        let receiver_ref = mreceiver.ref_(self.broker());
        // The 'in' operator throws a type_error on primitive values.
        if receiver_ref.is_null()
            || receiver_ref.is_undefined()
            || (receiver_ref.is_string() && matches!(access_mode, AccessMode::Has))
        {
            return Reducer::no_change();
        }
        // Check whether we're accessing a known element on the {receiver} and can
        // constant-fold the load.
        let mkey = NumberMatcher::new(key);
        if mkey.is_integer() && mkey.is_in_range(Ptr::to(&mut 0.0), Ptr::to(&mut (JSObject::MAX_ELEMENT_INDEX as f64)))
        {
            const { assert!(JSObject::MAX_ELEMENT_INDEX <= MAX_UINT32) };
            let index: u32 =
                rt::f64_to_u32(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&mkey));
            let mut element = OptionalObjectRef::new();
            if receiver_ref.is_js_object() {
                let jsobject_ref = receiver_ref.as_js_object();
                let elements = jsobject_ref.elements(self.broker(), RELAXED_LOAD);
                if elements.has_value() {
                    element = jsobject_ref.get_own_constant_element(
                        self.broker(),
                        elements.deref(),
                        index,
                        self.dependencies(),
                    );
                    if !element.has_value() && receiver_ref.is_js_array() {
                        // We didn't find a constant element, but if the receiver is a
                        // cow-array we can exploit the fact that any future write to the
                        // element will replace the whole elements storage.
                        element =
                            receiver_ref.as_js_array().get_own_cow_element(self.broker(), elements.deref(), index);
                        if element.has_value() {
                            effect = self.graph().new_node_with_3_nodes(
                                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements())),
                                receiver,
                                effect,
                                control,
                            );
                            let actual_elements = effect;
                            let check = self.graph().new_node_with_2_nodes(
                                self.simplified().reference_equal(),
                                actual_elements,
                                self.jsgraph().constant_no_hole_object_ref(elements.deref().base.base, self.broker()),
                            );
                            effect = self.graph().new_node_with_3_nodes(
                                self.simplified().check_if(
                                    DeoptimizeReason::CowArrayElementsChanged,
                                    Ptr::to(&mut FeedbackSource::new()),
                                ),
                                check,
                                effect,
                                control,
                            );
                        }
                    }
                }
            } else if receiver_ref.is_string() {
                element = receiver_ref.as_string().get_char_as_string_or_undefined(self.broker(), index);
            }
            if element.has_value() {
                let value: Ptr<Node> = if matches!(access_mode, AccessMode::Has) {
                    self.jsgraph().true_constant().to_node_ptr()
                } else {
                    self.jsgraph().constant_no_hole_object_ref(element.deref_object_ref(), self.broker())
                };
                self.replace_with_value(node, value, effect, control);
                return AdvancedReducer::replace(value);
            }
        }
        // For constant Strings we can eagerly strength-reduce the keyed
        // accesses using the known length, which doesn't change.
        if receiver_ref.is_string() {
            rt::dcheck!(!matches!(access_mode, AccessMode::Has));
            // Ensure that {key} is less than {receiver} length.
            let length = self.jsgraph().constant_no_hole(receiver_ref.as_string().length() as f64);
            // Load the single character string from {receiver} or yield
            // undefined if the {key} is out of bounds (depending on the
            // {load_mode}).
            let value = self.build_indexed_string_load(receiver, key, length, effect.p(), control.p(), load_mode);
            self.replace_with_value(node, value, effect, control);
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    /// In the case of non-keyed (named) accesses, pass the name as {static_name}
    /// and use {nullptr} for {key} (load/store modes are irrelevant).
    pub unsafe fn reduce_property_access(
        &self,
        node: Ptr<Node>,
        key: Ptr<Node>,
        static_name: OptionalNameRef,
        value: Ptr<Node>,
        source: Ptr<FeedbackSource>,
        access_mode: AccessMode,
    ) -> Reduction {
        // DCHECK_EQ(key == nullptr, static_name.has_value());
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSLoadProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSSetKeyedProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSStoreInArrayLiteral)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral)
                || matches!(node.opcode(), IrOpcodeValue::JSHasProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadNamed)
                || matches!(node.opcode(), IrOpcodeValue::JSSetNamedProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineNamedOwnProperty)
                || matches!(node.opcode(), IrOpcodeValue::JSLoadNamedFromSuper)
                || matches!(node.opcode(), IrOpcodeValue::JSDefineKeyedOwnProperty)
        );
        rt::dcheck!(node.op().control_output_count() >= 1);
        let mut feedback = self.broker().get_feedback_for_property_access(
            source,
            access_mode,
            static_name,
            V8_FLAGS.homomorphic_ic.to_value(),
        );
        if matches!(feedback.kind(), ProcessedFeedbackKind::ElementAccess)
            && feedback.as_element_access().transition_groups().empty()
        {
            let m_key = HeapObjectMatcher::new(key);
            if m_key.has_resolved_value() && m_key.ref_(self.broker()).is_name() {
                let name_key = m_key.ref_(self.broker()).as_name();
                if name_key.is_unique_name() && !name_key.object().is_array_index() {
                    feedback = feedback
                        .as_element_access()
                        .refine_name_ref(self.broker(), m_key.ref_(self.broker()).as_name())
                        .cast();
                }
            }
        }
        match feedback.kind() {
            ProcessedFeedbackKind::Insufficient => {
                self.reduce_eager_deoptimize(node, DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess)
            }
            ProcessedFeedbackKind::Proxy => Reducer::no_change(),
            ProcessedFeedbackKind::NamedAccess => {
                self.reduce_named_access(node, value, feedback.as_named_access(), access_mode, source, key)
            }
            ProcessedFeedbackKind::HomomorphicPropertyAccess => {
                self.reduce_homomorphic_access(node, value, feedback.as_homomorphic_property_access(), access_mode, key)
            }
            // DCHECK_EQ(access_mode, AccessMode::Load);
            // DCHECK_NULL(key);
            // DCHECK_EQ(feedback->as_element_access().keyed_mode().access_mode(), access_mode);
            // DCHECK_NE(node->opcode(), IrOpcode::JSLoadNamedFromSuper);
            ProcessedFeedbackKind::MegaDOMPropertyAccess => {
                self.reduce_mega_dom_property_access(node, value, feedback.as_mega_dom_property_access(), source)
            }
            ProcessedFeedbackKind::ElementAccess => {
                self.reduce_element_access(node, key, value, feedback.as_element_access())
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn reduce_eager_deoptimize(&self, node: Ptr<Node>, reason: DeoptimizeReason) -> Reduction {
        if bitand_4(self.flags(), JSNativeContextSpecializationFlag::BailoutOnUninitialized).not() {
            return Reducer::no_change();
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state = NodeProperties::find_frame_state_before(node, self.jsgraph().dead());
        let deoptimize = self.graph().new_node_with_3_nodes(
            self.common().deoptimize(reason, Ptr::to(&mut FeedbackSource::new())),
            frame_state,
            effect,
            control,
        );
        self.merge_control_to_end(self.graph(), self.common(), deoptimize);
        node.trim_input_count(0);
        NodeProperties::change_op(node, self.common().dead());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_has_property(&self, node: Ptr<Node>) -> Reduction {
        let n = JSHasPropertyNode::new(node);
        let p = n.parameters();
        let value = self.jsgraph().dead();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            n.key().to_node_ptr(),
            OptionalNameRef::from_nullopt_t(NULLOPT),
            value,
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Has,
        )
    }

    pub unsafe fn reduce_js_load_property_with_enumerated_key(&self, node: Ptr<Node>) -> Reduction {
        // We can optimize a property load if it's being used inside a for..in:
        //   for (name in receiver) {
        //     value = receiver[name];
        //     ...
        //   }
        //
        // If the for..in is in fast-mode, we know that the {receiver} has {name}
        // as own property, otherwise the enumeration wouldn't include it. The graph
        // constructed by the BytecodeGraphBuilder in this case looks like this:

        // receiver
        //  ^    ^
        //  |    |
        //  |    +-+
        //  |      |
        //  |   JSToObject
        //  |      ^
        //  |      |
        //  |      |
        //  |  JSForInNext
        //  |      ^
        //  |      |
        //  +----+ |
        //       | |
        //       | |
        //   JSLoadProperty

        // If the for..in has only seen maps with enum cache consisting of keys
        // and indices so far, we can turn the {JSLoadProperty} into a map check
        // on the {receiver} and then just load the field value dynamically via
        // the {load_field_by_index} operator. The map check is only necessary when
        // TurboFan cannot prove that there is no observable side effect between
        // the {JSForInNext} and the {JSLoadProperty} node.
        //
        // We can do a similar optimization when the receiver of {JSLoadProperty} is
        // not identical to the receiver of {JSForInNext}:
        //   for (name in receiver) {
        //     value = object[name];
        //     ...
        //   }
        //
        // This is because when the key is {JSForInNext}, we will generate a
        // {GetEnumeratedKeyedProperty} bytecode for {JSLoadProperty}. If the bytecode
        // always manages to use the enum cache, we will keep the inline cache in
        // uninitialized state. So If the graph is as below, we can firstly do a map
        // check on {object} and then turn the {JSLoadProperty} into the
        // {load_field_by_index}. This is also safe when the bytecode has never been
        // profiled. When it happens to pass the map check, we can use the fast
        // path. Otherwise it will trigger a deoptimization.

        // object     receiver
        //  ^             ^
        //  |             |
        //  |             |
        //  |             |
        //  |        JSToObject
        //  |             ^
        //  |             |
        //  |             |
        //  |        JSForInNext
        //  |             ^
        //  |             |
        //  +----+  +-----+
        //       |  |
        //       |  |
        //   JSLoadProperty (insufficient feedback)

        // Looking through {JSToObject(receiver)} is only valid when {receiver} is a
        // JSReceiver; for primitives, {JSToObject} allocates a distinct wrapper.

        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSLoadProperty));
        let mut receiver = NodeProperties::get_value_input(node, 0);
        let name = JSForInNextNode::new(NodeProperties::get_value_input(node, 1));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !matches!(name.parameters().mode(), ForInMode::UseEnumCacheKeysAndIndices) {
            return Reducer::no_change();
        }
        let mut object = name.receiver().to_node_ptr();
        let cache_type = name.cache_type().to_node_ptr();
        let index = name.index().to_node_ptr();
        let mut check_receiver = false;
        if matches!(object.opcode(), IrOpcodeValue::JSToObject)
            && NodeProperties::get_value_input(object, 0) == receiver
        {
            if !NodeProperties::can_be_primitive(self.broker(), receiver, Effect::new(effect)) {
                object = receiver;
            } else if matches!(to_object_mode_of(object.op()), ToObjectMode::ForInOrWith) {
                object = receiver;
                check_receiver = true;
            }
        }
        let mut speculating_object_is_receiver = false;
        if object == receiver {
            if check_receiver {
                effect =
                    self.graph().new_node_with_3_nodes(self.simplified().check_receiver(), receiver, effect, control);
                receiver = effect;
            }
        } else {
            let n = JSLoadPropertyNode::new(node);
            let p = n.parameters();
            let feedback = self.broker().get_feedback_for_property_access(
                Ptr::to(&mut { *p.feedback() }),
                AccessMode::Load,
                OptionalNameRef::from_nullopt_t(NULLOPT),
                V8_FLAGS.homomorphic_ic.to_value(),
            );
            // When the feedback is uninitialized, it is either a load from a
            // {GetEnumeratedKeyedProperty} which always hits the enum cache, or a
            // keyed load that had never been reached. In either case, we can check
            // the map of the receiver and use the enum cache if the map match the
            // {cache_type}.
            if !matches!(feedback.kind(), ProcessedFeedbackKind::Insufficient) {
                return Reducer::no_change();
            }
            // Ensure that {receiver} is a HeapObject.
            effect =
                self.graph().new_node_with_3_nodes(self.simplified().check_heap_object(), receiver, effect, control);
            receiver = effect;
            speculating_object_is_receiver = true;
        }
        // No need to repeat the map check if we can prove that there's no
        // observable side effect between {effect} and {name]. But we always need a
        // map check when {object} is not identical to {receiver}.
        if !NodeProperties::no_observable_side_effect_between(effect, name.to_node_ptr())
            || speculating_object_is_receiver
        {
            // Check that the {receiver} map is still valid.
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    SharedFlag::new(false),
                ))),
                receiver,
                effect,
                control,
            );
            let receiver_map = effect;
            let check =
                self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), receiver_map, cache_type);
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_if(DeoptimizeReason::WrongMap, Ptr::to(&mut FeedbackSource::new())),
                check,
                effect,
                control,
            );
        }
        // Load the enum cache indices from the {cache_type}.
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_descriptors())),
            cache_type,
            effect,
            control,
        );
        let descriptor_array = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_descriptor_array_enum_cache())),
            descriptor_array,
            effect,
            control,
        );
        let enum_cache = effect;
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_enum_cache_indices())),
            enum_cache,
            effect,
            control,
        );
        let enum_indices = effect;
        // Ensure that the {enum_indices} are valid.
        let check = self.graph().new_node_with_node(
            self.simplified().boolean_not(),
            self.graph().new_node(
                self.simplified().reference_equal(),
                enum_indices,
                self.jsgraph().empty_fixed_array_constant(),
            ),
        );
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().check_if(DeoptimizeReason::WrongEnumIndices, Ptr::to(&mut FeedbackSource::new())),
            check,
            effect,
            control,
        );
        // Determine the key from the {enum_indices}.
        effect = self.graph().new_node_with_4_nodes(
            self.simplified().load_element(Ptr::to(&mut AccessBuilder::for_fixed_array_element_with_kind(
                ElementsKind::PACKED_SMI_ELEMENTS,
            ))),
            enum_indices,
            index,
            effect,
            control,
        );
        let key = effect;
        // Load the actual field value.
        effect =
            self.graph().new_node_with_4_nodes(self.simplified().load_field_by_index(), receiver, key, effect, control);
        let value = effect;
        self.replace_with_value(node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_load_property(&self, node: Ptr<Node>) -> Reduction {
        let n = JSLoadPropertyNode::new(node);
        let p = n.parameters();
        let name = n.key().to_node_ptr();
        if matches!(name.opcode(), IrOpcodeValue::JSForInNext) {
            let reduction = self.reduce_js_load_property_with_enumerated_key(node);
            if reduction.changed() {
                return reduction;
            }
        }
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        let value = self.jsgraph().dead();
        self.reduce_property_access(
            node,
            name,
            OptionalNameRef::from_nullopt_t(NULLOPT),
            value,
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Load,
        )
    }

    pub unsafe fn reduce_js_set_keyed_property(&self, node: Ptr<Node>) -> Reduction {
        let n = JSSetKeyedPropertyNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            n.key().to_node_ptr(),
            OptionalNameRef::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Store,
        )
    }

    pub unsafe fn reduce_js_define_keyed_own_property(&self, node: Ptr<Node>) -> Reduction {
        let n = JSDefineKeyedOwnPropertyNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            n.key().to_node_ptr(),
            OptionalNameRef::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::Define,
        )
    }

    /// Helpers for accessor inlining.
    pub unsafe fn inline_property_getter_call(
        &self,
        receiver: Ptr<Node>,
        receiver_mode: ConvertReceiverMode,
        lookup_start_object: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
        if_exceptions: Ptr<NodeVector>,
        access_info: Ptr<PropertyAccessInfo>,
    ) -> Ptr<Node> {
        let constant = access_info.constant().value_object_ref();
        if access_info.is_dictionary_proto_accessor_constant() {
            // For fast mode holders we recorded dependencies in build_property_load.
            let range = access_info.lookup_start_object_maps();
            for map in rt::values(range.begin(), range.end()) {
                self.dependencies().depend_on_constant_in_dictionary_prototype_chain(
                    map,
                    access_info.name(),
                    constant,
                    PropertyKind::Accessor,
                );
            }
        }
        let target = self.jsgraph().constant_no_hole_object_ref(constant, self.broker());
        // Introduce the call to the getter function.
        let value: Ptr<Node> = if constant.is_js_function() {
            let feedback = self.jsgraph().undefined_constant().to_node_ptr();
            let mut t = rt::room!(CallFrequency);
            let mut t_2 = rt::room!(FeedbackSource);
            *control.m() = self.graph().new_node_with_7_nodes(
                self.jsgraph().javascript().call(
                    JSCallOrConstructNode::arity_for_argc(0) as usize,
                    {
                        t = CallFrequency::new();
                        t.p()
                    },
                    {
                        t_2 = FeedbackSource::new();
                        t_2.p()
                    },
                    receiver_mode,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
                ),
                target,
                receiver,
                feedback,
                context,
                frame_state,
                *effect,
                *control,
            );
            *effect.m() = *control;
            *effect
        } else {
            // Disable optimizations for super ICs using API getters, so that we get
            // the correct receiver checks.
            if receiver != lookup_start_object {
                return Ptr::null();
            }
            self.inline_api_call(
                receiver,
                frame_state,
                Ptr::null(),
                effect,
                control,
                constant.as_function_template_info(),
                Ptr::to(&mut FeedbackSource::new()),
            )
        };
        // Remember to rewire the if_exception edge if this is inside a try-block.
        if !if_exceptions.is_null() {
            // Create the appropriate IfException/IfSuccess projections.
            let if_exception = self.graph().new_node_with_2_nodes(self.common().if_exception(), *control, *effect);
            let if_success = self.graph().new_node_with_node(self.common().if_success(), *control);
            if_exceptions.push_back_copy(if_exception.p());
            *control.m() = if_success;
        }
        value
    }

    pub unsafe fn inline_property_setter_call(
        &self,
        receiver: Ptr<Node>,
        value: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
        if_exceptions: Ptr<NodeVector>,
        access_info: Ptr<PropertyAccessInfo>,
    ) {
        let constant = access_info.constant().value_object_ref();
        let target = self.jsgraph().constant_no_hole_object_ref(constant, self.broker());
        // Introduce the call to the setter function.
        if constant.is_js_function() {
            let feedback = self.jsgraph().undefined_constant().to_node_ptr();
            let mut t = rt::room!(CallFrequency);
            let mut t_2 = rt::room!(FeedbackSource);
            *control.m() = self.graph().new_node_with_8_nodes(
                self.jsgraph().javascript().call(
                    JSCallOrConstructNode::arity_for_argc(1) as usize,
                    {
                        t = CallFrequency::new();
                        t.p()
                    },
                    {
                        t_2 = FeedbackSource::new();
                        t_2.p()
                    },
                    ConvertReceiverMode::NotNullOrUndefined,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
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
            *effect.m() = *control;
        } else {
            self.inline_api_call(
                receiver,
                frame_state,
                value,
                effect,
                control,
                constant.as_function_template_info(),
                Ptr::to(&mut FeedbackSource::new()),
            );
        }
        // Remember to rewire the if_exception edge if this is inside a try-block.
        if !if_exceptions.is_null() {
            // Create the appropriate IfException/IfSuccess projections.
            let if_exception = self.graph().new_node_with_2_nodes(self.common().if_exception(), *control, *effect);
            let if_success = self.graph().new_node_with_node(self.common().if_success(), *control);
            if_exceptions.push_back_copy(if_exception.p());
            *control.m() = if_success;
        }
    }
}

pub unsafe fn push_regular_api_call_inputs(
    jsgraph: Ptr<JSGraph>,
    broker: Ptr<JSHeapBroker>,
    receiver: Ptr<Node>,
    frame_state: Ptr<Node>,
    value: Ptr<Node>,
    effect: Ptr<Ptr<Node>>,
    control: Ptr<Ptr<Node>>,
    function_template_info: FunctionTemplateInfoRef,
    inputs: Ptr<Ptr<Node>>,
    cursor: Ptr<i32>,
) -> Ptr<CallDescriptor> {
    // Only setters have a value.
    let argc: i32 = if value.is_null() { 0 } else { 1 };
    // The builtin always expects the receiver as the first param on the stack.
    let no_profiling = broker.dependencies().depend_on_no_profiling_protector();
    let call_api_callback = Builtins::CallableFor(
        jsgraph.isolate(),
        if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
    );
    rt::local!(
        ZoneVector<CFunctionInfoWithDetails>,
        overloads = function_template_info.c_functions_with_signatures(broker)
    );
    let overloads_count = overloads.size() as u32;
    let c_functions = ZoneVector::<usize>::with_size_usize_usize(overloads_count as usize, jsgraph.zone());
    let c_signatures = ZoneVector::<Ptr<CFunctionInfo>>::with_size_usize_zone(overloads_count as usize, jsgraph.zone());
    for i in 0..overloads_count {
        *c_functions.index_mut(i as usize).m() = overloads.index(i as usize).address;
        *c_signatures.index_mut(i as usize).m() = overloads.index(i as usize).signature;
    }
    let func_templ = jsgraph.heap_constant_no_hole(Handle_2::from_handle(function_template_info.object()));
    let mut function = ApiFunction::new(function_template_info.callback(broker));
    let function_reference = jsgraph.graph().new_node_2(jsgraph.common().external_constant(Ptr::to(
        &mut ExternalReference::create_isolate(
            jsgraph.isolate(),
            function.p(),
            ExternalReferenceType::DIRECT_API_CALL,
            c_functions.data_mut(),
            c_signatures.data_mut(),
            overloads_count,
        ),
    )));
    let code = jsgraph.heap_constant_no_hole(Handle_2::from_handle(call_api_callback.code()));
    // Add CallApiCallbackStub's register argument as well.
    let context = jsgraph.constant_no_hole_object_ref(broker.target_native_context().base.base.base, broker);
    let v = *cursor;
    *cursor.m() = v.wrapping_add(1);
    *inputs.offset(v as isize).m() = code;
    let v_2 = *cursor;
    *cursor.m() = v_2.wrapping_add(1);
    *inputs.offset(v_2 as isize).m() = function_reference;
    *inputs
        .offset({
            let v_3 = *cursor;
            *cursor.m() = v_3.wrapping_add(1);
            v_3
        } as isize)
        .m() = jsgraph.constant_no_hole(argc as f64);
    let v_3 = *cursor;
    *cursor.m() = v_3.wrapping_add(1);
    *inputs.offset(v_3 as isize).m() = func_templ;
    let v_4 = *cursor;
    *cursor.m() = v_4.wrapping_add(1);
    *inputs.offset(v_4 as isize).m() = receiver;
    if !value.is_null() {
        let v_5 = *cursor;
        *cursor.m() = v_5.wrapping_add(1);
        *inputs.offset(v_5 as isize).m() = value;
    }
    let v_5 = *cursor;
    *cursor.m() = v_5.wrapping_add(1);
    *inputs.offset(v_5 as isize).m() = context;
    let v_6 = *cursor;
    *cursor.m() = v_6.wrapping_add(1);
    *inputs.offset(v_6 as isize).m() = frame_state;
    *inputs
        .offset({
            let v_7 = *cursor;
            *cursor.m() = v_7.wrapping_add(1);
            v_7
        } as isize)
        .m() = *effect;
    *inputs
        .offset({
            let v_7 = *cursor;
            *cursor.m() = v_7.wrapping_add(1);
            v_7
        } as isize)
        .m() = *control;
    let call_interface_descriptor = call_api_callback.descriptor();
    // implicit receiver
    Linkage::get_stub_call_descriptor(
        jsgraph.zone(),
        call_interface_descriptor.p(),
        call_interface_descriptor.get_stack_parameter_count().wrapping_add(argc).wrapping_add(1),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        StubCallMode::CallCodeObject,
    )
}

impl JSNativeContextSpecialization {
    pub unsafe fn inline_api_call(
        &self,
        receiver: Ptr<Node>,
        frame_state: Ptr<Node>,
        value: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
        function_template_info: FunctionTemplateInfoRef,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Node> {
        let maybe_callback_data = function_template_info.callback_data(self.broker());
        // Check if the function has an associated C++ code to execute.
        if !maybe_callback_data.has_value() {
            // TODO(ishell): consider generating "return undefined" for empty function
            // instead of failing.
            if self.broker().tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                rt::object!(string, t_2 = self.broker().trace());
                shl::<_, 2>(
                    shl_2(
                        shl::<_, 2>(
                            shl::<_, 55>(
                                shl::<_, 3>(
                                    shl_function_template_info_ref(
                                        shl::<_, 38>(
                                            shl::<_, 9>(shl_string_2(t, t_2), Ptr::new(rt::literal(b"Missing \0"))),
                                            Ptr::new(rt::literal(b"call code for function template info \0")),
                                        ),
                                        function_template_info,
                                    ),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::new(rt::literal(b"../../src/compiler/js-native-context-specialization.cc\0")),
                            ),
                            Ptr::new(rt::literal(b":\0")),
                        ),
                        3039,
                    ),
                    Ptr::new(rt::literal(b")\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return Ptr::null();
        }
        // Only setters have a value.
        let argc: i32 = if value.is_null() { 0 } else { 1 };
        // Handles overloaded functions.
        let c_function = get_fast_api_call_target(self.broker(), function_template_info, argc as usize);
        if c_function.address != 0 {
            rt::local!(inputs, [Ptr<Node>; 14]);
            let mut cursor: i32 = 0;
            let v = cursor;
            cursor = v.wrapping_add(1);
            *inputs.cast::<Ptr<Node>>().offset(v as isize).m() = receiver;
            if !value.is_null() {
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                *inputs.cast::<Ptr<Node>>().offset(v_2 as isize).m() = value;
            }
            *inputs
                .cast::<Ptr<Node>>()
                .offset({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as isize)
                .m() =
                self.jsgraph().constant_no_hole_object_ref(maybe_callback_data.value_object_ref(), self.broker());
            let call_descriptor = push_regular_api_call_inputs(
                self.jsgraph(),
                self.broker(),
                receiver,
                frame_state,
                value,
                effect,
                control,
                function_template_info,
                inputs.cast(),
                cursor.p(),
            );
            // The input_count is constant, but getters have less parameters than
            // setters.
            rt::dcheck!(cursor <= 14);
            *control.m() = self.graph().new_node_with_input_count(
                self.simplified().fast_api_call(c_function, feedback, call_descriptor),
                cursor,
                inputs.cast(),
                false,
            );
            *effect.m() = *control;
            return *effect;
        }
        rt::local!(inputs, [Ptr<Node>; 11]);
        let mut cursor: i32 = 0;
        let call_descriptor = push_regular_api_call_inputs(
            self.jsgraph(),
            self.broker(),
            receiver,
            frame_state,
            value,
            effect,
            control,
            function_template_info,
            inputs.cast(),
            cursor.p(),
        );
        *control.m() =
            self.graph().new_node_with_input_count(self.common().call(call_descriptor), cursor, inputs.cast(), false);
        *effect.m() = *control;
        *effect
    }

    pub unsafe fn build_property_load(
        &self,
        lookup_start_object: Ptr<Node>,
        receiver: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        mut effect: Ptr<Node>,
        mut control: Ptr<Node>,
        name: NameRef,
        if_exceptions: Ptr<NodeVector>,
        access_info: Ptr<PropertyAccessInfo>,
        source: Ptr<FeedbackSource>,
    ) -> optional_3<ValueEffectControl> {
        // Determine actual holder and perform prototype chain checks.
        let holder = access_info.holder();
        if holder.has_value() && !access_info.has_dictionary_holder() {
            self.dependencies().depend_on_stable_prototype_chains(
                access_info.lookup_start_object_maps(),
                WhereToStart::StartAtPrototype,
                OptionalJSObjectRef::from_ref_js_object_ref(holder.value()),
            );
        }
        // Generate the actual property access.
        let value: Ptr<Node>;
        if access_info.is_not_found() {
            value = self.jsgraph().undefined_constant().to_node_ptr();
        } else if access_info.is_fast_accessor_constant() || access_info.is_dictionary_proto_accessor_constant() {
            let receiver_mode: ConvertReceiverMode = if receiver == lookup_start_object {
                ConvertReceiverMode::NotNullOrUndefined
            } else {
                ConvertReceiverMode::Any
            };
            value = self.inline_property_getter_call(
                receiver,
                receiver_mode,
                lookup_start_object,
                context,
                frame_state,
                effect.p(),
                control.p(),
                if_exceptions,
                access_info,
            );
        } else if access_info.is_module_export() {
            let cell = self.jsgraph().constant_no_hole_object_ref(
                access_info.constant().value_object_ref().as_cell().base.base,
                self.broker(),
            );
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_cell_value())),
                cell,
                effect,
                control,
            );
            value = effect;
        } else if access_info.is_string_length() {
            rt::dcheck!(receiver == lookup_start_object);
            value = self.graph().new_node_with_node(self.simplified().string_length(), receiver);
        } else if access_info.is_string_wrapper_length() {
            value = self.graph().new_node_with_node(self.simplified().string_wrapper_length(), lookup_start_object);
        } else if access_info.is_typed_array_length() {
            if receiver != lookup_start_object {
                // We're accessing the TypedArray length via a prototype (a TypedArray
                // object in the prototype chain, objects below it not having a "length"
                // property, reading via super.length). That will throw a type_error.
                control = self.graph().new_node_with_7_nodes(
                    self.javascript().call_runtime_with_arity(
                        FunctionId::ThrowTypeError,
                        3,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    ),
                    self.jsgraph().constant_no_hole(MessageTemplate::IncompatibleMethodReceiver as i32 as f64),
                    self.jsgraph()
                        .heap_constant_no_hole(Handle_2::from_handle(self.factory().typed_array_length_string())),
                    receiver,
                    context,
                    frame_state,
                    effect,
                    control,
                );
                effect = control;
                value = effect;
                // Remember to rewire the if_exception edge if this is inside a try-block.
                if !if_exceptions.is_null() {
                    // Create the appropriate IfException/IfSuccess projections.
                    let if_exception =
                        self.graph().new_node_with_2_nodes(self.common().if_exception(), control, effect);
                    let if_success = self.graph().new_node_with_node(self.common().if_success(), control);
                    if_exceptions.push_back_copy(if_exception.p());
                    control = if_success;
                }
            } else {
                let maps = access_info.lookup_start_object_maps();
                // DCHECK_EQ(maps.size(), 1);
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified().typed_array_length(maps.index(0).elements_kind()),
                    lookup_start_object,
                    effect,
                    control,
                );
                value = effect;
            }
        } else {
            // DCHECK(access_info.IsDataField() || access_info.is_fast_data_constant() ||
            //     access_info.is_dictionary_proto_data_constant() || access_info.is_dictionary_data_field());
            let access_builder = PropertyAccessBuilder::new(self.jsgraph(), self.broker());
            if access_info.is_dictionary_proto_data_constant() {
                let maybe_value = access_builder.fold_load_dict_prototype_constant(access_info);
                if !maybe_value.to_bool() {
                    return optional_3::new();
                }
                value = *maybe_value.value_mut();
            } else if access_info.is_dictionary_data_field() {
                value = access_builder.build_load_dictionary_field(
                    name,
                    access_info,
                    lookup_start_object,
                    receiver,
                    effect.p(),
                    control.p(),
                    source,
                    context,
                    frame_state,
                );
                if !if_exceptions.is_null() {
                    let if_exception =
                        self.graph().new_node_with_2_nodes(self.common().if_exception(), effect, control);
                    let if_success = self.graph().new_node_with_node(self.common().if_success(), control);
                    if_exceptions.push_back_copy(if_exception.p());
                    control = if_success;
                }
            } else {
                value = access_builder.build_load_data_field(
                    name,
                    access_info,
                    lookup_start_object,
                    effect.p(),
                    control.p(),
                );
            }
        }
        if !value.is_null() {
            return optional_3::from_value_4(Ptr::to(&mut ValueEffectControl::new(value, effect, control)));
        }
        optional_3::new()
    }

    pub unsafe fn build_property_test(
        &self,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        access_info: Ptr<PropertyAccessInfo>,
    ) -> ValueEffectControl {
        // TODO(v8:11457) Support property tests for dictionary mode protoypes.
        rt::dcheck!(!access_info.has_dictionary_holder());
        // Determine actual holder and perform prototype chain checks.
        let holder = access_info.holder();
        if holder.has_value() {
            self.dependencies().depend_on_stable_prototype_chains(
                access_info.lookup_start_object_maps(),
                WhereToStart::StartAtPrototype,
                OptionalJSObjectRef::from_ref_js_object_ref(holder.value()),
            );
        }
        ValueEffectControl::new(
            self.jsgraph().boolean_constant(!access_info.is_not_found()).to_node_ptr(),
            effect,
            control,
        )
    }

    /// Construct the appropriate subgraph for property access. Return {} if the
    /// property access couldn't be built.
    pub unsafe fn build_property_access(
        &self,
        lookup_start_object: Ptr<Node>,
        receiver: Ptr<Node>,
        value: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        name: NameRef,
        if_exceptions: Ptr<NodeVector>,
        access_info: Ptr<PropertyAccessInfo>,
        access_mode: AccessMode,
        source: Ptr<FeedbackSource>,
    ) -> optional_3<ValueEffectControl> {
        match access_mode {
            AccessMode::Load => self.build_property_load(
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
            ),
            // DCHECK_EQ(receiver, lookup_start_object);
            // DCHECK_EQ(receiver, lookup_start_object);
            AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define => self.build_property_store(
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
            ),
            AccessMode::Has => {
                optional_3::from_value_4(Ptr::to(&mut self.build_property_test(effect, control, access_info)))
            }
        }
    }

    pub unsafe fn build_property_store(
        &self,
        receiver: Ptr<Node>,
        mut value: Ptr<Node>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
        mut effect: Ptr<Node>,
        mut control: Ptr<Node>,
        name: NameRef,
        if_exceptions: Ptr<NodeVector>,
        access_info: Ptr<PropertyAccessInfo>,
        access_mode: AccessMode,
    ) -> optional_3<ValueEffectControl> {
        // Determine actual holder and perform prototype chain checks.
        let holder = access_info.holder();
        if holder.has_value() {
            rt::dcheck!(!matches!(access_mode, AccessMode::StoreInLiteral));
            rt::dcheck!(!matches!(access_mode, AccessMode::Define));
            self.dependencies().depend_on_stable_prototype_chains(
                access_info.lookup_start_object_maps(),
                WhereToStart::StartAtPrototype,
                OptionalJSObjectRef::from_ref_js_object_ref(holder.value()),
            );
        }
        rt::dcheck!(!access_info.is_not_found());
        // Generate the actual property access.
        if access_info.is_fast_accessor_constant() {
            self.inline_property_setter_call(
                receiver,
                value,
                context,
                frame_state,
                effect.p(),
                control.p(),
                if_exceptions,
                access_info,
            );
        } else {
            // DCHECK(access_info.IsDataField() || access_info.is_fast_data_constant());
            rt::dcheck!(matches!(access_mode, AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define));
            let field_index = access_info.field_index();
            let field_type = access_info.field_type();
            let field_representation =
                PropertyAccessBuilder::convert_representation(access_info.field_representation());
            let mut storage = receiver;
            if !field_index.is_inobject() {
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified()
                        .load_field(Ptr::to(&mut AccessBuilder::for_js_object_properties_or_hash_known_pointer())),
                    storage,
                    effect,
                    control,
                );
                storage = effect;
            }
            // AccessMode::StoreInLiteral (from define_named_own_property_in_literal and
            // define_keyed_own_property_in_literal) may store to an existing
            // is_fast_data_constant() field without deoptimizing because the receiver is a
            // freshly created, unescaped literal object: representation and FieldType
            // checks are still emitted below, Double fields have a fresh HeapNumber box
            // per literal instance, and LoadElimination::reduce_store_field kills any
            // previously recorded kConst value on the literal when is_store_in_literal
            // is true.
            if access_info.is_fast_data_constant()
                && !matches!(access_mode, AccessMode::StoreInLiteral)
                && !access_info.has_transition_map()
            {
                let deoptimize = self.graph().new_node_node_node_operator(
                    self.simplified().check_if(DeoptimizeReason::StoreToConstant, Ptr::to(&mut FeedbackSource::new())),
                    self.jsgraph().false_constant(),
                    effect,
                    control,
                );
                return optional_3::from_value_4(Ptr::to(&mut ValueEffectControl::new(
                    self.jsgraph().undefined_constant().to_node_ptr(),
                    deoptimize,
                    control,
                )));
            }
            rt::local!(
                field_access = FieldAccess::construct(
                    BaseTaggedness::TaggedBase,
                    field_index.offset(),
                    MaybeHandle::from_handle(name.object()),
                    OptionalMapRef::new(),
                    field_type,
                    MachineType::TypeForRepresentation(field_representation, true),
                    WriteBarrierKind::FullWriteBarrier,
                    c"BuildPropertyStore".p(),
                    access_info.get_const_field_info(),
                    matches!(access_mode, AccessMode::StoreInLiteral),
                    EXTERNAL_POINTER_NULL_TAG,
                    TRUSTED_POINTER_NULL_TAG,
                    false,
                    false,
                    SharedFlag::new(false)
                )
            );
            match field_representation {
                MachineRepresentation::Float64 => {
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified().check_number(Ptr::to(&mut FeedbackSource::new())),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                    if access_info.has_transition_map() {
                        // Allocate a HeapNumber for the new property.
                        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
                        a.allocate(size_of::<HeapNumber>() as i32, AllocationType::Young, Type::other_internal());
                        a.store_object_ref(
                            Ptr::to(&mut AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                SharedFlag::new(false),
                            )),
                            self.broker().heap_number_map().base.base,
                        );
                        let mut value_field_access = AccessBuilder::for_heap_number_value();
                        value_field_access.const_field_info = field_access.const_field_info;
                        a.store(value_field_access.p(), value);
                        effect = a.finish();
                        value = effect;
                        field_access.m().type_ = Type::any();
                        field_access.m().machine_type = MachineType::TaggedPointer();
                        field_access.m().write_barrier_kind = WriteBarrierKind::PointerWriteBarrier;
                    } else {
                        // We just store directly to the HeapNumber.
                        rt::local!(
                            storage_access = FieldAccess::construct(
                                BaseTaggedness::TaggedBase,
                                field_index.offset(),
                                MaybeHandle::from_handle(name.object()),
                                OptionalMapRef::new(),
                                Type::other_internal(),
                                MachineType::TaggedPointer(),
                                WriteBarrierKind::PointerWriteBarrier,
                                c"BuildPropertyStore".p(),
                                access_info.get_const_field_info(),
                                matches!(access_mode, AccessMode::StoreInLiteral),
                                EXTERNAL_POINTER_NULL_TAG,
                                TRUSTED_POINTER_NULL_TAG,
                                false,
                                false,
                                SharedFlag::new(false)
                            )
                        );
                        effect = self.graph().new_node_with_3_nodes(
                            self.simplified().load_field(storage_access),
                            storage,
                            effect,
                            control,
                        );
                        storage = effect;
                        let mut value_field_access = AccessBuilder::for_heap_number_value();
                        value_field_access.const_field_info = field_access.const_field_info;
                        value_field_access.is_store_in_literal = field_access.is_store_in_literal;
                        *field_access.m() = value_field_access;
                    }
                }
                MachineRepresentation::TaggedSigned
                | MachineRepresentation::TaggedPointer
                | MachineRepresentation::Tagged => {
                    if matches!(field_representation, MachineRepresentation::TaggedSigned) {
                        effect = self.graph().new_node_with_3_nodes(
                            self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        field_access.m().write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                    } else if matches!(field_representation, MachineRepresentation::TaggedPointer) {
                        let field_map = access_info.field_map();
                        if field_map.has_value() {
                            // Emit a map check for the value.
                            effect = self.graph().new_node_with_3_nodes(
                                self.simplified().check_maps(
                                    CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                                    ZoneCompactSet::<MapRef>::with_handle(field_map.deref()),
                                    Ptr::to(&mut FeedbackSource::new()),
                                ),
                                value,
                                effect,
                                control,
                            );
                        } else {
                            // Ensure that {value} is a HeapObject.
                            effect = self.graph().new_node_with_3_nodes(
                                self.simplified().check_heap_object(),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                        field_access.m().write_barrier_kind = WriteBarrierKind::PointerWriteBarrier;
                        // DCHECK(field_representation == MachineRepresentation::Tagged);
                    }
                }
                MachineRepresentation::None
                | MachineRepresentation::Bit
                | MachineRepresentation::CompressedPointer
                | MachineRepresentation::Compressed
                | MachineRepresentation::ProtectedPointer
                | MachineRepresentation::TrustedPointer
                | MachineRepresentation::SandboxedPointer
                | MachineRepresentation::Word8
                | MachineRepresentation::Word16
                | MachineRepresentation::Word32
                | MachineRepresentation::Word64
                | MachineRepresentation::Float16
                | MachineRepresentation::Float32
                | MachineRepresentation::Simd128
                | MachineRepresentation::Simd256
                | MachineRepresentation::MapWord
                | MachineRepresentation::Float16RawBits => {
                    unreachable!();
                }
            }
            // Check if we need to perform a transitioning store.
            let transition_map = access_info.transition_map();
            if transition_map.has_value() {
                // Check if we need to grow the properties backing store
                // with this transitioning store.
                let transition_map_ref = transition_map.value();
                let back_pointer = transition_map_ref.get_back_pointer(self.broker());
                if !back_pointer.has_value() {
                    return optional_3::from_nullopt_t(NULLOPT);
                }
                let original_map = Ptr::to(&mut back_pointer.arrow()).arrow().as_map();
                if !field_index.is_inobject() {
                    // If slack tracking ends after this compilation started but before it's
                    // finished, then we could {original_map} could be out-of-sync with
                    // {transition_map_ref}. In particular, its unused_property_fields could
                    // be non-zero, which would lead us to not extend the property backing
                    // store, while the underlying Map has actually zero
                    // unused_property_fields. Thus, we install a dependency on {orininal_map}
                    // now, so that if such a situation happens, we'll throw away the code.
                    self.dependencies().depend_on_no_slack_tracking_change(original_map);
                }
                if original_map.unused_property_fields() == 0 {
                    rt::dcheck!(!field_index.is_inobject());
                    // Reallocate the properties {storage}.
                    effect = self.build_extend_properties_backing_store(original_map, storage, effect, control);
                    storage = effect;
                    // Perform the actual store.
                    effect = self.graph().new_node_with_4_nodes(
                        self.simplified().store_field(field_access, true),
                        storage,
                        value,
                        effect,
                        control,
                    );
                    // Atomically switch to the new properties below.
                    *field_access.m() = AccessBuilder::for_js_object_properties_or_hash_known_pointer();
                    value = storage;
                    storage = receiver;
                }
                effect = self
                    .graph()
                    .new_node_with_node(self.common().begin_region(RegionObservability::Observable), effect);
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().store_field(field_access, true),
                    storage,
                    value,
                    effect,
                    control,
                );
                // We store the map only at the end of the transition to avoid a potential
                // race with background threads: a background thread could otherwise read
                // a map, then try to read the new field based on this map, but this field
                // hasn't been written yet.
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().store_field(
                        Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
                        true,
                    ),
                    receiver,
                    self.jsgraph().constant_no_hole_object_ref(transition_map_ref.base.base, self.broker()),
                    effect,
                    control,
                );
                effect = self.graph().new_node_node_operator_t_node(
                    self.common().finish_region(),
                    self.jsgraph().undefined_constant(),
                    effect,
                );
            } else {
                // Regular non-transitioning field store.
                let maybe_initializing_store = matches!(access_mode, AccessMode::StoreInLiteral | AccessMode::Define);
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().store_field(field_access, true),
                    storage,
                    value,
                    effect,
                    control,
                );
                if maybe_initializing_store && access_info.field_representation().is_double() {
                    effect = self.graph().new_node_with_4_nodes(
                        self.simplified().store_field(
                            Ptr::to(&mut AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                SharedFlag::new(false),
                            )),
                            true,
                        ),
                        storage,
                        self.jsgraph()
                            .constant_no_hole_object_ref(self.broker().heap_number_map().base.base, self.broker()),
                        effect,
                        control,
                    );
                }
            }
        }
        optional_3::from_value_4(Ptr::to(&mut ValueEffectControl::new(value, effect, control)))
    }

    pub unsafe fn reduce_js_define_keyed_own_property_in_literal(&self, node: Ptr<Node>) -> Reduction {
        let n = JSDefineKeyedOwnPropertyInLiteralNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        let mflags = NumberMatcher::new(n.flags().to_node_ptr());
        check!(
            ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&mflags),
            c"mflags.HasResolvedValue()"
        );
        let cflags =
            DefineKeyedOwnPropertyInLiteralFlags::with_mask(rt::f64_to_i32(*ValueMatcher::<
                f64,
                { IrOpcodeValue::NumberConstant as u32 },
            >::resolved_value(&mflags)));
        if bitand_4(cflags, DefineKeyedOwnPropertyInLiteralFlag::SetFunctionName).to_mask_type() != 0 {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            n.name().to_node_ptr(),
            OptionalNameRef::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::StoreInLiteral,
        )
    }

    pub unsafe fn reduce_js_store_in_array_literal(&self, node: Ptr<Node>) -> Reduction {
        let n = JSStoreInArrayLiteralNode::new(node);
        let p = n.parameters();
        if !p.feedback().is_valid() {
            return Reducer::no_change();
        }
        self.reduce_property_access(
            node,
            n.index().to_node_ptr(),
            OptionalNameRef::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            Ptr::to(&mut { *p.feedback() }),
            AccessMode::StoreInLiteral,
        )
    }

    pub unsafe fn reduce_js_to_object(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSToObject));
        let receiver = NodeProperties::get_value_input(node, 0);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        rt::object!(inference = MapInference::construct(self.broker(), receiver, effect));
        if !inference.have_maps() || !inference.all_of_instance_types_are_js_receiver() {
            return Reducer::no_change();
        }
        self.replace_with_value(node, receiver, effect.to_node_ptr(), Ptr::null());
        AdvancedReducer::replace(receiver)
    }

    pub unsafe fn build_prototype_proxy_element_access(
        &self,
        receiver: Ptr<Node>,
        mut index: Ptr<Node>,
        mut value: Ptr<Node>,
        mut effect: Ptr<Node>,
        mut control: Ptr<Node>,
        context: Ptr<Node>,
        access_info: Ptr<ElementAccessInfo>,
        language_mode: LanguageMode,
        keyed_mode: Ptr<KeyedAccessMode>,
        if_exceptions: Ptr<NodeVector>,
        frame_state: Ptr<Node>,
    ) -> ValueEffectControl {
        let call_target =
            self.jsgraph().constant_no_hole_object_ref(access_info.accessor().value_object_ref(), self.broker());
        let proxy_target =
            self.jsgraph().constant_no_hole_object_ref(access_info.target().value_object_ref(), self.broker());
        let feedback = self.jsgraph().undefined_constant().to_node_ptr();
        let call_receiver = self.jsgraph().undefined_constant().to_node_ptr();
        let receiver_mode = ConvertReceiverMode::NullOrUndefined;
        // If the Wasm function takes the index as an {externref}, it can observe
        // its type, so for spec compliance we must ensure that it shows up as a
        // string. We could consider emitting a toString conversion, but deopting
        // is probably good enough in practice.
        if access_info.string_keys() {
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                index,
                effect,
                control,
            );
            index = effect;
        } else {
            effect = self.graph().new_node_with_4_nodes(
                self.simplified().check_bounds(
                    Ptr::to(&mut FeedbackSource::new()),
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                ),
                index,
                self.jsgraph().constant_no_hole(MAX_INT as f64),
                effect,
                control,
            );
            index = effect;
        }
        // The fast path omits trap-result checks thanks to
        // object_is_suitable_proxy_target, but if the trap mutates a stable-map target
        // (or otherwise triggers a lazy deopt), the continuation must run the spec's
        // post-trap checks.
        let mut call: Ptr<Node> = Ptr::null();
        if matches!(keyed_mode.access_mode(), AccessMode::Load) {
            let mut lazy_deopt_parameters: [Ptr<Node>; 2] = [proxy_target, index];
            let call_frame_state = create_stub_builtin_continuation_frame_state(
                self.jsgraph(),
                builtin::ProxyGetPropertyTrapResultLazyDeoptContinuation,
                context,
                lazy_deopt_parameters.p().cast(),
                arraysize_2!(lazy_deopt_parameters),
                frame_state,
                ContinuationFrameStateMode::LAZY,
                Ptr::null(),
            )
            .to_node_ptr();
            // Parameters of the "get" trap: target, name, original receiver.
            // TF "internal" parameters:
            control = self.graph().new_node_with_10_nodes(
                self.jsgraph().javascript().call(
                    JSCallOrConstructNode::arity_for_argc(3) as usize,
                    Ptr::to(&mut CallFrequency::new()),
                    Ptr::to(&mut FeedbackSource::new()),
                    receiver_mode,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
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
        } else {
            rt::dcheck!(matches!(keyed_mode.access_mode(), AccessMode::Store));
            let language_mode_smi = self.jsgraph().smi_constant(language_mode as i32);
            let mut lazy_deopt_parameters: [Ptr<Node>; 4] = [proxy_target, index, value, language_mode_smi];
            let call_frame_state = create_stub_builtin_continuation_frame_state(
                self.jsgraph(),
                builtin::ProxySetPropertyTrapResultLazyDeoptContinuation,
                context,
                lazy_deopt_parameters.p().cast(),
                arraysize_2!(lazy_deopt_parameters),
                frame_state,
                ContinuationFrameStateMode::LAZY,
                Ptr::null(),
            )
            .to_node_ptr();
            // Parameters of the "set" trap: target, name, value, original receiver.
            // TF "internal" parameters:
            control = self.graph().new_node_with_11_nodes(
                self.jsgraph().javascript().call(
                    JSCallOrConstructNode::arity_for_argc(4) as usize,
                    Ptr::to(&mut CallFrequency::new()),
                    Ptr::to(&mut FeedbackSource::new()),
                    receiver_mode,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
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
        if !if_exceptions.is_null() {
            if_exceptions.push_back(Ptr::to(&mut self.graph().new_node_with_2_nodes(
                self.common().if_exception(),
                effect,
                control,
            )));
            control = self.graph().new_node_with_node(self.common().if_success(), control);
        }
        if matches!(keyed_mode.access_mode(), AccessMode::Store) && matches!(language_mode, LanguageMode::Strict) {
            // In strict mode we have to throw if the trap returned a false-ish value:
            //     if (ToBoolean(trap_result) == false) { throw; }
            rt::dcheck!(!call.is_null());
            let to_bool = self.graph().new_node_with_node(self.simplified().to_boolean(), call);
            let check =
                self.graph().new_node(self.simplified().reference_equal(), to_bool, self.jsgraph().false_constant());
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::False, BranchSemantics::Unspecified),
                check,
                control,
            );
            control = self.graph().new_node_with_node(self.common().if_true(), branch);
            let call_runtime = self.graph().new_node_with_7_nodes(
                self.javascript().call_runtime_with_arity(
                    FunctionId::ThrowTypeError,
                    3,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                ),
                self.jsgraph().constant_no_hole(MessageTemplate::ProxyTrapReturnedFalsishFor as i32 as f64),
                self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(self.factory().set_string_2())),
                index,
                context,
                frame_state,
                effect,
                control,
            );
            if !if_exceptions.is_null() {
                if_exceptions.push_back(Ptr::to(&mut self.graph().new_node_with_2_nodes(
                    self.common().if_exception(),
                    call_runtime,
                    call_runtime,
                )));
                control = self.graph().new_node_with_node(self.common().if_success(), call_runtime);
            }
            let throw_node = self.graph().new_node_with_2_nodes(self.common().throw(), call_runtime, control);
            self.merge_control_to_end(self.graph(), self.common(), throw_node);
            control = self.graph().new_node_with_node(self.common().if_false(), branch);
        }
        ValueEffectControl::new(value, effect, control)
    }

    /// Construct the appropriate subgraph for element access.
    pub unsafe fn build_element_access(
        &self,
        receiver: Ptr<Node>,
        mut index: Ptr<Node>,
        mut value: Ptr<Node>,
        mut effect: Ptr<Node>,
        mut control: Ptr<Node>,
        context: Ptr<Node>,
        access_info: Ptr<ElementAccessInfo>,
        language_mode: LanguageMode,
        keyed_mode: Ptr<KeyedAccessMode>,
        if_exceptions: Ptr<NodeVector>,
        frame_state: Ptr<Node>,
    ) -> ValueEffectControl {
        // TODO(bmeurer): We currently specialize based on elements kind. We should
        // also be able to properly support strings and other JSObjects here.
        let elements_kind = access_info.elements_kind();
        let receiver_maps = access_info.lookup_start_object_maps();
        if access_info.is_proxy_on_prototype() {
            // DCHECK_EQ(receiver_maps.size(), 1);
            // DCHECK(receiver_maps.front().is_any_wasm_object_map());
            return self.build_prototype_proxy_element_access(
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
        rt::dcheck!(!matches!(elements_kind, ElementsKind::NO_ELEMENTS));
        if is_typed_array_elements_kind(elements_kind) || is_rab_gsab_typed_array_elements_kind(elements_kind) {
            return self.build_element_access_for_typed_array_or_rab_gsab_typed_array(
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
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_object_elements())),
            receiver,
            effect,
            control,
        );
        let mut elements = effect;
        // Don't try to store to a copy-on-write backing store (unless supported by
        // the store mode).
        if is_any_store(keyed_mode.access_mode())
            && is_smi_or_object_elements_kind(elements_kind)
            && !store_mode_handles_cow(keyed_mode.store_mode())
        {
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_maps(
                    CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(self.broker().fixed_array_map()),
                    Ptr::to(&mut FeedbackSource::new()),
                ),
                elements,
                effect,
                control,
            );
        }
        // Check if the {receiver} is a JSArray.
        let receiver_is_jsarray = has_only_js_array_maps(self.broker(), receiver_maps);
        // Load the length of the {receiver}.
        effect = if receiver_is_jsarray {
            self.graph().new_node_with_3_nodes(
                self.simplified()
                    .load_field(Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(elements_kind))),
                receiver,
                effect,
                control,
            )
        } else {
            self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy())),
                elements,
                effect,
                control,
            )
        };
        let length = effect;
        // Check if we might need to grow the {elements} backing store.
        if keyed_mode.is_store() && store_mode_can_grow(keyed_mode.store_mode()) {
            // For growing stores we validate the {index} below.
        } else if keyed_mode.is_load()
            && load_mode_handles_oob(keyed_mode.load_mode())
            && self.can_treat_hole_as_undefined(receiver_maps)
        {
            // Check that the {index} is a valid array index, we do the actual
            // bounds check below and just skip the store below if it's out of
            // bounds for the {receiver}.
            effect = self.graph().new_node_with_4_nodes(
                self.simplified().check_bounds(
                    Ptr::to(&mut FeedbackSource::new()),
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                ),
                index,
                self.jsgraph().constant_no_hole(Smi::MAX_VALUE as f64),
                effect,
                control,
            );
            index = effect;
        } else {
            // Check that the {index} is in the valid range for the {receiver}.
            effect = self.graph().new_node_with_4_nodes(
                self.simplified().check_bounds(
                    Ptr::to(&mut FeedbackSource::new()),
                    BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                ),
                index,
                length,
                effect,
                control,
            );
            index = effect;
        }
        // Compute the element access.
        let mut element_type = Type::non_internal();
        let mut element_machine_type = MachineType::AnyTagged();
        if is_double_elements_kind(elements_kind) {
            element_type = Type::number();
            if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                element_type = Type::union_(element_type, Type::undefined(), self.graph().zone());
            }
            element_machine_type = MachineType::Float64();
        } else if is_smi_elements_kind(elements_kind) {
            element_type = Type::signed_small();
            element_machine_type = MachineType::TaggedSigned();
        }
        let mut element_access = ElementAccess::new(
            BaseTaggedness::TaggedBase,
            FixedArray::offset_of_data_start_fixed_array(),
            element_type,
            element_machine_type,
            WriteBarrierKind::FullWriteBarrier,
        );
        // Access the actual element.
        if matches!(keyed_mode.access_mode(), AccessMode::Load) {
            // Compute the real element access type, which includes the hole in case
            // of holey backing stores.
            if is_holey_elements_kind(elements_kind) {
                element_access.type_ = Type::union_(element_type, Type::hole(), self.graph().zone());
            }
            if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                element_access.machine_type = MachineType::AnyTagged();
            }
            // Check if we can return undefined for out-of-bounds loads.
            if load_mode_handles_oob(keyed_mode.load_mode()) && self.can_treat_hole_as_undefined(receiver_maps) {
                let check = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, length);
                let branch = self.graph().new_node_with_2_nodes(
                    self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
                    check,
                    control,
                );
                let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                let mut etrue = effect;
                // Do a real bounds check against {length}. This is in order to
                // protect against a potential typer bug leading to the elimination of
                // the number_less_than above.
                if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                    etrue = self.graph().new_node_with_4_nodes(
                        self.simplified().check_bounds(
                            Ptr::to(&mut FeedbackSource::new()),
                            bitor(
                                check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                                check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                            ),
                        ),
                        index,
                        length,
                        etrue,
                        if_true,
                    );
                    index = etrue;
                }
                // Perform the actual load
                etrue = self.graph().new_node_with_4_nodes(
                    self.simplified().load_element(element_access.p()),
                    elements,
                    index,
                    etrue,
                    if_true,
                );
                let mut vtrue = etrue;
                // Handle loading from holey backing stores correctly by mapping
                // the hole to undefined.
                if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                    // Turn the hole into undefined.
                    vtrue =
                        self.graph().new_node_with_node(self.simplified().convert_tagged_hole_to_undefined(), vtrue);
                } else if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                    // Return the signaling NaN hole directly if all uses are
                    // truncating.
                    if load_mode_handles_holes(keyed_mode.load_mode()) {
                        vtrue = self.graph().new_node_with_node(
                            self.simplified().change_float64_or_undefined_or_hole_to_tagged(),
                            vtrue,
                        );
                    } else {
                        etrue = self.graph().new_node_with_3_nodes(
                            self.simplified().check_float64_hole(
                                CheckFloat64HoleMode::AllowReturnHole,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            vtrue,
                            etrue,
                            if_true,
                        );
                        vtrue = etrue;
                    }
                }
                let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                let mut efalse = effect;
                // Materialize undefined for out-of-bounds loads.
                let vfalse = self.jsgraph().undefined_constant().to_node_ptr();
                control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
                effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
                value = self.graph().new_node_with_3_nodes(
                    self.common().phi(MachineRepresentation::Tagged, 2),
                    vtrue,
                    vfalse,
                    control,
                );
            } else {
                // Perform the actual load.
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().load_element(element_access.p()),
                    elements,
                    index,
                    effect,
                    control,
                );
                value = effect;
                // Handle loading from holey backing stores correctly, by either mapping
                // the hole to undefined if possible, or deoptimizing otherwise.
                if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                    // Check if we are allowed to turn the hole into undefined.
                    if self.can_treat_hole_as_undefined(receiver_maps) {
                        // Turn the hole into undefined.
                        value = self
                            .graph()
                            .new_node_with_node(self.simplified().convert_tagged_hole_to_undefined(), value);
                    } else {
                        // Bailout if we see the hole.
                        effect = self.graph().new_node_with_3_nodes(
                            self.simplified().check_not_tagged_hole(),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                } else if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                    // Perform the hole check on the result.
                    // Check if we are allowed to return the hole directly.
                    if self.can_treat_hole_as_undefined(receiver_maps) {
                        if load_mode_handles_holes(keyed_mode.load_mode()) {
                            // Return the signaling NaN hole directly if all uses are
                            // truncating.

                            value = self.graph().new_node_with_node(
                                self.simplified().change_float64_or_undefined_or_hole_to_tagged(),
                                value,
                            );
                        } else {
                            effect = self.graph().new_node_with_3_nodes(
                                self.simplified().check_float64_hole(
                                    CheckFloat64HoleMode::AllowReturnHole,
                                    Ptr::to(&mut FeedbackSource::new()),
                                ),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                    } else {
                        effect = self.graph().new_node_with_3_nodes(
                            self.simplified().check_float64_hole(
                                CheckFloat64HoleMode::NeverReturnHole,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                }
            }
        } else if matches!(keyed_mode.access_mode(), AccessMode::Has) {
            // For packed arrays with NoElementsProctector valid, a bound check
            // is equivalent to has_property.
            effect = self.graph().new_node_with_4_nodes(
                self.simplified().speculative_number_less_than(NumberOperationHint::SignedSmall),
                index,
                length,
                effect,
                control,
            );
            value = effect;
            if is_holey_elements_kind(elements_kind) {
                // If the index is in bounds, do a load and hole check.

                let branch = self.graph().new_node_with_2_nodes(
                    self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                    value,
                    control,
                );
                let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                let mut efalse = effect;
                let vfalse = self.jsgraph().false_constant().to_node_ptr();
                element_access.type_ = Type::union_(element_type, Type::hole(), self.graph().zone());
                if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                    element_access.machine_type = MachineType::AnyTagged();
                }
                let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                let mut etrue = effect;
                etrue = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        Ptr::to(&mut FeedbackSource::new()),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    length,
                    etrue,
                    if_true,
                );
                let checked = etrue;
                etrue = self.graph().new_node_with_4_nodes(
                    self.simplified().load_element(element_access.p()),
                    elements,
                    checked,
                    etrue,
                    if_true,
                );
                let element = etrue;
                let mut vtrue: Ptr<Node>;
                if self.can_treat_hole_as_undefined(receiver_maps) {
                    if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                        // Check if we are allowed to turn the hole into undefined.
                        // Turn the hole into undefined.
                        vtrue = self.graph().new_node(
                            self.simplified().reference_equal(),
                            element,
                            self.jsgraph().the_hole_constant(),
                        );
                    } else {
                        vtrue = self.graph().new_node_with_node(self.simplified().number_is_float64_hole(), element);
                    }
                    // has == !is_hole
                    vtrue = self.graph().new_node_with_node(self.simplified().boolean_not(), vtrue);
                } else {
                    if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                        // Bailout if we see the hole.
                        etrue = self.graph().new_node_with_3_nodes(
                            self.simplified().check_not_tagged_hole(),
                            element,
                            etrue,
                            if_true,
                        );
                    } else {
                        etrue = self.graph().new_node_with_3_nodes(
                            self.simplified().check_float64_hole(
                                CheckFloat64HoleMode::NeverReturnHole,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            element,
                            etrue,
                            if_true,
                        );
                    }
                    vtrue = self.jsgraph().true_constant().to_node_ptr();
                }
                control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
                effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
                value = self.graph().new_node_with_3_nodes(
                    self.common().phi(MachineRepresentation::Tagged, 2),
                    vtrue,
                    vfalse,
                    control,
                );
            }
        } else {
            rt::dcheck!(
                matches!(keyed_mode.access_mode(), AccessMode::Store)
                    || matches!(keyed_mode.access_mode(), AccessMode::StoreInLiteral)
                    || matches!(keyed_mode.access_mode(), AccessMode::Define)
            );
            if is_smi_elements_kind(elements_kind) {
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
                    value,
                    effect,
                    control,
                );
                value = effect;
            } else if is_double_elements_kind(elements_kind) {
                if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified().check_number_or_undefined(Ptr::to(&mut FeedbackSource::new())),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                    // Make sure we do not store signalling NaNs other than undefined.
                    value = self.graph().new_node_with_node(
                        self.simplified().number_silence_nan(SilenceNanMode::PreserveUndefined),
                        value,
                    );
                } else {
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified().check_number(Ptr::to(&mut FeedbackSource::new())),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                    // Make sure we do not store signalling NaNs into double arrays.
                    value = self.graph().new_node_with_node(
                        self.simplified().number_silence_nan(SilenceNanMode::SilenceUndefined),
                        value,
                    );
                }
            }
            // Ensure that copy-on-write backing store is writable.
            if is_smi_or_object_elements_kind(elements_kind)
                && matches!(keyed_mode.store_mode(), KeyedAccessStoreMode::HandleCOW)
            {
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().ensure_writable_fast_elements(),
                    receiver,
                    elements,
                    effect,
                    control,
                );
                elements = effect;
            } else if store_mode_can_grow(keyed_mode.store_mode()) {
                // Determine the length of the {elements} backing store.
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_fixed_array_length_legacy())),
                    elements,
                    effect,
                    control,
                );
                let elements_length = effect;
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
                let limit: Ptr<Node> = if is_holey_elements_kind(elements_kind) {
                    self.graph().new_node_with_2_nodes(
                        self.simplified().number_add(),
                        elements_length,
                        self.jsgraph().constant_no_hole(JSObject::MAX_GAP as f64),
                    )
                } else if receiver_is_jsarray {
                    self.graph().new_node(self.simplified().number_add(), length, self.jsgraph().one_constant())
                } else {
                    elements_length
                };
                effect = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        Ptr::to(&mut FeedbackSource::new()),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    limit,
                    effect,
                    control,
                );
                index = effect;
                // Grow {elements} backing store if necessary.
                let mode: GrowFastElementsMode = if is_double_elements_kind(elements_kind) {
                    GrowFastElementsMode::DoubleElements
                } else {
                    GrowFastElementsMode::SmiOrObjectElements
                };
                effect = self.graph().new_node_with_6_nodes(
                    self.simplified().maybe_grow_fast_elements(mode, Ptr::to(&mut FeedbackSource::new())),
                    receiver,
                    elements,
                    index,
                    elements_length,
                    effect,
                    control,
                );
                elements = effect;
                // If we didn't grow {elements}, it might still be COW, in which case we
                // copy it now.
                if is_smi_or_object_elements_kind(elements_kind)
                    && matches!(keyed_mode.store_mode(), KeyedAccessStoreMode::GrowAndHandleCOW)
                {
                    effect = self.graph().new_node_with_4_nodes(
                        self.simplified().ensure_writable_fast_elements(),
                        receiver,
                        elements,
                        effect,
                        control,
                    );
                    elements = effect;
                }
                // Also update the "length" property if {receiver} is a JSArray.
                if receiver_is_jsarray {
                    let check = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, length);
                    let branch = self.graph().new_node_with_2_nodes(
                        self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                        check,
                        control,
                    );
                    let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                    let mut etrue = effect;
                    // We don't need to do anything, the {index} is within
                    // the valid bounds for the JSArray {receiver}.
                    let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                    let mut efalse = effect;
                    // Update the JSArray::length field. Since this is observable,
                    // there must be no other check after this.
                    let new_length =
                        self.graph().new_node(self.simplified().number_add(), index, self.jsgraph().one_constant());
                    efalse = self.graph().new_node_with_4_nodes(
                        self.simplified().store_field(
                            Ptr::to(&mut AccessBuilder::for_js_array_length_with_elements_kind(elements_kind)),
                            true,
                        ),
                        receiver,
                        new_length,
                        efalse,
                        if_false,
                    );
                    control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
                    effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
                }
            }
            // Perform the actual element access.
            effect = self.graph().new_node_with_5_nodes(
                self.simplified().store_element(element_access.p()),
                elements,
                index,
                value,
                effect,
                control,
            );
        }
        ValueEffectControl::new(value, effect, control)
    }

    pub unsafe fn build_element_access_for_typed_array_or_rab_gsab_typed_array(
        &self,
        receiver: Ptr<Node>,
        mut index: Ptr<Node>,
        mut value: Ptr<Node>,
        mut effect: Ptr<Node>,
        mut control: Ptr<Node>,
        context: Ptr<Node>,
        elements_kind: ElementsKind,
        keyed_mode: Ptr<KeyedAccessMode>,
    ) -> ValueEffectControl {
        rt::dcheck!(
            is_typed_array_elements_kind(elements_kind) || is_rab_gsab_typed_array_elements_kind(elements_kind)
        );
        // AccessMode::Define is not handled here. Optimization should be skipped by
        // caller.
        rt::dcheck!(!matches!(keyed_mode.access_mode(), AccessMode::Define));
        let mut buffer_or_receiver = receiver;
        // Check if we can constant-fold information about the {receiver} (e.g.
        // for asm.js-like code patterns).
        let typed_array = get_typed_array_constant(self.broker(), receiver);
        // TODO(v8:11111): Add support for rab/gsab here.
        let length: Ptr<Node>;
        let base_pointer: Ptr<Node>;
        let external_pointer: Ptr<Node>;
        if typed_array.has_value() && !is_rab_gsab_typed_array_elements_kind(elements_kind) {
            if Ptr::to(&mut typed_array.arrow()).arrow().map(self.broker()).elements_kind() != elements_kind {
                // This case should never be reachable at runtime.
                rt::local!(assembler, JSGraphAssembler);
                {
                    let mut t = rt::room!(
                        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure
                    );
                    rt::temp!(
                        t_2,
                        optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>
                    );
                    assembler.construct(self.broker(), self.jsgraph, self.zone(), BranchSemantics::JS, {
                        t_2.p().construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure({
                            t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure { this_: self.p() };
                            t.p()
                        });
                        t_2.live()
                    }, false);
                }
                let _assembler = rt::guard(assembler);
                assembler.initialize_effect_control(effect, control);
                assembler.unreachable();
                self.release_effect_and_control_from_assembler(assembler);
                let dead = self.jsgraph.dead();
                return ValueEffectControl::new(dead, dead, dead);
            } else {
                length = self.jsgraph().constant_no_hole(
                    Ptr::to(&mut typed_array.arrow())
                        .arrow()
                        .byte_length()
                        .wrapping_shr(elements_kind_to_shift_size(elements_kind) as u32) as f64,
                );
                // DCHECK(!typed_array->is_on_heap());
                // Load the (known) data pointer for the {receiver} and set
                // {base_pointer} and {external_pointer} to the values that will allow
                // to generate typed element accesses using the known data pointer. The
                // data pointer might be invalid if the {buffer} was detached, so we
                // need to make sure that any access is properly guarded.
                base_pointer = self.jsgraph().zero_constant().to_node_ptr();
                external_pointer =
                    self.jsgraph().pointer_constant(Ptr::to(&mut typed_array.arrow()).arrow().data_ptr());
            }
        } else {
            // Load the {receiver}s length.
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t =
                    rt::room!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2);
                rt::temp!(t_2, optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>);
                assembler.construct(self.broker(), self.jsgraph, self.zone(), BranchSemantics::JS, {
                    t_2.p().construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2({
                        t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 { this_: self.p() };
                        t.p()
                    });
                    t_2.live()
                }, false);
            }
            let _assembler = rt::guard(assembler);
            assembler.initialize_effect_control(effect, control);
            {
                let mut t = rt::room!([ElementsKind; 1]);
                let a = TNode::<JSTypedArray>::unchecked_cast(receiver);
                rt::object!(
                    t_2 = SetElementsKind::construct_with_il(
                        initializer_list::<ElementsKind>::of({
                            t = [elements_kind];
                            t.p().raw()
                        }),
                        rt::zeroed!(less<ElementsKind>)
                    )
                );
                length = assembler.typed_array_length(a, t_2, TNode::unchecked_cast(context)).to_node_ptr();
            }
            pair { first: effect, second: control } = self.release_effect_and_control_from_assembler(assembler);
            // Load the base pointer for the {receiver}. This will always be Smi
            // zero unless we allow on-heap TypedArrays, which is only the case
            // for Chrome. Node and Electron both set this limit to 0. Setting
            // the base to Smi zero here allows the MachineLoweringReducer to
            // optimize away the tricky part of the access later.
            if JSTypedArray::MAX_SIZE_IN_HEAP == 0 {
                base_pointer = self.jsgraph().zero_constant().to_node_ptr();
            } else {
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_typed_array_base_pointer())),
                    receiver,
                    effect,
                    control,
                );
                base_pointer = effect;
            }
            // Load the external pointer for the {receiver}.
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_typed_array_external_pointer())),
                receiver,
                effect,
                control,
            );
            external_pointer = effect;
        }
        // See if we can skip the detaching check.
        let is_store = keyed_mode.is_store();
        let depend_on_detaching = self.dependencies().depend_on_array_buffer_detaching_protector();
        let depend_on_mutable: bool =
            if is_store { self.dependencies().depend_on_array_buffer_mutable_protector() } else { true };
        if !depend_on_mutable || !depend_on_detaching {
            // Load the buffer for the {receiver}.
            let buffer: Ptr<Node> = if typed_array.has_value() {
                self.jsgraph().constant_no_hole_object_ref(
                    Ptr::to(&mut typed_array.arrow()).arrow().buffer(self.broker()).base,
                    self.broker(),
                )
            } else {
                effect = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_view_buffer())),
                    receiver,
                    effect,
                    control,
                );
                effect
            };
            // Deopt if the {buffer} was detached or immutable.
            // Note: A detached buffer leads to megamorphic feedback.
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_js_array_buffer_bit_field())),
                buffer,
                effect,
                control,
            );
            let buffer_bit_field = effect;
            let mut check = self.graph().new_node(
                self.simplified().number_equal(),
                self.graph().new_node_with_2_nodes(
                    self.simplified().number_bitwise_and(),
                    buffer_bit_field,
                    self.jsgraph().constant_no_hole(JSArrayBuffer::not_valid_mask(if is_store {
                        TypedArrayAccessMode::Write
                    } else {
                        TypedArrayAccessMode::Read
                    }) as f64),
                ),
                self.jsgraph().zero_constant(),
            );
            effect = self.graph().new_node_with_3_nodes(
                self.simplified()
                    .check_if(DeoptimizeReason::ArrayBufferWasDetached, Ptr::to(&mut FeedbackSource::new())),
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
        let mut situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone;
        let mut check = TNode::<BoolT>::new();
        if (keyed_mode.is_load() && load_mode_handles_oob(keyed_mode.load_mode()))
            || (keyed_mode.is_store() && store_mode_ignores_type_array_oob(keyed_mode.store_mode()))
        {
            // Only check that the {index} is in signed_small range. We do the actual
            // bounds check below and just skip the property access if it's out of
            // bounds for the {receiver}.
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())),
                index,
                effect,
                control,
            );
            index = effect;
            let compare_length = TNode::<Boolean>::unchecked_cast(self.graph().new_node_with_2_nodes(
                self.simplified().number_less_than(),
                index,
                length,
            ));
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t =
                    rt::room!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3);
                rt::temp!(t_2, optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>);
                assembler.construct(self.broker(), self.jsgraph, self.zone(), BranchSemantics::JS, {
                    t_2.p().construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3({
                        t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 { this_: self.p() };
                        t.p()
                    });
                    t_2.live()
                }, false);
            }
            let _assembler = rt::guard(assembler);
            assembler.initialize_effect_control(effect, control);
            let check_less_than_length = assembler.enter_machine_graph::<BoolT, _>(compare_length, UseInfo::bool());
            let index_int32 = assembler
                .enter_machine_graph::<Int32T, _>(TNode::<Smi>::unchecked_cast(index), UseInfo::truncating_word32());
            let check_non_negative = assembler.int32_less_than_or_equal(
                SloppyTNode::new(assembler.int32_constant(0)),
                SloppyTNode::from_t_node(index_int32),
            );
            check = TNode::<BoolT>::unchecked_cast(
                assembler
                    .word32_and(
                        SloppyTNode::from_t_node_2(check_less_than_length),
                        SloppyTNode::from_t_node_2(check_non_negative),
                    )
                    .to_node_ptr(),
            );
            pair { first: effect, second: control } = self.release_effect_and_control_from_assembler(assembler);
            situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed;
        } else {
            // Check that the {index} is in the valid range for the {receiver}.
            effect = self.graph().new_node_with_4_nodes(
                self.simplified().check_bounds(
                    Ptr::to(&mut FeedbackSource::new()),
                    bitor(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO, check_bounds_flag::ALLOW64_BIT_BOUNDS),
                ),
                index,
                length,
                effect,
                control,
            );
            index = effect;
            situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone;
        }
        // Access the actual element.
        let external_array_type = get_array_type_from_elements_kind(elements_kind);
        match keyed_mode.access_mode() {
            AccessMode::Load => {
                // Check if we can return undefined for out-of-bounds loads.
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    // DCHECK_NE(check, nullptr);
                    let branch = self.graph().new_node_node_operator_t_node(
                        self.common().branch(BranchHint::True, BranchSemantics::Machine),
                        check,
                        control,
                    );
                    let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the number_less_than above.
                    if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                        etrue = self.graph().new_node_with_4_nodes(
                            self.simplified().check_bounds(
                                Ptr::to(&mut FeedbackSource::new()),
                                flags::bitor(
                                    bitor(
                                        check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                                        check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                                    ),
                                    check_bounds_flag::ALLOW64_BIT_BOUNDS,
                                ),
                            ),
                            index,
                            length,
                            etrue,
                            if_true,
                        );
                        index = etrue;
                    }
                    // Perform the actual load
                    etrue = self.graph().new_node_with_6_nodes(
                        self.simplified().load_typed_element(external_array_type.p()),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        etrue,
                        if_true,
                    );
                    let vtrue = etrue;
                    let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                    let efalse = effect;
                    // Materialize undefined for out-of-bounds loads.
                    let vfalse = self.jsgraph().undefined_constant().to_node_ptr();
                    control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
                    effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
                    value = self.graph().new_node_with_3_nodes(
                        self.common().phi(MachineRepresentation::Tagged, 2),
                        vtrue,
                        vfalse,
                        control,
                    );
                } else {
                    // Perform the actual load.
                    rt::dcheck!(matches!(
                        situation,
                        BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone
                    ));
                    effect = self.graph().new_node_with_6_nodes(
                        self.simplified().load_typed_element(external_array_type.p()),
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
            AccessMode::StoreInLiteral | AccessMode::Define => {
                unreachable!();
            }
            AccessMode::Store => {
                if external_array_type == EXTERNAL_BIGINT64_ARRAY || external_array_type == EXTERNAL_BIG_UINT64_ARRAY {
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified()
                            .speculative_to_bigint(BigIntOperationHint::BigInt, Ptr::to(&mut FeedbackSource::new())),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                } else {
                    // Ensure that the {value} is actually a Number or an Oddball,
                    // and truncate it to a Number appropriately.
                    // TODO(panq): Eliminate the deopt loop introduced by the speculation.
                    effect = self.graph().new_node_with_3_nodes(
                        self.simplified().speculative_to_number(
                            NumberOperationHint::NumberOrOddball,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                }
                // Introduce the appropriate truncation for {value}. Currently we
                // only need to do this for ClamedUint8Array {receiver}s, as the
                // other truncations are implicit in the store_typed_element, but we
                // might want to change that at some point.
                if external_array_type == EXTERNAL_UINT8_CLAMPED_ARRAY {
                    value = self.graph().new_node_with_node(self.simplified().number_to_uint8_clamped(), value);
                }
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    // We have to detect OOB stores and handle them without deopt (by
                    // simply not performing them).
                    // DCHECK_NE(check, nullptr);
                    let branch = self.graph().new_node_node_operator_t_node(
                        self.common().branch(BranchHint::True, BranchSemantics::Machine),
                        check,
                        control,
                    );
                    let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the number_less_than above.
                    if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                        etrue = self.graph().new_node_with_4_nodes(
                            self.simplified().check_bounds(
                                Ptr::to(&mut FeedbackSource::new()),
                                flags::bitor(
                                    bitor(
                                        check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                                        check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                                    ),
                                    check_bounds_flag::ALLOW64_BIT_BOUNDS,
                                ),
                            ),
                            index,
                            length,
                            etrue,
                            if_true,
                        );
                        index = etrue;
                    }
                    // Perform the actual store.
                    etrue = self.graph().new_node_with_7_nodes(
                        self.simplified().store_typed_element(external_array_type.p()),
                        buffer_or_receiver,
                        base_pointer,
                        external_pointer,
                        index,
                        value,
                        etrue,
                        if_true,
                    );
                    let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                    let efalse = effect;
                    // Just ignore the out-of-bounds write.
                    control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
                    effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, efalse, control);
                } else {
                    // Perform the actual store
                    rt::dcheck!(matches!(
                        situation,
                        BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone
                    ));
                    effect = self.graph().new_node_with_7_nodes(
                        self.simplified().store_typed_element(external_array_type.p()),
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
            AccessMode::Has => {
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    // DCHECK_NE(check, nullptr);
                    rt::local!(assembler, JSGraphAssembler);
                    {
                        let mut t = rt::room!(
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4
                        );
                        rt::temp!(
                            t_2,
                            optional<function<*const __policy_storage, *mut Node>, OptionalMoveBaseFnFunction_21>
                        );
                        assembler.construct(self.broker(), self.jsgraph, self.zone(), BranchSemantics::JS, {
                            t_2.p().construct_from_value_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4({
                                t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 { this_: self.p() };
                                t.p()
                            });
                            t_2.live()
                        }, false);
                    }
                    let _assembler = rt::guard(assembler);
                    assembler.initialize_effect_control(effect, control);
                    {
                        rt::object!(IfBuilder1<Boolean, Word32T>, t = assembler.machine_select_if::<Boolean>(TNode::<Word32T>::from_t_node(check)));
                        rt::temp!(t_2, function_3<TNode<Boolean>>);
                        rt::temp!(t_3, function_3<TNode<Boolean>>);
                        value = t
                            .then({
                                *t_2.p().m() = rt::function!(move || assembler.true_constant());
                                t_2.live()
                            })
                            .else_({
                                *t_3.p().m() = rt::function!(move || assembler.false_constant());
                                t_3.live()
                            })
                            .expect_true()
                            .value::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>()
                            .to_node_ptr();
                    }
                    pair { first: effect, second: control } = self.release_effect_and_control_from_assembler(assembler);
                } else {
                    rt::dcheck!(matches!(
                        situation,
                        BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone
                    ));
                    // For has-property on a typed array, all we need is a bounds check.
                    value = self.jsgraph().true_constant().to_node_ptr();
                }
            }
        }
        ValueEffectControl::new(value, effect, control)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure {
    pub this_: Ptr<JSNativeContextSpecialization>,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure {
    #[inline]
    pub unsafe fn call(&self, n: Ptr<Node>) { self.this_.revisit(n); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 {
    pub this_: Ptr<JSNativeContextSpecialization>,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 {
    #[inline]
    pub unsafe fn call(&self, n: Ptr<Node>) { self.this_.revisit(n); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation {
    BoundsCheckDone,
    HandleOOB_SmiAndRangeCheckComputed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 {
    pub this_: Ptr<JSNativeContextSpecialization>,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 {
    #[inline]
    pub unsafe fn call(&self, n: Ptr<Node>) { self.this_.revisit(n); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 {
    pub this_: Ptr<JSNativeContextSpecialization>,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 {
    #[inline]
    pub unsafe fn call(&self, n: Ptr<Node>) { self.this_.revisit(n); }
}

impl JSNativeContextSpecialization {
    /// Construct appropriate subgraph to load from a String.
    pub unsafe fn build_indexed_string_load(
        &self,
        receiver: Ptr<Node>,
        mut index: Ptr<Node>,
        length: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
        load_mode: KeyedAccessLoadMode,
    ) -> Ptr<Node> {
        if load_mode_handles_oob(load_mode) && self.dependencies().depend_on_no_elements_protector() {
            // Ensure that the {index} is a valid String length.
            {
                let mut t = rt::room!(FeedbackSource);
                *effect.m() = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        {
                            t = FeedbackSource::new();
                            t.p()
                        },
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    self.jsgraph().constant_no_hole(String::MAX_LENGTH as f64),
                    *effect,
                    *control,
                );
                index = *effect;
            }
            // Load the single character string from {receiver} or yield
            // undefined if the {index} is not within the valid bounds.
            let check = self.graph().new_node_with_2_nodes(self.simplified().number_less_than(), index, length);
            let branch = self.graph().new_node_with_2_nodes(
                self.common().branch(BranchHint::True, BranchSemantics::Unspecified),
                check,
                *control,
            );
            let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
            // Do a real bounds check against {length}. This is in order to protect
            // against a potential typer bug leading to the elimination of the
            // number_less_than above.
            let mut etrue = *effect;
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                index = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        Ptr::to(&mut FeedbackSource::new()),
                        bitor(
                            check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                            check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                        ),
                    ),
                    index,
                    length,
                    etrue,
                    if_true,
                );
                etrue = index;
            }
            etrue = self.graph().new_node_with_4_nodes(
                self.simplified().string_char_code_at(),
                receiver,
                index,
                etrue,
                if_true,
            );
            let mut vtrue = etrue;
            vtrue = self.graph().new_node_with_node(self.simplified().string_from_single_char_code(), vtrue);
            let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
            let vfalse = self.jsgraph().undefined_constant().to_node_ptr();
            *control.m() = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false);
            *effect.m() = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue, *effect, *control);
            self.graph().new_node_with_3_nodes(
                self.common().phi(MachineRepresentation::Tagged, 2),
                vtrue,
                vfalse,
                *control,
            )
        } else {
            // Ensure that {index} is less than {receiver} length.
            {
                let mut t = rt::room!(FeedbackSource);
                *effect.m() = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        {
                            t = FeedbackSource::new();
                            t.p()
                        },
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    length,
                    *effect,
                    *control,
                );
                index = *effect;
            }
            // Return the character from the {receiver} as single character string.
            *effect.m() = self.graph().new_node_with_4_nodes(
                self.simplified().string_char_code_at(),
                receiver,
                index,
                *effect,
                *control,
            );
            let mut value = *effect;
            value = self.graph().new_node_with_node(self.simplified().string_from_single_char_code(), value);
            value
        }
    }

    /// Construct appropriate subgraph to extend properties backing store.
    pub unsafe fn build_extend_properties_backing_store(
        &self,
        map: MapRef,
        properties: Ptr<Node>,
        mut effect: Ptr<Node>,
        control: Ptr<Node>,
    ) -> Ptr<Node> {
        // TODO(bmeurer/jkummerow): Property deletions can undo map transitions
        // while keeping the backing store around, meaning that even though the
        // map might believe that objects have no unused property fields, there
        // might actually be some. It would be nice to not create a new backing
        // store in that case (i.e. when properties->length() >= new_length).
        // However, introducing branches and Phi nodes here would make it more
        // difficult for escape analysis to get rid of the backing stores used
        // for intermediate states of chains of property additions. That makes
        // it unclear what the best approach is here.
        rt::dcheck!(map.unused_property_fields() == 0);
        let offset = map.next_free_field_storage_location();
        rt::dcheck!(!offset.is_in_object);
        let length = offset.offset_in_words as i32 - FixedArray::offset_of_data_start_fixed_array() / TAGGED_SIZE;
        // Under normal circumstances, next_free_field_storage_location()'s offset will
        // always be larger than OFFSET_OF_DATA_START(FixedArray) / TAGGED_SIZE.
        // However, an attacker able to corrupt heap memory can break this invariant,
        // in which case we'll get confused here, potentially causing a sandbox
        // violation. This CHECK defends against that.
        sbxcheck_ge!(length, 0, c"length >= 0");
        let new_length = length + JSObject::FIELDS_ADDED;
        // Find the descriptor index corresponding to the first out-of-object
        // property.
        let descs = map.instance_descriptors(self.broker());
        let mut first_out_of_object_descriptor = InternalIndex::new(map.get_in_object_properties() as usize);
        let number_of_descriptors = InternalIndex::new(descs.object().number_of_descriptors() as usize);
        let mut i = first_out_of_object_descriptor;
        'outer: while i.lt(number_of_descriptors) {
            'next: {
                let mut details = descs.get_property_details(i);
                // Skip over non-field properties.
                if !matches!(details.location(), PropertyLocation::Field) {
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
            i.inc();
        }
        // Collect the field values from the {properties}.
        let values = ZoneVector::<pair<Ptr<Node>, Representation>>::new(self.zone());
        values.reserve(new_length as usize);
        // Walk the property descriptors alongside the property values, to make
        // sure to get and store them with the right machine type.
        let descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < length {
            let mut details = descs.get_property_details(descriptor);
            while !matches!(details.location(), PropertyLocation::Field) {
                descriptor.inc();
                details = descs.get_property_details(descriptor);
            }
            rt::dcheck!(!details.is_in_object());
            rt::dcheck!(i == PropertyArray::offset_in_words_to_index(details.field_offset() as i32));
            let repr = details.representation();
            let field_owner_map = map.find_field_owner(self.broker(), descriptor);
            self.dependencies().depend_on_field_representation(map, field_owner_map, descriptor, repr);
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_property_array_slot(i, repr, false))),
                properties,
                effect,
                control,
            );
            let value = effect;
            values.push_back(Ptr::to(&mut pair::with_u1(value, repr)));
            i += 1;
            descriptor.inc();
        }
        // Initialize the new fields to undefined.
        for _ in 0..JSObject::FIELDS_ADDED {
            values.push_back(Ptr::to(&mut pair::<Ptr<Node>, Representation>::with_u1_node(
                self.jsgraph().undefined_constant(),
                Representation::tagged(),
            )));
        }
        // Compute new length and hash.
        let mut hash: Ptr<Node>;
        if length == 0 {
            hash = self.graph().new_node_with_3_nodes(
                self.common().select(
                    MachineRepresentation::TaggedSigned,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                self.graph().new_node_with_node(self.simplified().object_is_smi(), properties),
                properties,
                self.jsgraph().smi_constant(PropertyArray::NO_HASH_SENTINEL),
            );
            effect = self.graph().new_node_with_3_nodes(
                self.common().type_guard(Type::signed_small()),
                hash,
                effect,
                control,
            );
            hash = effect;
            hash = self.graph().new_node_with_2_nodes(
                self.simplified().number_shift_left(),
                hash,
                self.jsgraph().constant_no_hole(BIT_FIELD_SHIFT_10 as f64),
            );
        } else {
            effect = self.graph().new_node_with_3_nodes(
                self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_property_array_length_and_hash())),
                properties,
                effect,
                control,
            );
            hash = effect;
            hash = self.graph().new_node_with_2_nodes(
                self.simplified().number_bitwise_and(),
                hash,
                self.jsgraph().constant_no_hole(<BitField<i32, 10, 20>>::MASK_I32 as f64),
            );
        }
        let mut new_length_and_hash = self.graph().new_node_with_2_nodes(
            self.simplified().number_bitwise_or(),
            self.jsgraph().constant_no_hole(new_length as f64),
            hash,
        );
        // TDOO(jarin): Fix the typer to infer tighter bound for number_bitwise_or.
        effect = self.graph().new_node_with_3_nodes(
            self.common().type_guard(Type::signed_small()),
            new_length_and_hash,
            effect,
            control,
        );
        new_length_and_hash = effect;
        // Allocate and initialize the new properties.
        let a = AllocationBuilder::new(self.jsgraph(), self.broker(), effect, control);
        a.allocate(PropertyArray::size_for(new_length), AllocationType::Young, Type::other_internal());
        a.store(
            Ptr::to(&mut AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false))),
            self.jsgraph().property_array_map_constant().to_node_ptr(),
        );
        a.store(Ptr::to(&mut AccessBuilder::for_property_array_length_and_hash()), new_length_and_hash);
        for i in 0..new_length {
            a.store(
                Ptr::to(&mut AccessBuilder::for_property_array_slot(i, values.index_mut(i as usize).second, false)),
                values.index_mut(i as usize).first,
            );
        }
        a.finish()
    }

    /// Construct appropriate subgraph to check that the {value} matches
    /// the previously recorded {name} feedback.
    pub unsafe fn build_check_equals_name(
        &self,
        name: NameRef,
        value: Ptr<Node>,
        mut effect: Ptr<Node>,
        control: Ptr<Control>,
    ) -> Ptr<Node> {
        rt::dcheck!(name.is_unique_name());
        if name.is_symbol() {
            // check_equals_symbol is really just a TaggedEqual and will just return false
            // if {value} is not a Symbol.
            self.graph().new_node_node_node_control(
                self.simplified().check_equals_symbol(),
                self.jsgraph().constant_no_hole_object_ref(name.base.base, self.broker()),
                value,
                effect,
                *control,
            )
        } else {
            rt::dcheck!(ObjectRef::is_string(&name));
            let b = self.broker();
            let mut expected_primitive: Ptr<Node> = Ptr::null();
            if name.equals(b.undefined_string().base.base.base.base) {
                expected_primitive = self.jsgraph().undefined_constant().to_node_ptr();
            } else if name.equals(b.null_string().base.base.base.base) {
                expected_primitive = self.jsgraph().null_constant().to_node_ptr();
            } else if name.equals(b.true_string().base.base.base.base) {
                expected_primitive = self.jsgraph().true_constant().to_node_ptr();
            } else if name.equals(b.false_string().base.base.base.base) {
                expected_primitive = self.jsgraph().false_constant().to_node_ptr();
            }
            if !expected_primitive.is_null() {
                let cond =
                    self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), value, expected_primitive);
                let branch = self.graph().new_node_control_node(
                    self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
                    cond,
                    *control,
                );
                let if_true = self.graph().new_node_with_node(self.common().if_true(), branch);
                let etrue = effect;
                let if_false = self.graph().new_node_with_node(self.common().if_false(), branch);
                let mut efalse = effect;
                efalse = self.graph().new_node_with_3_nodes(
                    self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                    value,
                    efalse,
                    if_false,
                );
                let check_false = self.graph().new_node_with_4_nodes(
                    self.simplified().check_equals_internalized_string(),
                    self.jsgraph().constant_no_hole_object_ref(name.base.base, self.broker()),
                    value,
                    efalse,
                    if_false,
                );
                *control.m() =
                    Control::new(self.graph().new_node_with_2_nodes(self.common().merge(2), if_true, if_false));
                self.graph().new_node_node_control_node(self.common().effect_phi(2), etrue, check_false, *control)
            } else {
                effect = self.graph().new_node_node_control_node(
                    self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                    value,
                    effect,
                    *control,
                );
                self.graph().new_node_node_node_control(
                    self.simplified().check_equals_internalized_string(),
                    self.jsgraph().constant_no_hole_object_ref(name.base.base, self.broker()),
                    value,
                    effect,
                    *control,
                )
            }
        }
    }

    /// Checks if we can turn the hole into undefined when loading an element
    /// from an object with one of the {receiver_maps}; sets up appropriate
    /// code dependencies and might use the array protector cell.
    pub unsafe fn can_treat_hole_as_undefined(&self, receiver_maps: Ptr<ZoneVector<MapRef>>) -> bool {
        // Check if all {receiver_maps} have one of the initial Array.prototype
        // or Object.prototype objects as their prototype (in any of the current
        // native contexts, as the global Array protector works isolate-wide).
        for receiver_map in rt::values(receiver_maps.begin(), receiver_maps.end()) {
            let receiver_prototype = receiver_map.prototype(self.broker()).base;
            if !receiver_prototype.is_js_object()
                || !receiver_prototype.as_js_object().is_array_or_object_prototype(self.broker())
            {
                return false;
            }
        }
        // Check if the array prototype chain is intact.
        self.dependencies().depend_on_no_elements_protector()
    }

    /// Try to infer maps for the given {object} at the current {effect}.
    pub unsafe fn infer_maps(&self, object: Ptr<Node>, effect: Effect, maps: Ptr<ZoneVector<MapRef>>) -> bool {
        let mut map_set = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::infer_maps_unsafe(self.broker(), object, effect, map_set.p());
        if matches!(result, InferMapsResult::ReliableMaps) {
            let begin = map_set.begin();
            let end = map_set.end();
            while begin.ne(end) {
                let map = begin.deref();
                maps.push_back_copy(map.p());
                begin.inc();
            }
            return true;
        } else if matches!(result, InferMapsResult::UnreliableMaps) {
            // For untrusted maps, we can still use the information
            // if the maps are stable.
            let begin = map_set.begin();
            let end = map_set.end();
            while begin.ne(end) {
                let map = begin.deref();
                if !map.is_stable() {
                    return false;
                }
                begin.inc();
            }
            let begin_2 = map_set.begin();
            let end_2 = map_set.end();
            while begin_2.ne(end_2) {
                let map = begin_2.deref();
                maps.push_back_copy(map.p());
                begin_2.inc();
            }
            return true;
        }
        false
    }

    /// Try to infer a root map for the {object} independent of the current program
    /// location.
    pub unsafe fn infer_root_map(&self, object: Ptr<Node>) -> OptionalMapRef {
        let m = HeapObjectMatcher::new(object);
        if m.has_resolved_value() {
            let map = m.ref_(self.broker()).map(self.broker());
            return OptionalMapRef::from_ref_map_ref(map.find_root_map(self.broker()));
        } else if m.is_js_create() {
            let initial_map = NodeProperties::get_js_create_map(self.broker(), object);
            if initial_map.has_value() {
                // DCHECK(initial_map->equals(initial_map->find_root_map(broker())));
                return OptionalMapRef::from_ref_map_ref(initial_map.deref());
            }
        }
        OptionalMapRef::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn build_load_prototype_from_object(
        &self,
        object: Ptr<Node>,
        mut effect: Ptr<Node>,
        control: Ptr<Node>,
    ) -> Ptr<Node> {
        effect = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                SharedFlag::new(false),
            ))),
            object,
            effect,
            control,
        );
        let map = effect;
        self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_map_prototype())),
            map,
            effect,
            control,
        )
    }

    pub unsafe fn release_effect_and_control_from_assembler(
        &self,
        gasm: Ptr<JSGraphAssembler>,
    ) -> pair<Ptr<Node>, Ptr<Node>> {
        let catch_scope = gasm.catch_scope();
        // DCHECK(catch_scope->is_outermost());
        if catch_scope.has_handler() && catch_scope.has_exceptional_control_flow() {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(Ptr::null());
            let mut handler_control = Control::new(Ptr::null());
            gasm.catch_scope().merge_exceptional_paths(handler_exception.p(), handler_effect.p(), handler_control.p());
            self.replace_with_value(
                gasm.outermost_handler(),
                handler_exception.to_node_ptr(),
                handler_effect.to_node_ptr(),
                handler_control.to_node_ptr(),
            );
        }
        pair::<Ptr<Node>, Ptr<Node>>::with_u1_node(gasm.effect(), gasm.control())
    }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate().factory() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph().javascript() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
