// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-native-context-specialization.cc, src/compiler/js-native-context-specialization.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::functional::{function_2, less};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalFn_20, optional};
use crate::lib::ostream::{basic_ostream, shl, shl_3};
use crate::lib::set::SetElementsKind;
use crate::lib::string::basic_string;
use crate::lib::unordered_set::UnorderedSetEqualToString;
use crate::lib::utility::pair;
use crate::opaque::{HeapObjectSizeTag, SharedFlagTag};
use crate::src::api::api::ApiFunction;
use crate::src::base::flags;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_19, BIT_FIELD_SHIFT_6, BitFieldBool17, BitFieldBool18, BitFieldI32_10_20,
    BitFieldU32_19, BitFieldU32_6_11,
};
use crate::src::base::flags::{Flags, FlagsBytecodeGraphBuilderFlag, bitand_4};
use crate::src::base::iterator::{TupleIteratorMapRef, iterator_range};
use crate::src::base::logging::{check, check_eq_2, unreachable};
use crate::src::base::macros::arraysize_2;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins_array_gen;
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
    ContinuationFrameStateMode, FrameStateInfo, OutputFrameStateCombine, clone_frame_state,
    create_stub_builtin_continuation_frame_state,
};
use crate::src::compiler::globals::{BaseTaggedness, CallFeedbackRelation, get_array_type_from_elements_kind};
use crate::src::compiler::graph_assembler::{CatchScope, GraphAssembler, JSGraphAssembler, JSGraphAssemblerIfBuilder1};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    AccessMode, ArrowOperatorHelper, CFunctionInfoWithDetails, ContextRef, DescriptorArrayRef, FunctionTemplateInfoRef,
    HeapObjectRef, JSArrayRef, JSBoundFunctionRef, JSFunctionRef, JSGlobalObjectRef, JSGlobalProxyRef, JSObjectRef,
    JSTypedArrayRef, MapRef, NameRef, NativeContextRef, ObjectRef, OddballType, OptionalRef, PropertyCellRef,
    ScopeInfoRef, SharedFunctionInfoRef, StringRef, WeakHomomorphicFixedArrayRef, is_any_store,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallFrequency, DefineNamedOwnPropertyParameters, FeedbackParameter, ForInMode, ForInParameters,
    GetIteratorParameters, JSBinaryOpNode, JSCallNodeBaseVtable, JSCallOrConstructNode,
    JSDefineKeyedOwnPropertyInLiteralNode, JSDefineKeyedOwnPropertyNode, JSDefineNamedOwnPropertyNode,
    JSFindNonDefaultConstructorOrConstructNode, JSForInNextNode, JSGetIteratorNode, JSHasPropertyNode,
    JSLoadGlobalNode, JSLoadNamedFromSuperNode, JSLoadNamedNode, JSLoadPropertyNode, JSOperatorBuilder,
    JSSetKeyedPropertyNode, JSSetNamedPropertyNode, JSStoreGlobalNode, JSStoreInArrayLiteralNode, LoadGlobalParameters,
    NamedAccess, PropertyAccess, StoreGlobalParameters, ToObjectMode, to_object_mode_of,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::map_inference::MapInference;
use crate::src::compiler::node::{Control, Edge, Effect, Node, UseEdgesIterator};
use crate::src::compiler::node_matchers::{FloatMatcher, HeapObjectMatcherImpl, ValueMatcher, ValueMatcherHeapObject};
use crate::src::compiler::node_properties::{InferMapsResult, NodeProperties};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::processed_feedback::{
    CallFeedback, ElementAccessFeedback, GlobalAccessFeedback, HomomorphicPropertyAccessFeedback, KeyedAccessMode,
    MegaDOMPropertyAccessFeedback, NamedAccessFeedback, ProcessedFeedback, ProcessedFeedbackKind,
};
use crate::src::compiler::property_access_builder::{
    PropertyAccessBuilder, has_only_non_resizable_typed_array_maps, has_only_string_maps, has_only_string_wrapper_maps,
};
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, CheckBoundsFlag, CheckFloat64HoleMode, CheckMapsFlag, ConstFieldInfo, ElementAccess,
    ElementsTransition, ElementsTransitionMode, ElementsTransitionWithMultipleSources, FieldAccess,
    GrowFastElementsMode, NumberOperationHint, SimplifiedOperatorBuilder, bitor, check_bounds_flag,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::iterator::zip_map_ref;
use crate::src::copies::lib::algorithm::remove_if_map_ref;
use crate::src::copies::lib::ostream::{endl, shl_function_template_info_ref, shl_property_cell_ref, shl_string_2};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::heap::local_factory::LocalFactory;
use crate::src::ic::handler_configuration::LoadHandler;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, elements_kind_to_shift_size, is_double_elements_kind, is_fast_elements_kind, is_holey_elements_kind,
    is_holey_or_dictionary_elements_kind, is_rab_gsab_typed_array_elements_kind, is_simple_map_change_transition,
    is_smi_elements_kind, is_smi_or_object_elements_kind, is_typed_array_elements_kind,
    is_typed_array_or_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::Hole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, is_special_receiver_instance_type};
use crate::src::objects::oddball::{Boolean, False, Undefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyCellType, PropertyKind, PropertyLocation, Representation};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, InternalizedString, String};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::Union;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck_ge;
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{ZoneUnorderedSetHandleHash, ZoneVector, ZoneVectorNodePtrPair};
use rt::offset_of;

/// Specializes a given JSGraph to a given native context, potentially constant
/// folding some {LoadGlobal} nodes or strength reducing some {StoreGlobal}
/// nodes.  And also specializes {load_named} and {set_named_property} nodes
/// according to type feedback (if available).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecialization {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub flags: Flags<JSNativeContextSpecializationFlag, u32>,
    pub global_object: Handle<JSGlobalObject>,
    pub global_proxy: Handle<JSGlobalProxy>,
    pub zone: *mut Zone,
    pub shared_zone: *mut Zone,
    pub type_cache: *const TypeCache,
    pub created_strings: ZoneUnorderedSetHandleHash,
}

impl JSNativeContextSpecialization {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedSetHandleHash::destroy(&raw mut (*this).created_strings);
        AdvancedReducer::destroy(this as *mut AdvancedReducer);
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
    pub value: *mut Node,
    pub effect: *mut Node,
    pub control: *mut Node,
}

impl ValueEffectControl {
    #[inline]
    pub unsafe fn new(value: *mut Node, effect: *mut Node, control: *mut Node) -> Self {
        Self { value, effect, control }
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *mut Node { (*this).value }

    #[inline]
    pub unsafe fn effect(this: *const Self) -> *mut Node { (*this).effect }

    #[inline]
    pub unsafe fn control(this: *const Self) -> *mut Node { (*this).control }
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
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"JSNativeContextSpecialization".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<JSNativeContextSpecializationFlag, u32> { (*this).flags }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> NativeContextRef {
        JSHeapBroker::target_native_context(Self::broker(this))
    }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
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
    unsafe fn destroy(this: *mut JSNativeContextSpecialization) { JSNativeContextSpecialization::destroy(this) }
}

pub static JS_NATIVE_CONTEXT_SPECIALIZATION_VTABLE: rt::Const<(rt::VTable<JSNativeContextSpecializationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSNativeContextSpecializationVtable {
            destroy: JSNativeContextSpecialization::destroy,
            delete: |p0| unsafe {
                JSNativeContextSpecialization::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: JSNativeContextSpecialization::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: JSNativeContextSpecialization::reduce,
        },
    },));

pub unsafe fn has_number_maps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if MapRef::is_heap_number_map(&raw const map) {
            return true;
        }
    }
    false
}

pub unsafe fn has_only_js_array_maps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::is_js_array_map(&raw const map) {
            return false;
        }
    }
    true
}

impl JSNativeContextSpecialization {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        flags: Flags<JSNativeContextSpecializationFlag, u32>,
        zone: *mut Zone,
        shared_zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const JS_NATIVE_CONTEXT_SPECIALIZATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).flags = flags;
        (*this).global_object = JSGlobalObjectRef::object(&NativeContextRef::global_object(
            &JSHeapBroker::target_native_context(broker),
            broker,
        ));
        (*this).global_proxy = JSGlobalProxyRef::object(&NativeContextRef::global_proxy_object(
            &JSHeapBroker::target_native_context(broker),
            broker,
        ));
        (*this).zone = zone;
        (*this).shared_zone = shared_zone;
        (*this).type_cache = TypeCache::get();
        ZoneUnorderedSetHandleHash::construct(&raw mut (*this).created_strings, zone, 0);
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::JSAdd => return Self::reduce_js_add(this, node),
            IrOpcodeValue::JSAsyncFunctionEnter => return Self::reduce_js_async_function_enter(this, node),
            IrOpcodeValue::JSAsyncFunctionReject => return Self::reduce_js_async_function_reject(this, node),
            IrOpcodeValue::JSAsyncFunctionResolve => return Self::reduce_js_async_function_resolve(this, node),
            IrOpcodeValue::JSGetSuperConstructor => return Self::reduce_js_get_super_constructor(this, node),
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct => {
                return Self::reduce_js_find_non_default_constructor_or_construct(this, node);
            }
            IrOpcodeValue::JSInstanceOf => return Self::reduce_js_instance_of(this, node),
            IrOpcodeValue::JSHasInPrototypeChain => return Self::reduce_js_has_in_prototype_chain(this, node),
            IrOpcodeValue::JSOrdinaryHasInstance => return Self::reduce_js_ordinary_has_instance(this, node),
            IrOpcodeValue::JSPromiseResolve => return Self::reduce_js_promise_resolve(this, node),
            IrOpcodeValue::JSResolvePromise => return Self::reduce_js_resolve_promise(this, node),
            IrOpcodeValue::JSLoadGlobal => return Self::reduce_js_load_global(this, node),
            IrOpcodeValue::JSStoreGlobal => return Self::reduce_js_store_global(this, node),
            IrOpcodeValue::JSLoadNamed => return Self::reduce_js_load_named(this, node),
            IrOpcodeValue::JSLoadNamedFromSuper => return Self::reduce_js_load_named_from_super(this, node),
            IrOpcodeValue::JSSetNamedProperty => return Self::reduce_js_set_named_property(this, node),
            IrOpcodeValue::JSHasProperty => return Self::reduce_js_has_property(this, node),
            IrOpcodeValue::JSLoadProperty => return Self::reduce_js_load_property(this, node),
            IrOpcodeValue::JSSetKeyedProperty => return Self::reduce_js_set_keyed_property(this, node),
            IrOpcodeValue::JSDefineKeyedOwnProperty => return Self::reduce_js_define_keyed_own_property(this, node),
            IrOpcodeValue::JSDefineNamedOwnProperty => return Self::reduce_js_define_named_own_property(this, node),
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral => {
                return Self::reduce_js_define_keyed_own_property_in_literal(this, node);
            }
            IrOpcodeValue::JSStoreInArrayLiteral => return Self::reduce_js_store_in_array_literal(this, node),
            IrOpcodeValue::JSToObject => return Self::reduce_js_to_object(this, node),
            IrOpcodeValue::JSToString => return Self::reduce_js_to_string(this, node),
            IrOpcodeValue::JSGetIterator => return Self::reduce_js_get_iterator(this, node),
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
    /// static
    pub unsafe fn get_max_string_length(broker: *mut JSHeapBroker, node: *mut Node) -> optional<usize> {
        let matcher = HeapObjectMatcherImpl::new(node);
        if ValueMatcherHeapObject::has_resolved_value(&raw const matcher.base)
            && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, broker).base)
        {
            let input = ObjectRef::as_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, broker).base);
            return optional::<usize>::from_v_u32(StringRef::length(&raw const input));
        }
        let number_matcher = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(node);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
            &raw const number_matcher.base,
        ) {
            return optional::<usize>::from_v_i32(MAX_DOUBLE_STRING_LENGTH);
        }
        // We don't support objects with possibly monkey-patched prototype.toString
        // as it might have side-effects, so we shouldn't attempt lowering them.
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    pub unsafe fn reduce_js_to_string(this: *mut Self, node: *mut Node) -> Reduction {
        let input = Node::input_at(node, 0);
        let matcher = HeapObjectMatcherImpl::new(input);
        if ValueMatcherHeapObject::has_resolved_value(&raw const matcher.base)
            && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, Self::broker(this)).base)
        {
            let reduction = Reducer::changed(input); // JSToString(x:string) => x
            AdvancedReducer::replace_with_value(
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
        let number_matcher = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(input);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
            &raw const number_matcher.base,
        ) {
            let num_str = FactoryBase::<LocalFactory>::double_to_string(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(Self::broker(this)))
                    as *mut FactoryBase<LocalFactory>,
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                    &raw const number_matcher.base,
                ),
                true,
                NumberCacheMode::Both,
            );
            let reduced = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::heap_constant(
                    Self::common(this),
                    &Handle::<HeapObject>::from_handle::<String>(JSHeapBroker::canonical_persistent_handle_handle::<
                        String,
                    >(Self::broker(this), num_str)),
                ),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                reduced,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(reduced);
        }
        Reducer::no_change()
    }

    /// Return a String from {node}, which should be either a HeapConstant<String>
    /// (in which case we return the String), or a number (in which case we convert
    /// it to a String).
    pub unsafe fn create_string_constant(this: *mut Self, node: *mut Node) -> Handle<String> {
        let number_matcher = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(node);
        if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
            &raw const number_matcher.base,
        ) {
            // Note that we do not store the result of NumberToString in
            // {created_strings}, because the latter is used to know if strings are
            // safe to be used in the background, but we always have as additional
            // information the node from which the string was created ({node} is that
            // case), and if this node is a kHeapNumber, then we know that we must have
            // created the string, and that there it is safe to read. So, we don't need
            // {created_strings} in that case.
            FactoryBase::<LocalFactory>::double_to_string(
                LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(Self::broker(this)))
                    as *mut FactoryBase<LocalFactory>,
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                    &raw const number_matcher.base,
                ),
                true,
                NumberCacheMode::Both,
            )
        } else {
            let matcher = HeapObjectMatcherImpl::new(node);
            if ValueMatcherHeapObject::has_resolved_value(&raw const matcher.base)
                && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, Self::broker(this)).base)
            {
                StringRef::object(&ObjectRef::as_string(
                    &HeapObjectMatcherImpl::ref_(&raw const matcher, Self::broker(this)).base,
                ))
            } else {
                unreachable!()
            }
        }
    }
}

pub unsafe fn is_string_constant(broker: *mut JSHeapBroker, node: *mut Node) -> bool {
    let matcher = HeapObjectMatcherImpl::new(node);
    ValueMatcherHeapObject::has_resolved_value(&raw const matcher.base)
        && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, broker).base)
}

pub unsafe fn is_string_with_non_accessible_content(broker: *mut JSHeapBroker, node: *mut Node) -> bool {
    let matcher = HeapObjectMatcherImpl::new(node);
    if ValueMatcherHeapObject::has_resolved_value(&raw const matcher.base)
        && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, broker).base)
    {
        let input = ObjectRef::as_string(&HeapObjectMatcherImpl::ref_(&raw const matcher, broker).base);
        return !StringRef::is_content_accessible(&raw const input);
    }
    false
}

impl JSNativeContextSpecialization {
    pub unsafe fn reduce_js_async_function_enter(this: *mut Self, node: *mut Node) -> Reduction {
        let closure = NodeProperties::get_value_input(node, 0);
        let receiver = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        // Create the promise for the async function.
        effect = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            JSOperatorBuilder::create_promise(Self::javascript(this)),
            context,
            effect,
        );
        let promise = effect;
        // Create the JSAsyncFunctionObject based on the BytecodeArray
        // extracted from the top-most frame in {frame_state}.
        let state_info = *frame_state_info_of(Node::op(frame_state));
        let bytecode_array = FrameStateInfo::bytecode_array(&raw const state_info).to_handle_checked();
        let register_count = (BytecodeArray::parameter_count_without_receiver(bytecode_array.arrow().arrow()) as i32)
            .wrapping_add(BytecodeArray::register_count(bytecode_array.arrow().arrow()));
        let fixed_array_map = JSHeapBroker::fixed_array_map(Self::broker(this));
        let mut ab = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        if !AllocationBuilder::can_allocate_array(&raw mut ab, register_count, fixed_array_map, AllocationType::Young) {
            return Reducer::no_change();
        }
        effect = TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            JSOperatorBuilder::create_async_function_object(Self::javascript(this), register_count),
            closure,
            receiver,
            promise,
            context,
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_async_function_reject(this: *mut Self, node: *mut Node) -> Reduction {
        let async_function_object = NodeProperties::get_value_input(node, 0);
        let reason = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        // Load the promise from the {async_function_object}.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_async_function_object_promise(),
            ),
            async_function_object,
            effect,
            control,
        );
        let promise = effect;
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // JSRejectPromise operation (which yields undefined).
        let mut parameters: [*mut Node; 1] = [promise];
        frame_state = create_stub_builtin_continuation_frame_state(
            Self::jsgraph(this),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            &raw mut parameters as *const *mut Node,
            arraysize_2!(parameters),
            frame_state,
            ContinuationFrameStateMode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_node_ptr();
        // Disable the additional debug event for the rejection since a
        // debug event already happend for the exception that got us here.
        let debug_event = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        effect = TFGraph::new_node_node_node_node_13(
            Self::graph(this),
            JSOperatorBuilder::reject_promise(Self::javascript(this)),
            promise,
            reason,
            debug_event,
            context,
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, promise, effect, control);
        AdvancedReducer::replace(promise)
    }

    pub unsafe fn reduce_js_async_function_resolve(this: *mut Self, node: *mut Node) -> Reduction {
        let async_function_object = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut frame_state = NodeProperties::get_frame_state_input(node);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        // Load the promise from the {async_function_object}.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_js_async_function_object_promise(),
            ),
            async_function_object,
            effect,
            control,
        );
        let promise = effect;
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // JSResolvePromise operation (which yields undefined).
        let mut parameters: [*mut Node; 1] = [promise];
        frame_state = create_stub_builtin_continuation_frame_state(
            Self::jsgraph(this),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            &raw mut parameters as *const *mut Node,
            arraysize_2!(parameters),
            frame_state,
            ContinuationFrameStateMode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_node_ptr();
        effect = TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            JSOperatorBuilder::resolve_promise(Self::javascript(this)),
            promise,
            value,
            context,
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, promise, effect, control);
        AdvancedReducer::replace(promise)
    }

    /// Returns true if {str} can safely be read:
    ///   - if we are on the main thread, then any string can safely be read
    ///   - in the background, we can only read some string shapes, except if we
    ///     created the string ourselves.
    /// {node} is the node from which we got {str}, but which is still taken as
    /// parameter to simplify the checks.
    pub unsafe fn string_can_safely_be_read(this: *mut Self, node: *mut Node, str_: Handle<String>) -> bool {
        if JSHeapBroker::is_main_thread(Self::broker(this)) {
            // All strings are safe to be read on the main thread.
            return true;
        }
        if matches!(Node::opcode(node), IrOpcodeValue::NumberConstant) {
            // If {node} is a number constant, then {str} is the stringification of this
            // number which we must have created ourselves.
            return true;
        }
        !is_string_with_non_accessible_content(Self::broker(this), node)
            || ne_hash_const_iterator::<Handle<String>, Handle<String>>(
                UnorderedSetEqualToString::find(&raw mut (*this).created_strings.base, &raw const str_),
                UnorderedSetEqualToString::end(&raw mut (*this).created_strings.base),
            )
    }

    pub unsafe fn reduce_js_add(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(turbofan): This has to run together with the inlining and
        // native context specialization to be able to leverage the string
        // constant-folding for optimizing property access, but we should
        // nevertheless find a better home for this at some point.
        let lhs = Node::input_at(node, 0);
        let rhs = Node::input_at(node, 1);
        let mut lhs_len = Self::get_max_string_length(Self::broker(this), lhs);
        let mut rhs_len = Self::get_max_string_length(Self::broker(this), rhs);
        if !lhs_len.to_bool() || !rhs_len.to_bool() {
            return Reducer::no_change();
        }
        // Fold if at least one of the parameters is a string constant and the
        // addition won't throw due to too long result.
        if (*optional::<usize>::deref_mut(&raw mut lhs_len))
            .wrapping_add(*optional::<usize>::deref_mut(&raw mut rhs_len))
            <= String::MAX_LENGTH as usize
            && (is_string_constant(Self::broker(this), lhs) || is_string_constant(Self::broker(this), rhs))
        {
            // We need canonical handles for {left} and {right}, in order to be able to
            // search {created_strings} if needed.
            let left = JSHeapBroker::canonical_persistent_handle_handle::<String>(
                Self::broker(this),
                Self::create_string_constant(this, lhs),
            );
            let right = JSHeapBroker::canonical_persistent_handle_handle::<String>(
                Self::broker(this),
                Self::create_string_constant(this, rhs),
            );
            if !(Self::string_can_safely_be_read(this, lhs, left) && Self::string_can_safely_be_read(this, rhs, right))
            {
                // One of {lhs} or {rhs} is not safe to be read in the background.

                if String::length(left.arrow().arrow()).wrapping_add(String::length(right.arrow().arrow()))
                    > ConsString::MIN_LENGTH
                {
                    // We can create a ConsString with {left} and {right}, without needing
                    // to read their content.
                    let concatenated = FactoryBase::<LocalFactory>::new_cons_string_left_handle(
                        LocalIsolate::factory(JSHeapBroker::local_isolate_or_isolate(Self::broker(this)))
                            as *mut FactoryBase<LocalFactory>,
                        left,
                        right,
                        AllocationType::Old,
                    )
                    .to_handle_checked();
                    let reduced = TFGraph::new_node_2(
                        Self::graph(this),
                        CommonOperatorBuilder::heap_constant(
                            Self::common(this),
                            &Handle::<HeapObject>::from_handle::<String>(
                                JSHeapBroker::canonical_persistent_handle_handle::<String>(
                                    Self::broker(this),
                                    concatenated,
                                ),
                            ),
                        ),
                    );
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        reduced,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::replace(reduced);
                } else {
                    // Concatenating those strings would not produce a ConsString but rather
                    // a flat string (because the result is small). And, since the strings
                    // are not safe to be read in the background, this wouldn't be safe.
                    return Reducer::no_change();
                }
            }
            // concatenate_strings won't fail, since we already checked the resulting
            // string is not too long.
            let concatenated = concatenate_strings(left, right, Self::broker(this)).to_handle_checked();
            UnorderedSetEqualToString::insert_x(&raw mut (*this).created_strings.base, &raw const concatenated);
            let reduced = TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::heap_constant(
                    Self::common(this),
                    &Handle::<HeapObject>::from_handle::<String>(JSHeapBroker::canonical_persistent_handle_handle::<
                        String,
                    >(
                        Self::broker(this), concatenated
                    )),
                ),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                reduced,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(reduced);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_get_super_constructor(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::get_value_input(node, 0);
        // Check if the input is a known JSFunction.
        let m = HeapObjectMatcherImpl::new(constructor);
        if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            || !ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            return Reducer::no_change();
        }
        let function = ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
        let function_map = HeapObjectRef::map(&raw const function.base.base.base, Self::broker(this));
        let function_prototype = MapRef::prototype(&raw const function_map, Self::broker(this));
        // We can constant-fold the super constructor access if the
        // {function}s map is stable, i.e. we can use a code dependency
        // to guard against [[Prototype]] changes of {function}.
        if MapRef::is_stable(&raw const function_map) {
            CompilationDependencies::depend_on_stable_map(Self::dependencies(this), function_map);
            let value =
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), function_prototype.base, Self::broker(this));
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_find_non_default_constructor_or_construct(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSFindNonDefaultConstructorOrConstructNode::new(node);
        let this_function = n.this_function().to_node_ptr();
        let new_target = n.new_target().to_node_ptr();
        let mut effect = n.base.effect().base.to_node_ptr();
        let control = n.base.control();
        // If the JSFindNonDefaultConstructorOrConstruct operation is inside a try
        // catch, wiring up the graph is complex (reason: if
        // JSFindNonDefaultConstructorOrConstruct reduces to a constant which is
        // something else than a default base ctor, it cannot throw an exception, and
        // the try-catch structure has to be rewired). As this use case is rare, give
        // up optimizing it here.
        if NodeProperties::is_exceptional_call(node, std::ptr::null_mut::<*mut Node>()) {
            return Reducer::no_change();
        }
        // TODO(v8:13091): Don't produce incomplete stack traces when debug is active.
        // We already deopt when a breakpoint is set. But it would be even nicer to
        // avoid producting incomplete stack traces when when debug is active, even if
        // there are no breakpoints - then a user inspecting stack traces via Dev
        // Tools would always see the full stack trace.

        // Check if the input is a known JSFunction.
        let m = HeapObjectMatcherImpl::new(this_function);
        if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            || !ObjectRef::is_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            return Reducer::no_change();
        }
        let this_function_ref =
            ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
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
            if !ObjectRef::is_js_function(&raw const current.base) {
                return Reducer::no_change();
            }
            let current_function = ObjectRef::as_js_function(&raw const current.base);
            // If there are class fields, bail out. TODO(v8:13091): Handle them here.
            if SharedFunctionInfoRef::requires_instance_members_initializer(&JSFunctionRef::shared(
                &raw const current_function,
                Self::broker(this),
            )) {
                return Reducer::no_change();
            }
            // If there are private methods, bail out. TODO(v8:13091): Handle them here.
            if ScopeInfoRef::class_scope_has_private_brand(&ContextRef::scope_info(
                &JSFunctionRef::context(&raw const current_function, Self::broker(this)),
                Self::broker(this),
            )) {
                return Reducer::no_change();
            }
            let kind =
                SharedFunctionInfoRef::kind(&JSFunctionRef::shared(&raw const current_function, Self::broker(this)));
            if !matches!(kind, FunctionKind::DefaultDerivedConstructor) {
                // The hierarchy walk will end here; this is the last change to bail out
                // before creating new nodes.
                if !CompilationDependencies::depend_on_array_iterator_protector(Self::dependencies(this)) {
                    return Reducer::no_change();
                }
                last_function = OptionalRef::<JSObjectRef>::from_ref_js_function_ref(current_function);
                if matches!(kind, FunctionKind::DefaultBaseConstructor) {
                    return_value = JSGraph::boolean_constant(Self::jsgraph(this), true).to_node_ptr();
                    // Generate a builtin call for creating the instance.
                    let constructor = JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        current_function.base.base.base.base,
                        Self::broker(this),
                    );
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

                    let old_frame_state = n.base.frame_state();
                    let old_poke_offset =
                        FrameStateInfo::state_combine(old_frame_state.frame_state_info()).get_offset_to_poke_at();
                    let new_frame_state = clone_frame_state(
                        Self::jsgraph(this),
                        old_frame_state,
                        OutputFrameStateCombine::poke_at(old_poke_offset.wrapping_sub(1)),
                    );
                    ctor_or_instance = TFGraph::new_node_node_object_node(
                        Self::graph(this),
                        JSOperatorBuilder::create(JSGraph::javascript(Self::jsgraph(this))),
                        constructor,
                        new_target,
                        n.base.context(),
                        new_frame_state,
                        effect,
                        control,
                    );
                    effect = ctor_or_instance;
                } else {
                    return_value = JSGraph::boolean_constant(Self::jsgraph(this), false).to_node_ptr();
                    ctor_or_instance = JSGraph::constant_no_hole_object_ref(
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
        CompilationDependencies::depend_on_stable_prototype_chain(
            Self::dependencies(this),
            function_map,
            WhereToStart::StartAtReceiver,
            last_function,
        );
        // Update the uses of {node}.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            let user = edge.from();
            if NodeProperties::is_effect_edge(edge) {
                Edge::update_to(&raw mut edge, effect);
            } else if NodeProperties::is_control_edge(edge) {
                Edge::update_to(&raw mut edge, control.base.to_node_ptr());
            } else {
                match projection_index_of(Node::op(user)) {
                    0 => {
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, user, return_value);
                    }
                    1 => {
                        AdvancedReducer::replace_with_replacement(this as *mut AdvancedReducer, user, ctor_or_instance);
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        Node::kill(node);
        AdvancedReducer::replace(return_value)
    }

    pub unsafe fn reduce_js_instance_of(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSBinaryOpNode::new(node);
        let p = n.parameters();
        let object = n.left().to_node_ptr();
        let mut constructor = n.right().to_node_ptr();
        let context = n.base.context();
        let frame_state = n.base.frame_state();
        let mut effect = n.base.effect();
        let control = n.base.control();
        // Check if the right hand side is a known {receiver}, or
        // we have feedback from the InstanceOfIC.
        let m = HeapObjectMatcherImpl::new(constructor);
        let receiver: OptionalRef<JSObjectRef> = if ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            && ObjectRef::is_js_object(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            OptionalRef::<JSObjectRef>::from_ref_js_object_ref(ObjectRef::as_js_object(
                &HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base,
            ))
        } else if (*FeedbackParameter::feedback(p)).is_valid() {
            let feedback =
                JSHeapBroker::get_feedback_for_instance_of(Self::broker(this), &{ *FeedbackParameter::feedback(p) });
            if (*feedback).is_insufficient() {
                return Reducer::no_change();
            }
            (*ProcessedFeedback::as_instance_of(feedback)).base.value()
        } else {
            return Reducer::no_change();
        };
        if !receiver.has_value() {
            return Reducer::no_change();
        }
        let receiver_map = HeapObjectRef::map(
            ArrowOperatorHelper::<JSObjectRef>::arrow(&mut receiver.arrow()) as *const HeapObjectRef,
            Self::broker(this),
        );
        let name = JSHeapBroker::has_instance_symbol(Self::broker(this)).base;
        rt::local!(
            PropertyAccessInfo,
            access_info = JSHeapBroker::get_property_access_info(
                Self::broker(this),
                receiver_map,
                name,
                AccessMode::Load,
                OptionalRef::<ObjectRef>::new()
            )
        );
        // TODO(v8:11457) Support dictionary mode holders here.
        if PropertyAccessInfo::is_invalid(access_info) || PropertyAccessInfo::has_dictionary_holder(access_info) {
            return Reducer::no_change();
        }
        PropertyAccessInfo::record_dependencies(access_info, Self::dependencies(this));
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        if PropertyAccessInfo::is_not_found(access_info) {
            // If there's no @@hasInstance handler, the OrdinaryHasInstance operation
            // takes over, but that requires the constructor to be callable.
            if !MapRef::is_callable(&raw const receiver_map) {
                return Reducer::no_change();
            }
            CompilationDependencies::depend_on_stable_prototype_chains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                WhereToStart::StartAtPrototype,
                OptionalRef::<JSObjectRef>::new(),
            );
            // Monomorphic property access.
            PropertyAccessBuilder::build_check_maps(
                &raw mut access_builder,
                constructor,
                &raw mut effect,
                control,
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                false,
            );
            // Lower to OrdinaryHasInstance(C, O).
            NodeProperties::replace_value_input(node, constructor, 0);
            NodeProperties::replace_value_input(node, object, 1);
            NodeProperties::replace_effect_input(node, effect.base.to_node_ptr(), 0);
            Node::remove_input(node, JSBinaryOpNode::feedback_vector_index());
            NodeProperties::change_op(node, JSOperatorBuilder::ordinary_has_instance(Self::javascript(this)));
            return Reducer::changed(node).followed_by(Self::reduce_js_ordinary_has_instance(this, node));
        }
        if PropertyAccessInfo::is_fast_data_constant(access_info) {
            let holder = PropertyAccessInfo::holder(access_info);
            let found_on_proto = holder.has_value();
            let holder_ref: JSObjectRef = if found_on_proto { holder.value() } else { receiver.value() };
            if PropertyAccessInfo::field_representation(access_info).is_double() {
                return Reducer::no_change();
            }
            let constant = JSObjectRef::get_own_fast_constant_data_property(
                &raw const holder_ref,
                Self::broker(this),
                PropertyAccessInfo::field_representation(access_info),
                PropertyAccessInfo::field_index(access_info),
                Self::dependencies(this),
            );
            if !constant.has_value()
                || !ObjectRef::is_heap_object(ArrowOperatorHelper::<ObjectRef>::arrow(&mut constant.arrow_object_ref()))
                || !MapRef::is_callable(&HeapObjectRef::map(
                    &ObjectRef::as_heap_object(ArrowOperatorHelper::<ObjectRef>::arrow(
                        &mut constant.arrow_object_ref(),
                    )),
                    Self::broker(this),
                ))
            {
                return Reducer::no_change();
            }
            if found_on_proto {
                CompilationDependencies::depend_on_stable_prototype_chains(
                    Self::dependencies(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                    WhereToStart::StartAtPrototype,
                    OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder.value()),
                );
            }
            // Check that {constructor} is actually {receiver}.
            constructor = PropertyAccessBuilder::build_check_value(
                &raw mut access_builder,
                constructor,
                &raw mut effect,
                control,
                receiver.deref().base.base.base,
            );
            // Monomorphic property access.
            PropertyAccessBuilder::build_check_maps(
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
            let continuation_frame_state = create_stub_builtin_continuation_frame_state(
                Self::jsgraph(this),
                builtin::ToBooleanLazyDeoptContinuation,
                context.to_node_ptr(),
                std::ptr::null::<*mut Node>(),
                0,
                frame_state.base.base.to_node_ptr(),
                ContinuationFrameStateMode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_node_ptr();
            // Call the @@hasInstance handler.
            let target = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                constant.deref_object_ref(),
                Self::broker(this),
            );
            let feedback = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            // Value inputs plus context, frame state, effect, control.
            Node::ensure_input_count(node, TFGraph::zone(Self::graph(this)), 8);
            Node::replace_input(node, JSCallNodeBaseVtable::<997>::target_index(), target);
            Node::replace_input(node, JSCallNodeBaseVtable::<997>::receiver_index(), constructor);
            Node::replace_input(node, JSCallOrConstructNode::argument_index(0), object);
            Node::replace_input(node, 3, feedback);
            Node::replace_input(node, 4, context.to_node_ptr());
            Node::replace_input(node, 5, continuation_frame_state);
            Node::replace_input(node, 6, effect.base.to_node_ptr());
            Node::replace_input(node, 7, control.base.to_node_ptr());
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::call(
                    Self::javascript(this),
                    JSCallOrConstructNode::arity_for_argc(1) as usize,
                    &CallFrequency::new(),
                    &FeedbackSource::new(),
                    ConvertReceiverMode::NotNullOrUndefined,
                    SpeculationMode::DisallowSpeculation,
                    CallFeedbackRelation::Unrelated,
                ),
            );
            // Rewire the value uses of {node} to ToBoolean conversion of the result.
            let value = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
                node,
            );
            let range = Node::use_edges(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let mut edge = begin.deref();
                if NodeProperties::is_value_edge(edge) && edge.from() != value {
                    Edge::update_to(&raw mut edge, value);
                    AdvancedReducer::revisit(this as *mut AdvancedReducer, edge.from());
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn infer_has_in_prototype_chain(
        this: *mut Self,
        receiver: *mut Node,
        effect: Effect,
        prototype: HeapObjectRef,
    ) -> JSNativeContextSpecializationInferHasInPrototypeChainResult {
        let mut receiver_maps = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::infer_maps_unsafe(Self::broker(this), receiver, effect, &raw mut receiver_maps);
        if matches!(result, InferMapsResult::NoMaps) {
            return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
        }
        let mut receiver_map_refs = ZoneVector::<MapRef>::new(Self::zone(this));
        // Try to determine either that all of the {receiver_maps} have the given
        // {prototype} in their chain, or that none do. If we can't tell, return
        // MayBeInPrototypeChain.
        let mut all = true;
        let mut none = true;
        let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const receiver_maps);
        let end = ZoneCompactSet::<MapRef>::end(&raw const receiver_maps);
        while begin.ne(end) {
            let mut map = begin.deref();
            ZoneVector::<MapRef>::push_back(&raw mut receiver_map_refs, &raw const map);
            if matches!(result, InferMapsResult::UnreliableMaps) && !MapRef::is_stable(&raw const map) {
                return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
            }
            loop {
                if is_special_receiver_instance_type(MapRef::instance_type(&raw const map)) {
                    return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
                }
                if !MapRef::is_js_object_map(&raw const map) {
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
                    return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
                }
                if matches!(MapRef::oddball_type(&raw const map, Self::broker(this)), OddballType::Null) {
                    all = false;
                    break;
                }
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        if !all && !none {
            return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
        }
        let mut last_prototype = OptionalRef::<JSObjectRef>::new();
        if all {
            // We don't need to protect the full chain if we found the prototype, we
            // can stop at {prototype}.  In fact we could stop at the one before
            // {prototype} but since we're dealing with multiple receiver maps this
            // might be a different object each time, so it's much simpler to include
            // {prototype}. That does, however, mean that we must check {prototype}'s
            // map stability.
            if !ObjectRef::is_js_object(&raw const prototype.base)
                || !MapRef::is_stable(&HeapObjectRef::map(&raw const prototype, Self::broker(this)))
            {
                return JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain;
            }
            last_prototype =
                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(ObjectRef::as_js_object(&raw const prototype.base));
        }
        let start: WhereToStart = if matches!(result, InferMapsResult::UnreliableMaps) {
            WhereToStart::StartAtReceiver
        } else {
            WhereToStart::StartAtPrototype
        };
        CompilationDependencies::depend_on_stable_prototype_chains(
            Self::dependencies(this),
            &raw const receiver_map_refs,
            start,
            last_prototype,
        );
        if all {
            JSNativeContextSpecializationInferHasInPrototypeChainResult::IsInPrototypeChain
        } else {
            JSNativeContextSpecializationInferHasInPrototypeChainResult::IsNotInPrototypeChain
        }
    }

    pub unsafe fn reduce_js_has_in_prototype_chain(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let prototype = NodeProperties::get_value_input(node, 1);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        // Check if we can constant-fold the prototype chain walk
        // for the given {value} and the {prototype}.
        let m = HeapObjectMatcherImpl::new(prototype);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let result = Self::infer_has_in_prototype_chain(
                this,
                value,
                effect,
                HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)),
            );
            if !matches!(result, JSNativeContextSpecializationInferHasInPrototypeChainResult::MayBeInPrototypeChain) {
                let result_in_chain = JSGraph::boolean_constant(
                    Self::jsgraph(this),
                    matches!(result, JSNativeContextSpecializationInferHasInPrototypeChainResult::IsInPrototypeChain),
                )
                .to_node_ptr();
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    result_in_chain,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(result_in_chain);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_ordinary_has_instance(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::get_value_input(node, 0);
        let object = NodeProperties::get_value_input(node, 1);
        // Check if the {constructor} is known at compile time.
        let m = HeapObjectMatcherImpl::new(constructor);
        if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            return Reducer::no_change();
        }
        if ObjectRef::is_js_bound_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base) {
            // OrdinaryHasInstance on bound functions turns into a recursive invocation
            // of the instanceof operator again.
            let function =
                ObjectRef::as_js_bound_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            let feedback = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            NodeProperties::replace_value_input(node, object, JSBinaryOpNode::left_index());
            NodeProperties::replace_value_input(
                node,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    JSBoundFunctionRef::bound_target_function(&raw const function, Self::broker(this)).base.base,
                    Self::broker(this),
                ),
                JSBinaryOpNode::right_index(),
            );
            Node::insert_input(node, Self::zone(this), JSBinaryOpNode::feedback_vector_index(), feedback);
            NodeProperties::change_op(
                node,
                JSOperatorBuilder::instance_of(Self::javascript(this), &FeedbackSource::new()),
            );
            return Reducer::changed(node).followed_by(Self::reduce_js_instance_of(this, node));
        }
        if ObjectRef::is_js_function_with_prototype(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base)
        {
            // Optimize if we currently know the "prototype" property.

            let function =
                ObjectRef::as_js_function(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base);
            if !JSFunctionRef::has_instance_prototype(&raw const function, Self::broker(this))
                || JSFunctionRef::prototype_requires_runtime_lookup(&raw const function, Self::broker(this))
            {
                return Reducer::no_change();
            }
            let prototype = CompilationDependencies::depend_on_prototype_property(Self::dependencies(this), function);
            let prototype_constant =
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), prototype.base, Self::broker(this));
            // Lower the {node} to JSHasInPrototypeChain.
            NodeProperties::replace_value_input(node, object, 0);
            NodeProperties::replace_value_input(node, prototype_constant, 1);
            NodeProperties::change_op(node, JSOperatorBuilder::has_in_prototype_chain(Self::javascript(this)));
            return Reducer::changed(node).followed_by(Self::reduce_js_has_in_prototype_chain(this, node));
        }
        Reducer::no_change()
    }

    /// https://tc39.es/ecma262/#sec-promise-resolve
    pub unsafe fn reduce_js_promise_resolve(this: *mut Self, node: *mut Node) -> Reduction {
        let constructor = NodeProperties::get_value_input(node, 0);
        let value = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        // Check if the {constructor} is the %Promise% function.
        let m = HeapObjectMatcherImpl::new(constructor);
        if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
            || !ObjectRef::equals(
                &HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base,
                NativeContextRef::promise_function(&Self::native_context(this), Self::broker(this)).base.base.base.base,
            )
        {
            return Reducer::no_change();
        }
        // Only optimize if {value} cannot be a JSPromise.
        rt::object!(inference = MapInference::construct(Self::broker(this), value, effect));
        if !MapInference::have_maps(inference)
            || MapInference::any_of_instance_types_are(inference, instance_types::JS_PROMISE_TYPE)
        {
            return Reducer::no_change();
        }
        if !CompilationDependencies::depend_on_promise_hook_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        // Create a %Promise% instance and resolve it with {value}.
        let promise = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_effect_node_operator(
                Self::graph(this),
                JSOperatorBuilder::create_promise(Self::javascript(this)),
                context,
                effect,
            ),
        );
        // Create a nested frame state inside the current method's most-recent
        // {frame_state} that will ensure that lazy deoptimizations at this
        // point will still return the {promise} instead of the result of the
        // resolve_promise operation (which yields undefined).
        let mut parameters: [*mut Node; 1] = [promise];
        frame_state = create_stub_builtin_continuation_frame_state(
            Self::jsgraph(this),
            builtin::AsyncFunctionLazyDeoptContinuation,
            context,
            &raw mut parameters as *const *mut Node,
            arraysize_2!(parameters),
            frame_state.base.base.to_node_ptr(),
            ContinuationFrameStateMode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        );
        Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_frame_state(
                Self::graph(this),
                JSOperatorBuilder::resolve_promise(Self::javascript(this)),
                promise,
                value,
                context,
                frame_state,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            promise,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(promise)
    }

    /// https://tc39.es/ecma262/#sec-promise-resolve-functions
    pub unsafe fn reduce_js_resolve_promise(this: *mut Self, node: *mut Node) -> Reduction {
        let promise = NodeProperties::get_value_input(node, 0);
        let resolution = NodeProperties::get_value_input(node, 1);
        let context = NodeProperties::get_context_input(node);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let control = Control::new(NodeProperties::get_control_input(node, 0));
        // Check if we know something about the {resolution}.
        rt::object!(inference = MapInference::construct(Self::broker(this), resolution, effect));
        if !MapInference::have_maps(inference) {
            return Reducer::no_change();
        }
        let resolution_maps = MapInference::get_maps(inference);
        // Compute property access info for "then" on {resolution}.
        let mut access_infos = ZoneVector::<PropertyAccessInfo>::new(TFGraph::zone(Self::graph(this)));
        rt::local!(
            access_info_factory = AccessInfoFactory::construct(Self::broker(this), TFGraph::zone(Self::graph(this)))
        );
        let mut begin = ZoneCompactSet::<MapRef>::begin(resolution_maps);
        let end = ZoneCompactSet::<MapRef>::end(resolution_maps);
        while begin.ne(end) {
            let map = begin.deref();
            // Reducing to FulfillPromise skips the SameValue(resolution, promise)
            // self-resolution cycle check, which precedes the "then" lookup in the
            // spec. That is only sound because a promise resolution would carry a
            // "then" property; a JSPromise whose prototype chain was mutated to drop
            // "then" breaks that reasoning, so refuse promise values explicitly.
            // Instance types are immutable per object, so this needs no stability
            // dependency.
            if MapRef::is_js_promise_map(&raw const map) {
                return MapInference::no_change(inference);
            }
            {
                rt::local!(
                    PropertyAccessInfo,
                    t = JSHeapBroker::get_property_access_info(
                        Self::broker(this),
                        map,
                        JSHeapBroker::then_string(Self::broker(this)).base.base,
                        AccessMode::Load,
                        OptionalRef::<ObjectRef>::new()
                    )
                );
                ZoneVector::<PropertyAccessInfo>::push_back_move_4(&raw mut access_infos, t);
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        rt::local!(access_info, PropertyAccessInfo);
        {
            rt::local!(t = ZoneVector::<PropertyAccessInfo>::construct_copy(&raw const access_infos));
            AccessInfoFactory::finalize_property_access_infos_as_one(
                access_info,
                access_info_factory,
                t,
                AccessMode::Load,
            );
        }
        // TODO(v8:11457) Support dictionary mode prototypes here.
        if PropertyAccessInfo::is_invalid(access_info) || PropertyAccessInfo::has_dictionary_holder(access_info) {
            return MapInference::no_change(inference);
        }
        // Only optimize when {resolution} definitely doesn't have a "then" property.
        if !PropertyAccessInfo::is_not_found(access_info) {
            return MapInference::no_change(inference);
        }
        if !MapInference::rely_on_maps_via_stability(inference, Self::dependencies(this)) {
            return MapInference::no_change(inference);
        }
        CompilationDependencies::depend_on_stable_prototype_chains(
            Self::dependencies(this),
            PropertyAccessInfo::lookup_start_object_maps(access_info),
            WhereToStart::StartAtPrototype,
            OptionalRef::<JSObjectRef>::new(),
        );
        // Simply fulfill the {promise} with the {resolution}.
        let value = Effect::assign(
            &raw mut effect,
            TFGraph::new_node_node_node_effect_2(
                Self::graph(this),
                JSOperatorBuilder::fulfill_promise(Self::javascript(this)),
                promise,
                resolution,
                context,
                effect,
                control,
            ),
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn for_property_cell_value(
    representation: MachineRepresentation,
    type_: Type,
    map: OptionalRef<MapRef>,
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
            MaybeHandle::<Name>::from_handle::<Name>(NameRef::object(&raw const name)),
            map,
            type_,
            r,
            kind,
            c"PropertyCellValue".as_ptr(),
            ConstFieldInfo::none(),
            false,
            EXTERNAL_POINTER_NULL_TAG,
            TRUSTED_POINTER_NULL_TAG,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::from_move(false)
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
        if !PropertyCellRef::cache(&raw const property_cell, Self::broker(this)) {
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 55>(
                                        shl::<StdoutStream, 3>(
                                            shl_property_cell_ref(
                                                shl::<StdoutStream, 17>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"usable data for \0"),
                                                ),
                                                property_cell,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-native-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                1018,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return Reducer::no_change();
        }
        let property_cell_value = PropertyCellRef::value(&raw const property_cell, Self::broker(this));
        if ObjectRef::is_property_cell_hole(&raw const property_cell_value) {
            // The property cell is no longer valid.
            return Reducer::no_change();
        }
        let property_details = PropertyCellRef::property_details(&raw const property_cell);
        let property_cell_type = property_details.cell_type();
        let mut control = Control::new(NodeProperties::get_control_input(node, 0));
        if effect.is_null() {
            effect = NodeProperties::get_effect_input(node, 0);
        }
        // We have additional constraints for stores.
        if matches!(access_mode, AccessMode::Store) {
            if property_details.is_read_only() {
                // Don't even bother trying to lower stores to read-only data properties.
                // TODO(neis): We could generate code that checks if the new value equals
                // the old one and then does nothing or deopts, respectively.
                return Reducer::no_change();
            } else if matches!(property_cell_type, PropertyCellType::Undefined) {
                return Reducer::no_change();
            } else if matches!(property_cell_type, PropertyCellType::ConstantType) {
                // We rely on stability further below.
                if ObjectRef::is_heap_object(&raw const property_cell_value)
                    && !MapRef::is_stable(&HeapObjectRef::map(
                        &ObjectRef::as_heap_object(&raw const property_cell_value),
                        Self::broker(this),
                    ))
                {
                    return Reducer::no_change();
                }
            }
        } else if matches!(access_mode, AccessMode::Has) {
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
            effect = Self::build_check_equals_name(this, name, key, effect, &raw mut control);
        }
        // If we have a {lookup_start_object} to validate, we do so by checking that
        // its map is the (target) global proxy's map. This guarantees that in fact
        // the lookup start object is the global proxy.
        // Note: we rely on the map constant below being the same as what is used in
        // NativeContextRef::global_is_detached().
        if !lookup_start_object.is_null() {
            effect = TFGraph::new_node_node_control_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_maps(
                    Self::simplified(this),
                    <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(HeapObjectRef::map(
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
        if matches!(access_mode, AccessMode::Load | AccessMode::Has) {
            // Load from non-configurable, read-only data property on the global
            // object can be constant-folded, even without deoptimization support.
            if !property_details.is_configurable() && property_details.is_read_only() {
                value = if matches!(access_mode, AccessMode::Has) {
                    JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr()
                } else {
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), property_cell_value, Self::broker(this))
                };
            } else {
                // Record a code dependency on the cell if we can benefit from the
                // additional feedback, or the global property is configurable (i.e.
                // can be deleted or reconfigured to an accessor property).
                if !matches!(property_details.cell_type(), PropertyCellType::Mutable)
                    || property_details.is_configurable()
                {
                    CompilationDependencies::depend_on_global_property(Self::dependencies(this), property_cell);
                }
                // Load from constant/undefined global property can be constant-folded.
                if matches!(property_details.cell_type(), PropertyCellType::Constant)
                    || matches!(property_details.cell_type(), PropertyCellType::Undefined)
                {
                    value = if matches!(access_mode, AccessMode::Has) {
                        JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr()
                    } else {
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            property_cell_value,
                            Self::broker(this),
                        )
                    };
                } else {
                    // Load from constant type cell can benefit from type feedback.
                    let mut map = OptionalRef::<MapRef>::new();
                    let mut property_cell_value_type = Type::non_internal();
                    let mut representation = MachineRepresentation::Tagged;
                    if matches!(property_details.cell_type(), PropertyCellType::ConstantType) {
                        // Compute proper type based on the current value in the cell.
                        if ObjectRef::is_smi(&raw const property_cell_value) {
                            property_cell_value_type = Type::signed_small();
                            representation = MachineRepresentation::TaggedSigned;
                        } else if ObjectRef::is_heap_number(&raw const property_cell_value) {
                            property_cell_value_type = Type::number();
                            representation = MachineRepresentation::TaggedPointer;
                        } else {
                            let property_cell_value_map = HeapObjectRef::map(
                                &ObjectRef::as_heap_object(&raw const property_cell_value),
                                Self::broker(this),
                            );
                            property_cell_value_type = Type::for_(property_cell_value_map, Self::broker(this));
                            representation = MachineRepresentation::TaggedPointer;
                            // We can only use the property cell value map for map check
                            // elimination if it's stable, i.e. the HeapObject wasn't
                            // mutated without the cell state being updated.
                            if MapRef::is_stable(&raw const property_cell_value_map) {
                                CompilationDependencies::depend_on_stable_map(
                                    Self::dependencies(this),
                                    property_cell_value_map,
                                );
                                map = OptionalRef::<MapRef>::from_ref_map_ref(property_cell_value_map);
                            }
                        }
                    }
                    effect = TFGraph::new_node_node_control_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(
                            Self::simplified(this),
                            &for_property_cell_value(representation, property_cell_value_type, map, name),
                        ),
                        JSGraph::constant_no_hole_object_ref(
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
        } else if matches!(access_mode, AccessMode::Store) {
            match property_details.cell_type() {
                PropertyCellType::Constant => {
                    // Record a code dependency on the cell, and just deoptimize if the new
                    // value doesn't match the previous value stored inside the cell.
                    CompilationDependencies::depend_on_global_property(Self::dependencies(this), property_cell);
                    let check = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                        value,
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            property_cell_value,
                            Self::broker(this),
                        ),
                    );
                    effect = TFGraph::new_node_node_control_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_if(
                            Self::simplified(this),
                            DeoptimizeReason::ValueMismatch,
                            &FeedbackSource::new(),
                        ),
                        check,
                        effect,
                        control,
                    );
                }
                PropertyCellType::ConstantType => {
                    // Record a code dependency on the cell, and just deoptimize if the new
                    // value's type doesn't match the type of the previous value in the
                    // cell.
                    CompilationDependencies::depend_on_global_property(Self::dependencies(this), property_cell);
                    let property_cell_value_type: Type;
                    let representation: MachineRepresentation;
                    if ObjectRef::is_heap_object(&raw const property_cell_value) {
                        let property_cell_value_map = HeapObjectRef::map(
                            &ObjectRef::as_heap_object(&raw const property_cell_value),
                            Self::broker(this),
                        );
                        CompilationDependencies::depend_on_stable_map(
                            Self::dependencies(this),
                            property_cell_value_map,
                        );
                        // Check that the {value} is a HeapObject.
                        effect = TFGraph::new_node_node_control_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_heap_object(Self::simplified(this)),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        // Check {value} map against the {property_cell_value} map.
                        effect = TFGraph::new_node_node_control_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_maps(
                                Self::simplified(this),
                                <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None),
                                ZoneCompactSet::<MapRef>::with_handle(property_cell_value_map),
                                &FeedbackSource::new(),
                            ),
                            value,
                            effect,
                            control,
                        );
                        property_cell_value_type = Type::other_internal();
                        representation = MachineRepresentation::TaggedPointer;
                    } else {
                        // Check that the {value} is a Smi.
                        effect = TFGraph::new_node_node_control_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &FeedbackSource::new()),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        property_cell_value_type = Type::signed_small();
                        representation = MachineRepresentation::TaggedSigned;
                    }
                    effect = TFGraph::new_node_node_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_field(
                            Self::simplified(this),
                            &for_property_cell_value(
                                representation,
                                property_cell_value_type,
                                OptionalRef::<MapRef>::new(),
                                name,
                            ),
                            true,
                        ),
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            property_cell.base.base,
                            Self::broker(this),
                        ),
                        value,
                        effect,
                        control,
                    );
                }
                PropertyCellType::Mutable => {
                    // Record a code dependency on the cell, and just deoptimize if the
                    // property ever becomes read-only.
                    CompilationDependencies::depend_on_global_property(Self::dependencies(this), property_cell);
                    effect = TFGraph::new_node_node_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_field(
                            Self::simplified(this),
                            &for_property_cell_value(
                                MachineRepresentation::Tagged,
                                Type::non_internal(),
                                OptionalRef::<MapRef>::new(),
                                name,
                            ),
                            true,
                        ),
                        JSGraph::constant_no_hole_object_ref(
                            Self::jsgraph(this),
                            property_cell.base.base,
                            Self::broker(this),
                        ),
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
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect,
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_load_global(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadGlobalNode::new(node);
        let p = n.parameters();
        if !(*LoadGlobalParameters::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        let processed =
            JSHeapBroker::get_feedback_for_global_access(Self::broker(this), &{ *LoadGlobalParameters::feedback(p) });
        if (*processed).is_insufficient() {
            return Reducer::no_change();
        }
        let feedback = ProcessedFeedback::as_global_access(processed);
        if GlobalAccessFeedback::is_script_context_slot(feedback) {
            let mut effect = n.base.effect();
            let mut control = n.base.control();
            let script_context_ref = GlobalAccessFeedback::script_context(feedback);
            let script_context = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                script_context_ref.base.base,
                Self::broker(this),
            );
            let value: *mut Node = if ScopeInfoRef::has_context_cells(&ContextRef::scope_info(
                &raw const script_context_ref,
                Self::broker(this),
            )) && !GlobalAccessFeedback::immutable(feedback)
            {
                // We collect feedback only for mutable context slots.
                Effect::assign(
                    &raw mut effect,
                    Control::assign(
                        &raw mut control,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            JSOperatorBuilder::load_context(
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
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        JSOperatorBuilder::load_context_no_cell(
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
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
            );
            AdvancedReducer::replace(value)
        } else if GlobalAccessFeedback::is_property_cell(feedback) {
            Self::reduce_global_access(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
                LoadGlobalParameters::name(p),
                AccessMode::Load,
                std::ptr::null_mut::<Node>(),
                GlobalAccessFeedback::property_cell(feedback),
                std::ptr::null_mut::<Node>(),
            )
        } else {
            Reducer::no_change()
        }
    }

    pub unsafe fn reduce_js_store_global(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSStoreGlobalNode::new(node);
        let p = n.parameters();
        let value = n.value().to_node_ptr();
        if !(*StoreGlobalParameters::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        let processed =
            JSHeapBroker::get_feedback_for_global_access(Self::broker(this), &{ *StoreGlobalParameters::feedback(p) });
        if (*processed).is_insufficient() {
            return Reducer::no_change();
        }
        let feedback = ProcessedFeedback::as_global_access(processed);
        if GlobalAccessFeedback::is_script_context_slot(feedback) {
            if GlobalAccessFeedback::immutable(feedback) {
                return Reducer::no_change();
            }
            let mut effect = n.base.effect().base.to_node_ptr();
            let mut control = n.base.control().base.to_node_ptr();
            let frame_state = n.base.frame_state().base.base.to_node_ptr();
            let script_context_ref = GlobalAccessFeedback::script_context(feedback);
            let script_context = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                script_context_ref.base.base,
                Self::broker(this),
            );
            if ScopeInfoRef::has_context_cells(&ContextRef::scope_info(
                &raw const script_context_ref,
                Self::broker(this),
            )) {
                control = TFGraph::new_node_node_node_node_15(
                    Self::graph(this),
                    JSOperatorBuilder::store_context(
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
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    JSOperatorBuilder::store_context_no_cell(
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
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
            AdvancedReducer::replace(value)
        } else if GlobalAccessFeedback::is_property_cell(feedback) {
            Self::reduce_global_access(
                this,
                node,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
                value,
                StoreGlobalParameters::name(p),
                AccessMode::Store,
                std::ptr::null_mut::<Node>(),
                GlobalAccessFeedback::property_cell(feedback),
                std::ptr::null_mut::<Node>(),
            )
        } else {
            Reducer::no_change()
        }
    }

    pub unsafe fn reduce_mega_dom_property_access(
        this: *mut Self,
        node: *mut Node,
        mut value: *mut Node,
        feedback: *const MegaDOMPropertyAccessFeedback,
        source: *const FeedbackSource,
    ) -> Reduction {
        // TODO(mslekova): Add support and tests for JSLoadNamedFromSuper.
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        let frame_state = NodeProperties::get_frame_state_input(node);
        let lookup_start_object = NodeProperties::get_value_input(node, 0);
        if !CompilationDependencies::depend_on_mega_dom_protector(Self::dependencies(this)) {
            return Reducer::no_change();
        }
        let function_template_info = (*feedback).info();
        // TODO(mslekova): This could be a new InstanceTypeCheck operator
        // that gets lowered later on (e.g. during generic lowering).
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            lookup_start_object,
            effect,
            control,
        );
        let receiver_map = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_instance_type()),
            receiver_map,
            effect,
            control,
        );
        let receiver_instance_type = effect;
        if FunctionTemplateInfoRef::is_signature_undefined(&raw const function_template_info, Self::broker(this)) {
            // Signature is undefined, enough to check if the receiver is a JSApiObject.
            let check = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                receiver_instance_type,
                JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::JS_API_OBJECT_TYPE as f64),
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::WrongInstanceType,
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
            // implicit receiver
            let stack_arg_count = callable.descriptor().get_stack_parameter_count().wrapping_add(1);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                stack_arg_count,
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            let mut inputs: [*mut Node; 8] = [
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Code>(callable.code()),
                ),
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    function_template_info.base.base,
                    Self::broker(this),
                ),
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, stack_arg_count),
                lookup_start_object,
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    Self::native_context(this).base.base.base,
                    Self::broker(this),
                ),
                frame_state,
                effect,
                control,
            ];
            control = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
                8,
                &raw mut inputs as *const *mut Node,
                false,
            );
            effect = control;
            value = effect;
            return AdvancedReducer::replace(value);
        }
        // value
        value = Self::inline_api_call(
            this,
            lookup_start_object,
            frame_state,
            std::ptr::null_mut::<Node>(),
            &raw mut effect,
            &raw mut control,
            function_template_info,
            source,
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_named_access(
        this: *mut Self,
        node: *mut Node,
        mut value: *mut Node,
        feedback: *const NamedAccessFeedback,
        access_mode: AccessMode,
        source: *const FeedbackSource,
        key: *mut Node,
    ) -> Reduction {
        let context = NodeProperties::get_context_input(node);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let mut control = Control::new(NodeProperties::get_control_input(node, 0));
        // receiver = the object we pass to the accessor (if any) as the "this" value.
        let mut receiver = NodeProperties::get_value_input(node, 0);
        // lookup_start_object = the object where we start looking for the property.
        let mut lookup_start_object: *mut Node = if matches!(Node::opcode(node), IrOpcodeValue::JSLoadNamedFromSuper) {
            let n = JSLoadNamedFromSuperNode::new(node);
            // Lookup start object is the __proto__ of the home object.
            Effect::assign(
                &raw mut effect,
                Self::build_load_prototype_from_object(
                    this,
                    n.home_object().to_node_ptr(),
                    effect.base.to_node_ptr(),
                    control.base.to_node_ptr(),
                ),
            )
        } else {
            receiver
        };
        // Either infer maps from the graph or use the feedback.
        let mut inferred_maps = ZoneVector::<MapRef>::new(Self::zone(this));
        if !Self::infer_maps(this, lookup_start_object, effect, &raw mut inferred_maps) {
            let range = NamedAccessFeedback::maps(feedback);
            for map in rt::values(ZoneVector::<MapRef>::begin_const(range), ZoneVector::<MapRef>::end_const(range)) {
                ZoneVector::<MapRef>::push_back(&raw mut inferred_maps, &raw const map);
            }
        }
        Self::remove_impossible_maps(this, lookup_start_object, &raw mut inferred_maps);
        // Check if we have an access o.x or o.x=v where o is the target native
        // contexts' global proxy, and turn that into a direct access to the
        // corresponding global object instead.
        if ZoneVector::<MapRef>::size(&raw const inferred_maps) == 1 {
            let lookup_start_object_map = *ZoneVector::<MapRef>::index(&raw mut inferred_maps, 0);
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
                if !NativeContextRef::global_is_detached(&Self::native_context(this), Self::broker(this)) {
                    let cell = JSGlobalObjectRef::get_property_cell(
                        &NativeContextRef::global_object(&Self::native_context(this), Self::broker(this)),
                        Self::broker(this),
                        NamedAccessFeedback::name(feedback),
                        access_mode,
                    );
                    if !cell.has_value() {
                        return Reducer::no_change();
                    }
                    // Note: The map check generated by ReduceGlobalAccesses ensures that we
                    // will deopt when/if global_is_detached becomes true.
                    return Self::reduce_global_access(
                        this,
                        node,
                        lookup_start_object,
                        receiver,
                        value,
                        NamedAccessFeedback::name(feedback),
                        access_mode,
                        key,
                        cell.deref(),
                        effect.base.to_node_ptr(),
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
                let range = zip_map_ref(NamedAccessFeedback::maps(feedback), NamedAccessFeedback::handlers(feedback));
                let mut begin = iterator_range::<TupleIteratorMapRef>::begin_2(&raw const range);
                let end = iterator_range::<TupleIteratorMapRef>::end_2(&raw const range);
                while TupleIteratorMapRef::ne(&raw const begin, &raw const end) {
                    let (m, h) = TupleIteratorMapRef::deref(&raw const begin).parts();
                    if ObjectRef::equals(&raw const (*m).base.base, map.base.base) {
                        handler = *h;
                        break;
                    }
                    TupleIteratorMapRef::inc(&raw mut begin);
                }
                rt::local!(
                    PropertyAccessInfo,
                    access_info = JSHeapBroker::get_property_access_info(
                        Self::broker(this),
                        map,
                        NamedAccessFeedback::name(feedback),
                        access_mode,
                        handler
                    )
                );
                ZoneVector::<PropertyAccessInfo>::push_back_3(&raw mut access_infos_for_feedback, access_info);
            }
            rt::local!(
                access_info_factory =
                    AccessInfoFactory::construct(Self::broker(this), TFGraph::zone(Self::graph(this)))
            );
            if {
                rt::local!(t = ZoneVector::<PropertyAccessInfo>::construct_copy(&raw const access_infos_for_feedback));
                !AccessInfoFactory::finalize_property_access_infos(
                    access_info_factory,
                    t,
                    access_mode,
                    &raw mut access_infos,
                )
            } {
                return Reducer::no_change();
            }
        }
        // Ensure that {key} matches the specified name (if {key} is given).
        if !key.is_null() {
            Effect::assign(
                &raw mut effect,
                Self::build_check_equals_name(
                    this,
                    NamedAccessFeedback::name(feedback),
                    key,
                    effect.base.to_node_ptr(),
                    &raw mut control,
                ),
            );
        }
        // Collect call nodes to rewire exception edges.
        let mut if_exception_nodes = ZoneVector::<*mut Node>::new(Self::zone(this));
        let mut if_exceptions: *mut ZoneVector<*mut Node> = std::ptr::null_mut::<ZoneVector<*mut Node>>();
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut if_exception) {
            if_exceptions = &raw mut if_exception_nodes;
        }
        let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
        // Check for the monomorphic cases.
        if ZoneVector::<PropertyAccessInfo>::size(&raw const access_infos) == 1 {
            let access_info =
                ZoneVector::<PropertyAccessInfo>::front(&raw mut access_infos) as *const PropertyAccessInfo;
            if receiver != lookup_start_object {
                // Super property access. lookup_start_object is a JSReceiver or
                // null. It can't be a number, a string etc. So trying to build the
                // checks in the "else if" branch doesn't make sense.

                PropertyAccessBuilder::build_check_maps(
                    &raw mut access_builder,
                    lookup_start_object,
                    &raw mut effect,
                    control,
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                    NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                );
                if has_only_string_wrapper_maps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use string_wrapper_length, we need a type_guard
                    // when all input maps are string_wrapper maps.
                    lookup_start_object = Effect::assign(
                        &raw mut effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::string_wrapper()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                } else if has_only_non_resizable_typed_array_maps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use typed_array_length, we need a type_guard
                    // when all input maps are TypedArray maps. We need this only when
                    // all maps are non-RAB/GSAB maps, since typed_array_length only handles
                    // non-RAB/GSAB maps.
                    lookup_start_object = Effect::assign(
                        &raw mut effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::typed_array()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                }
            } else if !PropertyAccessBuilder::try_build_string_check(
                &raw mut access_builder,
                Self::broker(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                &raw mut receiver,
                &raw mut effect,
                control,
            ) && !PropertyAccessBuilder::try_build_number_check(
                &raw mut access_builder,
                Self::broker(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                &raw mut receiver,
                &raw mut effect,
                control,
            ) {
                // Try to build string check or number check if possible. Otherwise build
                // a map check.

                // try_build_string_check and try_build_number_check don't update the receiver
                // if they fail.
                if has_number_maps(Self::broker(this), PropertyAccessInfo::lookup_start_object_maps(access_info)) {
                    // We need to also let Smi {receiver}s through in this case, so
                    // we construct a diamond, guarded by the Sminess of the {receiver}
                    // and if {receiver} is not a Smi just emit a sequence of map checks.
                    let check = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
                        receiver,
                    );
                    let branch = TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(
                            Self::common(this),
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        check,
                        control,
                    );
                    let if_true = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    let etrue = effect.base.to_node_ptr();
                    let if_false = Control::new(TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    ));
                    let mut efalse = effect;
                    PropertyAccessBuilder::build_check_maps(
                        &raw mut access_builder,
                        receiver,
                        &raw mut efalse,
                        if_false,
                        PropertyAccessInfo::lookup_start_object_maps(access_info),
                        NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                    );
                    Control::assign(
                        &raw mut control,
                        TFGraph::new_node_control_node(
                            Self::graph(this),
                            CommonOperatorBuilder::merge(Self::common(this), 2),
                            if_true,
                            if_false,
                        ),
                    );
                    Effect::assign(
                        &raw mut effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                            etrue,
                            efalse,
                            control,
                        ),
                    );
                } else {
                    PropertyAccessBuilder::build_check_maps(
                        &raw mut access_builder,
                        receiver,
                        &raw mut effect,
                        control,
                        PropertyAccessInfo::lookup_start_object_maps(access_info),
                        NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                    );
                }
                if has_only_string_wrapper_maps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use string_wrapper_length, we need a type_guard
                    // when all input maps are string_wrapper maps. Note that, alternatively,
                    // we could have a CheckStringWrapper, but it makes things simpler to
                    // just rely on CheckMaps. This is slightly suboptimal in case the code
                    // contains multiple string wrappers with different properties, but this
                    // should be a rare case.
                    receiver = Effect::assign(
                        &raw mut effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::string_wrapper()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
                    lookup_start_object = receiver;
                } else if has_only_non_resizable_typed_array_maps(
                    Self::broker(this),
                    PropertyAccessInfo::lookup_start_object_maps(access_info),
                ) {
                    // In order to be able to use typed_array_length, we need a type_guard
                    // when all input maps are TypedArray maps. We need this only when
                    // all maps are non-RAB/GSAB maps, since typed_array_length only handles
                    // non-RAB/GSAB maps.
                    receiver = Effect::assign(
                        &raw mut effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::typed_array()),
                            lookup_start_object,
                            effect,
                            control,
                        ),
                    );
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
            let mut continuation = Self::build_property_access(
                this,
                lookup_start_object,
                receiver,
                value,
                context,
                frame_state.base.base.to_node_ptr(),
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
                NamedAccessFeedback::name(feedback),
                if_exceptions,
                access_info,
                access_mode,
                source,
            );
            if !optional::<ValueEffectControl>::to_bool_2(&raw const continuation) {
                // At this point we maybe have added nodes into the graph (e.g. via
                // new_node or BuildCheckMaps) in some cases but we haven't connected them
                // to End since we haven't called replace_with_value. Since they are nodes
                // which are not connected with End, they will be removed by graph
                // trimming.
                return Reducer::no_change();
            }
            value = ValueEffectControl::value(optional::<ValueEffectControl>::arrow_mut(&raw mut continuation));
            Effect::assign(
                &raw mut effect,
                ValueEffectControl::effect(optional::<ValueEffectControl>::arrow_mut(&raw mut continuation)),
            );
            Control::assign(
                &raw mut control,
                ValueEffectControl::control(optional::<ValueEffectControl>::arrow_mut(&raw mut continuation)),
            );
        } else {
            // The final states for every polymorphic branch. We join them with
            // Merge+Phi+effect_phi at the bottom.
            let mut values = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut effects = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut controls = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut receiverissmi_control: *mut Node = std::ptr::null_mut::<Node>();
            let mut receiverissmi_effect = effect.base.to_node_ptr();
            if receiver == lookup_start_object {
                // Check if {receiver} may be a number.
                let mut receiverissmi_possible = false;
                for access_info in rt::each(
                    ZoneVector::<PropertyAccessInfo>::begin(&raw mut access_infos),
                    ZoneVector::<PropertyAccessInfo>::end(&raw mut access_infos),
                ) {
                    if has_number_maps(Self::broker(this), PropertyAccessInfo::lookup_start_object_maps(access_info)) {
                        receiverissmi_possible = true;
                        break;
                    }
                }
                // Handle the case that {receiver} may be a number.
                if receiverissmi_possible {
                    let check = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
                        receiver,
                    );
                    let branch = TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(
                            Self::common(this),
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        check,
                        control,
                    );
                    Control::assign(
                        &raw mut control,
                        TFGraph::new_node_operator_node(
                            Self::graph(this),
                            CommonOperatorBuilder::if_false(Self::common(this)),
                            branch,
                        ),
                    );
                    receiverissmi_control = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    receiverissmi_effect = effect.base.to_node_ptr();
                }
            }
            // Generate code for the various different property access patterns.
            let mut fallthrough_control = control.base.to_node_ptr();
            let mut j: usize = 0;
            while j < ZoneVector::<PropertyAccessInfo>::size(&raw const access_infos) {
                let access_info =
                    ZoneVector::<PropertyAccessInfo>::index(&raw mut access_infos, j) as *const PropertyAccessInfo;
                let this_value = value;
                let mut this_lookup_start_object = lookup_start_object;
                let mut this_receiver = receiver;
                let mut this_effect = effect;
                let mut this_control = Control::new(fallthrough_control);
                // Perform map check on {lookup_start_object}.
                let lookup_start_object_maps = PropertyAccessInfo::lookup_start_object_maps(access_info);
                // Whether to insert a dedicated map_guard node into the
                // effect to be able to learn from the control flow.
                let mut insert_map_guard = true;
                // Check maps for the {lookup_start_object}s.
                if j == ZoneVector::<PropertyAccessInfo>::size(&raw const access_infos).wrapping_sub(1) {
                    // Last map check on the fallthrough control path, do a
                    // conditional eager deoptimization exit here.
                    PropertyAccessBuilder::build_check_maps(
                        &raw mut access_builder,
                        lookup_start_object,
                        &raw mut this_effect,
                        this_control,
                        lookup_start_object_maps,
                        NamedAccessFeedback::has_deprecated_map_without_migration_target(feedback),
                    );
                    fallthrough_control = std::ptr::null_mut::<Node>();
                    // Don't insert a map_guard in this case, as the CheckMaps
                    // node already gives you all the information you need
                    // along the effect chain.
                    insert_map_guard = false;
                } else {
                    // Explicitly branch on the {lookup_start_object_maps}.
                    let maps = ZoneCompactSet::<MapRef>::with_first_map_ref(
                        ZoneVector::<MapRef>::begin_const(lookup_start_object_maps),
                        ZoneVector::<MapRef>::end_const(lookup_start_object_maps),
                        TFGraph::zone(Self::graph(this)),
                    );
                    let check = Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::compare_maps(Self::simplified(this), maps),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    let branch = TFGraph::new_node_control_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(
                            Self::common(this),
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        check,
                        this_control,
                    );
                    fallthrough_control = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    Control::assign(
                        &raw mut this_control,
                        TFGraph::new_node_operator_node(
                            Self::graph(this),
                            CommonOperatorBuilder::if_true(Self::common(this)),
                            branch,
                        ),
                    );
                }
                // The Number case requires special treatment to also deal with Smis.
                if has_number_maps(Self::broker(this), lookup_start_object_maps) {
                    // Join this check with the "receiver is smi" check above.
                    Control::assign(
                        &raw mut this_control,
                        TFGraph::new_node_node_operator_control(
                            Self::graph(this),
                            CommonOperatorBuilder::merge(Self::common(this), 2),
                            this_control,
                            receiverissmi_control,
                        ),
                    );
                    Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_node_control_effect(
                            Self::graph(this),
                            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                            this_effect,
                            receiverissmi_effect,
                            this_control,
                        ),
                    );
                    receiverissmi_control = std::ptr::null_mut::<Node>();
                    receiverissmi_effect = std::ptr::null_mut::<Node>();
                    // The {lookup_start_object} can also be a Smi in this case, so
                    // a map_guard doesn't make sense for this at all.
                    insert_map_guard = false;
                }
                // Introduce a map_guard to learn from this on the effect chain.
                if insert_map_guard {
                    let maps = ZoneCompactSet::<MapRef>::with_first_map_ref(
                        ZoneVector::<MapRef>::begin_const(lookup_start_object_maps),
                        ZoneVector::<MapRef>::end_const(lookup_start_object_maps),
                        TFGraph::zone(Self::graph(this)),
                    );
                    Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::map_guard(Self::simplified(this), maps),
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
                if has_only_string_maps(Self::broker(this), lookup_start_object_maps) {
                    this_receiver = Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::string()),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    this_lookup_start_object = this_receiver;
                } else if has_only_string_wrapper_maps(Self::broker(this), lookup_start_object_maps) {
                    let receiver_is_lookup_start = this_lookup_start_object == this_receiver;
                    this_lookup_start_object = Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::string_wrapper()),
                            lookup_start_object,
                            this_effect,
                            this_control,
                        ),
                    );
                    if receiver_is_lookup_start {
                        this_receiver = this_lookup_start_object;
                    }
                } else if has_only_non_resizable_typed_array_maps(Self::broker(this), lookup_start_object_maps) {
                    let receiver_is_lookup_start = this_lookup_start_object == this_receiver;
                    this_lookup_start_object = Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            CommonOperatorBuilder::type_guard(Self::common(this), Type::typed_array()),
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
                let mut continuation = Self::build_property_access(
                    this,
                    this_lookup_start_object,
                    this_receiver,
                    this_value,
                    context,
                    frame_state.base.base.to_node_ptr(),
                    this_effect.base.to_node_ptr(),
                    this_control.base.to_node_ptr(),
                    NamedAccessFeedback::name(feedback),
                    if_exceptions,
                    access_info,
                    access_mode,
                    source,
                );
                if !optional::<ValueEffectControl>::to_bool_2(&raw const continuation) {
                    // At this point we maybe have added nodes into the graph (e.g. via
                    // new_node or BuildCheckMaps) in some cases but we haven't connected
                    // them to End since we haven't called replace_with_value. Since they are
                    // nodes which are not connected with End, they will be removed by graph
                    // trimming.
                    return Reducer::no_change();
                }
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut values,
                    &mut ValueEffectControl::value(optional::<ValueEffectControl>::arrow_mut(&raw mut continuation)),
                );
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut effects,
                    &mut ValueEffectControl::effect(optional::<ValueEffectControl>::arrow_mut(&raw mut continuation)),
                );
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut controls,
                    &mut ValueEffectControl::control(optional::<ValueEffectControl>::arrow_mut(&raw mut continuation)),
                );
                j += 1;
            }
            // Generate the final merge point for all (polymorphic) branches.
            let control_count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
            if control_count == 0 {
                value = Effect::assign(
                    &raw mut effect,
                    Control::assign(&raw mut control, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph)),
                );
            } else if control_count == 1 {
                value = *ZoneVector::<*mut Node>::front(&raw mut values);
                Effect::assign(&raw mut effect, *ZoneVector::<*mut Node>::front(&raw mut effects));
                Control::assign(&raw mut control, *ZoneVector::<*mut Node>::front(&raw mut controls));
            } else {
                Control::assign(
                    &raw mut control,
                    TFGraph::new_node_with_input_count(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), control_count),
                        control_count,
                        ZoneVector::<*mut Node>::front(&raw mut controls),
                        false,
                    ),
                );
                ZoneVector::<*mut Node>::push_back_move(&raw mut values, &mut control.base.to_node_ptr());
                value = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, control_count),
                    control_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values),
                    false,
                );
                ZoneVector::<*mut Node>::push_back_move(&raw mut effects, &mut control.base.to_node_ptr());
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_with_input_count(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), control_count),
                        control_count.wrapping_add(1),
                        ZoneVector::<*mut Node>::front(&raw mut effects),
                        false,
                    ),
                );
            }
        }
        // Properly rewire if_exception edges if {node} is inside a try-block.
        if !ZoneVector::<*mut Node>::empty(&raw const if_exception_nodes) {
            let if_exception_count = ZoneVector::<*mut Node>::size(if_exceptions) as i32;
            let merge = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), if_exception_count),
                if_exception_count,
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            ZoneVector::<*mut Node>::push_back(if_exceptions, &raw const merge);
            let ephi = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            let phi = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, if_exception, phi, ephi, merge);
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_homomorphic_access(
        this: *mut Self,
        node: *mut Node,
        value: *mut Node,
        feedback: *const HomomorphicPropertyAccessFeedback,
        access_mode: AccessMode,
        key: *mut Node,
    ) -> Reduction {
        if !matches!(access_mode, AccessMode::Load) {
            return Reducer::no_change();
        }
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut lookup_start_object: *mut Node = if matches!(Node::opcode(node), IrOpcodeValue::JSLoadNamedFromSuper) {
            let n = JSLoadNamedFromSuperNode::new(node);
            effect = Self::build_load_prototype_from_object(this, n.home_object().to_node_ptr(), effect, control);
            effect
        } else {
            NodeProperties::get_value_input(node, 0)
        };
        let handler = HomomorphicPropertyAccessFeedback::handler(feedback);
        let is_inobject = BitFieldBool17::decode::<{ BitFieldBool17::MASK_BOOL }>(handler.value() as u32);
        let is_double = BitFieldBool18::decode::<{ BitFieldBool18::MASK_BOOL }>(handler.value() as u32);
        let offset_in_words = BitFieldU32_6_11::decode_u32_3::<{ BitFieldU32_6_11::MASK_U32 }, { BIT_FIELD_SHIFT_6 }>(
            handler.value() as u32,
        ) as i32;
        let descriptor_index = BitFieldU32_19::decode_u32_3::<{ BitFieldU32_19::MASK_U32 }, { BIT_FIELD_SHIFT_19 }>(
            handler.value() as u32,
        ) as i32;
        if descriptor_index as u32 == LoadHandler::ARRAY_LENGTH_FIELD_DESCRIPTOR_INDEX {
            // Emit Smi check
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_heap_object(Self::simplified(this)),
                lookup_start_object,
                effect,
                control,
            );
            lookup_start_object = effect;
            // Emit instance type check for JS_ARRAY_TYPE
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_map(
                        WriteBarrierKind::MapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    ),
                ),
                lookup_start_object,
                effect,
                control,
            );
            let receiver_map = effect;
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_instance_type()),
                receiver_map,
                effect,
                control,
            );
            let receiver_instance_type = effect;
            let check = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                receiver_instance_type,
                JSGraph::constant_no_hole(Self::jsgraph(this), instance_types::JS_ARRAY_TYPE as f64),
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::WrongInstanceType,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
            // Load JSArray length
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_array_length()),
                lookup_start_object,
                effect,
                control,
            );
            let result_value = effect;
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, result_value, effect, control);
            return AdvancedReducer::replace(result_value);
        }
        check_eq_2!(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut WeakHomomorphicFixedArrayRef::length(
                &HomomorphicPropertyAccessFeedback::homomorphic_array(feedback)
            )),
            (*V8_FLAGS.p()).homomorphic_ic_count.to_u32(),
            c"feedback.homomorphic_array().length().value() == static_cast<uint32_t>(v8_flags.homomorphic_ic_count)"
        );
        let check = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_homomorphic(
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
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_object_properties_or_hash(),
                ),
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
            field_access.type_ = Type::union_(Type::non_internal(), Type::other_internal(), Self::zone(this));
        }
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &raw const field_access),
            holder,
            effect,
            control,
        );
        let mut result = effect;
        if is_double {
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_heap_object(Self::simplified(this)),
                result,
                effect,
                control,
            );
            result = effect;
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_map(
                        WriteBarrierKind::MapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    ),
                ),
                result,
                effect,
                control,
            );
            let map = effect;
            let is_heap_number = TFGraph::new_node::<Map>(
                Self::graph(this),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                map,
                JSGraph::heap_number_map_constant(Self::jsgraph(this)),
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::NotAHeapNumber,
                    &FeedbackSource::new(),
                ),
                is_heap_number,
                effect,
                control,
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_heap_number_value()),
                result,
                effect,
                control,
            );
            result = effect;
        }
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, result, effect, control);
        Reducer::changed(result)
    }

    pub unsafe fn reduce_js_load_named(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadNamedNode::new(node);
        let p = n.parameters();
        let receiver = n.object().to_node_ptr();
        let name = NamedAccess::name(p);
        // Check if we have a constant receiver.
        let m = HeapObjectMatcherImpl::new(receiver);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let object = HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base;
            if ObjectRef::is_js_function_with_prototype(&raw const object)
                && ObjectRef::equals(
                    &raw const name.base.base,
                    JSHeapBroker::prototype_string(Self::broker(this)).base.base.base.base,
                )
            {
                // Optimize "prototype" property of functions.
                let function = ObjectRef::as_js_function(&raw const object);
                if !JSFunctionRef::has_instance_prototype(&raw const function, Self::broker(this))
                    || JSFunctionRef::prototype_requires_runtime_lookup(&raw const function, Self::broker(this))
                {
                    return Reducer::no_change();
                }
                let prototype =
                    CompilationDependencies::depend_on_prototype_property(Self::dependencies(this), function);
                let value =
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), prototype.base, Self::broker(this));
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(value);
            } else if ObjectRef::is_string(&raw const object)
                && ObjectRef::equals(
                    &raw const name.base.base,
                    JSHeapBroker::length_string(Self::broker(this)).base.base.base.base,
                )
            {
                // Constant-fold "length" property on constant strings.
                let value = JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    StringRef::length(&ObjectRef::as_string(&raw const object)) as f64,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(value);
            }
        }
        if !(*NamedAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::from_ref_name_ref(name),
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
            &{ *NamedAccess::feedback(p) },
            AccessMode::Load,
        )
    }

    pub unsafe fn reduce_js_load_named_from_super(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadNamedFromSuperNode::new(node);
        let p = n.parameters();
        let name = NamedAccess::name(p);
        if !(*NamedAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::from_ref_name_ref(name),
            MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph),
            &{ *NamedAccess::feedback(p) },
            AccessMode::Load,
        )
    }

    pub unsafe fn reduce_js_get_iterator(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSGetIteratorNode::new(node);
        let p = n.parameters();
        let receiver = n.receiver();
        let context = n.base.context();
        let frame_state = n.base.frame_state();
        let mut effect = n.base.effect();
        let mut control = n.base.control();
        let mut iterator_exception_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut if_exception_merge: *mut Node = std::ptr::null_mut::<Node>();
        let mut if_exception_effect_phi: *mut Node = std::ptr::null_mut::<Node>();
        let mut if_exception_phi: *mut Node = std::ptr::null_mut::<Node>();
        let has_exception_node = NodeProperties::is_exceptional_call(node, &raw mut iterator_exception_node);
        let mut exception_node_index: i32 = 0;
        if has_exception_node {
            // If there exists an if_exception node for the iterator node, we need
            // to merge all the desugared nodes exception. The iterator node will be
            // desugared to load_named, Call, CallRuntime, we can pre-allocate the
            // nodes with 4 inputs here and we use dead_node as a placeholder for the
            // input, which will be replaced.
            // We use dead_node as a placeholder for the original exception node before
            // it's uses are rewired.

            let dead_node = MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph);
            if_exception_merge = TFGraph::new_node_node_node_node_15(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
            );
            if_exception_effect_phi = TFGraph::new_node_node_node_node_14(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                if_exception_merge,
            );
            if_exception_phi = TFGraph::new_node_node_node_node_14(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 5),
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                dead_node,
                if_exception_merge,
            );
            // Rewire the original exception node uses.
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                iterator_exception_node,
                if_exception_phi,
                if_exception_effect_phi,
                if_exception_merge,
            );
            Node::replace_input(if_exception_merge, exception_node_index, iterator_exception_node);
            Node::replace_input(if_exception_effect_phi, exception_node_index, iterator_exception_node);
            Node::replace_input(if_exception_phi, exception_node_index, iterator_exception_node);
            exception_node_index = exception_node_index.wrapping_add(1);
        }
        // Load iterator property operator
        let iterator_symbol = JSHeapBroker::iterator_symbol(Self::broker(this)).base;
        let load_op = JSOperatorBuilder::load_named(
            Self::javascript(this),
            iterator_symbol,
            GetIteratorParameters::load_feedback(p),
        );
        // Lazy deopt of the load iterator property
        // TODO(v8:10047): Use TaggedIndexConstant here once deoptimizer supports it.
        let call_slot =
            JSGraph::smi_constant(Self::jsgraph(this), (*GetIteratorParameters::call_feedback(p)).slot.to_int());
        let call_feedback = JSGraph::heap_constant_no_hole(
            Self::jsgraph(this),
            Handle::<HeapObject>::from_handle::<FeedbackVector>((*GetIteratorParameters::call_feedback(p)).vector),
        );
        let mut lazy_deopt_parameters: [*mut Node; 3] = [receiver.to_node_ptr(), call_slot, call_feedback];
        let lazy_deopt_frame_state = create_stub_builtin_continuation_frame_state(
            Self::jsgraph(this),
            builtin::GetIteratorWithFeedbackLazyDeoptContinuation,
            context.to_node_ptr(),
            &raw mut lazy_deopt_parameters as *const *mut Node,
            arraysize_2!(lazy_deopt_parameters),
            frame_state.base.base.to_node_ptr(),
            ContinuationFrameStateMode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_node_ptr();
        let load_property = TFGraph::new_node_t_node_object::<HeapObject>(
            Self::graph(this),
            load_op,
            receiver,
            n.feedback_vector(),
            context,
            lazy_deopt_frame_state,
            effect,
            control,
        );
        Effect::assign(&raw mut effect, load_property);
        Control::assign(&raw mut control, load_property);
        // Merge the exception path for load_named.
        if has_exception_node {
            let if_exception = TFGraph::new_node_control_effect(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                effect,
                control,
            );
            Node::replace_input(if_exception_merge, exception_node_index, if_exception);
            Node::replace_input(if_exception_phi, exception_node_index, if_exception);
            Node::replace_input(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            Control::assign(
                &raw mut control,
                TFGraph::new_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::if_success(Self::common(this)),
                    control,
                ),
            );
        }
        let check = TFGraph::new_node::<Undefined>(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            load_property,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        let branch = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
            check,
            control,
        );
        let if_not_iterator = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch,
        );
        let mut effect_not_iterator = effect.base.to_node_ptr();
        let mut control_not_iterator = if_not_iterator;
        control_not_iterator = TFGraph::new_node_object_node(
            Self::graph(this),
            JSOperatorBuilder::call_runtime_with_arity(
                Self::javascript(this),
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
            let if_exception = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                effect_not_iterator,
                control_not_iterator,
            );
            Node::replace_input(if_exception_merge, exception_node_index, if_exception);
            Node::replace_input(if_exception_phi, exception_node_index, if_exception);
            Node::replace_input(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control_not_iterator = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                control_not_iterator,
            );
        }
        let throw_node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            call_runtime,
            control_not_iterator,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            throw_node,
        );
        Control::assign(
            &raw mut control,
            TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            ),
        );
        // Eager deopt of call iterator property
        let mut parameters: [*mut Node; 4] = [receiver.to_node_ptr(), load_property, call_slot, call_feedback];
        let eager_deopt_frame_state = create_stub_builtin_continuation_frame_state(
            Self::jsgraph(this),
            builtin::CallIteratorWithFeedback,
            context.to_node_ptr(),
            &raw mut parameters as *const *mut Node,
            arraysize_2!(parameters),
            frame_state.base.base.to_node_ptr(),
            ContinuationFrameStateMode::EAGER,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_node_ptr();
        let deopt_checkpoint = TFGraph::new_node_effect_node_control(
            Self::graph(this),
            CommonOperatorBuilder::checkpoint(Self::common(this)),
            eager_deopt_frame_state,
            effect,
            control,
        );
        Effect::assign(&raw mut effect, deopt_checkpoint);
        // Call iterator property operator
        let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), GetIteratorParameters::call_feedback(p));
        let mode: SpeculationMode = if (*feedback).is_insufficient() {
            SpeculationMode::DisallowSpeculation
        } else {
            CallFeedback::speculation_mode(ProcessedFeedback::as_call(feedback))
        };
        let call_op = JSOperatorBuilder::call(
            Self::javascript(this),
            JSCallOrConstructNode::arity_for_argc(0) as usize,
            &CallFrequency::new(),
            GetIteratorParameters::call_feedback(p),
            ConvertReceiverMode::NotNullOrUndefined,
            mode,
            CallFeedbackRelation::Target,
        );
        // Lazy deopt to check the call result is JSReceiver.
        let call_lazy_deopt_frame_state = create_stub_builtin_continuation_frame_state(
            Self::jsgraph(this),
            builtin::CallIteratorWithFeedbackLazyDeoptContinuation,
            context.to_node_ptr(),
            std::ptr::null::<*mut Node>(),
            0,
            frame_state.base.base.to_node_ptr(),
            ContinuationFrameStateMode::LAZY,
            std::ptr::null::<CanonicalSig>(),
        )
        .base
        .base
        .to_node_ptr();
        let call_property = Effect::assign(
            &raw mut effect,
            Control::assign(
                &raw mut control,
                TFGraph::new_node_object_heap_object(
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
            let if_exception = TFGraph::new_node_control_effect(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                effect,
                control,
            );
            Node::replace_input(if_exception_merge, exception_node_index, if_exception);
            Node::replace_input(if_exception_phi, exception_node_index, if_exception);
            Node::replace_input(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            Control::assign(
                &raw mut control,
                TFGraph::new_node_operator_control(
                    Self::graph(this),
                    CommonOperatorBuilder::if_success(Self::common(this)),
                    control,
                ),
            );
        }
        // If the result is not JSReceiver, throw invalid iterator exception.
        let is_receiver = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
            call_property,
        );
        let branch_node = TFGraph::new_node_control_node(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
            is_receiver,
            control,
        );
        let if_not_receiver = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch_node,
        );
        let mut effect_not_receiver = effect.base.to_node_ptr();
        let mut control_not_receiver = if_not_receiver;
        control_not_receiver = TFGraph::new_node_frame_state(
            Self::graph(this),
            JSOperatorBuilder::call_runtime_with_arity(
                Self::javascript(this),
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
            let if_exception = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                effect_not_receiver,
                control_not_receiver,
            );
            Node::replace_input(if_exception_merge, exception_node_index, if_exception);
            Node::replace_input(if_exception_phi, exception_node_index, if_exception);
            Node::replace_input(if_exception_effect_phi, exception_node_index, if_exception);
            exception_node_index = exception_node_index.wrapping_add(1);
            control_not_receiver = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                control_not_receiver,
            );
        }
        let throw_node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::throw(Self::common(this)),
            call_runtime,
            control_not_receiver,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            throw_node,
        );
        let if_receiver = TFGraph::new_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::if_true(Self::common(this)),
            branch_node,
        );
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            call_property,
            effect.base.to_node_ptr(),
            if_receiver,
        );
        AdvancedReducer::replace(if_receiver)
    }

    pub unsafe fn reduce_js_set_named_property(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSSetNamedPropertyNode::new(node);
        let p = n.parameters();
        if !(*NamedAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::from_ref_name_ref(NamedAccess::name(p)),
            n.value().to_node_ptr(),
            &{ *NamedAccess::feedback(p) },
            AccessMode::Store,
        )
    }

    pub unsafe fn reduce_js_define_named_own_property(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSDefineNamedOwnPropertyNode::new(node);
        let p = n.parameters();
        if !(*DefineNamedOwnPropertyParameters::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            std::ptr::null_mut::<Node>(),
            OptionalRef::<NameRef>::from_ref_name_ref(DefineNamedOwnPropertyParameters::name(p)),
            n.value().to_node_ptr(),
            &{ *DefineNamedOwnPropertyParameters::feedback(p) },
            if DefineNamedOwnPropertyParameters::in_literal(p) {
                AccessMode::StoreInLiteral
            } else {
                AccessMode::Define
            },
        )
    }

    pub unsafe fn reduce_element_access_on_string(
        this: *mut Self,
        node: *mut Node,
        index: *mut Node,
        mut value: *mut Node,
        keyed_mode: *const KeyedAccessMode,
    ) -> Reduction {
        let mut receiver = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        // Strings are immutable in JavaScript.
        if matches!(KeyedAccessMode::access_mode(keyed_mode), AccessMode::Store) {
            return Reducer::no_change();
        }
        // `in` cannot be used on strings.
        if matches!(KeyedAccessMode::access_mode(keyed_mode), AccessMode::Has) {
            return Reducer::no_change();
        }
        // Ensure that the {receiver} is actually a String.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
            receiver,
            effect,
            control,
        );
        receiver = effect;
        // Determine the {receiver} length.
        let length = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
            receiver,
        );
        // Load the single character string from {receiver} or yield undefined
        // if the {index} is out of bounds (depending on the {load_mode}).
        value = Self::build_indexed_string_load(
            this,
            receiver,
            index,
            length,
            &raw mut effect,
            &raw mut control,
            KeyedAccessMode::load_mode(keyed_mode),
        );
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }
}

pub unsafe fn get_typed_array_constant(broker: *mut JSHeapBroker, receiver: *mut Node) -> OptionalRef<JSTypedArrayRef> {
    let m = HeapObjectMatcherImpl::new(receiver);
    if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
        return OptionalRef::from_nullopt_t(NULLOPT);
    }
    let object = HeapObjectMatcherImpl::ref_(&raw const m, broker).base;
    if !ObjectRef::is_js_typed_array(&raw const object) {
        return OptionalRef::from_nullopt_t(NULLOPT);
    }
    let typed_array = ObjectRef::as_js_typed_array(&raw const object);
    if JSTypedArrayRef::is_on_heap(&raw const typed_array) {
        return OptionalRef::from_nullopt_t(NULLOPT);
    }
    OptionalRef::<JSTypedArrayRef>::from_ref_js_typed_array_ref(typed_array)
}

impl JSNativeContextSpecialization {
    pub unsafe fn remove_impossible_maps(this: *const Self, object: *mut Node, maps: *mut ZoneVector<MapRef>) {
        let root_map = Self::infer_root_map(this, object);
        if root_map.has_value()
            && !MapRef::is_abandoned_prototype_map(ArrowOperatorHelper::<MapRef>::arrow(&mut root_map.arrow()))
        {
            ZoneVector::<MapRef>::erase_with_last(
                maps,
                remove_if_map_ref(
                    ZoneVector::<MapRef>::begin(maps),
                    ZoneVector::<MapRef>::end(maps),
                    RemoveImpossibleMapsClosure { root_map, this_: this },
                ),
                ZoneVector::<MapRef>::end(maps),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveImpossibleMapsClosure {
    pub root_map: OptionalRef<MapRef>,
    pub this_: *const JSNativeContextSpecialization,
}

impl RemoveImpossibleMapsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        MapRef::is_abandoned_prototype_map(&raw const map)
            || !ObjectRef::equals(
                &MapRef::find_root_map(&raw const map, JSNativeContextSpecialization::broker((*this).this_)).base.base,
                (*this).root_map.deref().base.base,
            )
    }
}

impl Call<MapRef, bool, 0, (), 0> for RemoveImpossibleMapsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { RemoveImpossibleMapsClosure::call(this, map) }
}

impl JSNativeContextSpecialization {
    /// Possibly refine the feedback using inferred map information from the graph.
    pub unsafe fn try_refine_element_access_feedback(
        this: *const Self,
        feedback: *const ElementAccessFeedback,
        receiver: *mut Node,
        effect: Effect,
    ) -> *const ElementAccessFeedback {
        let access_mode = KeyedAccessMode::access_mode(&ElementAccessFeedback::keyed_mode(feedback));
        let use_inference = matches!(access_mode, AccessMode::Load | AccessMode::Has);
        if !use_inference {
            return feedback;
        }
        let mut inferred_maps = ZoneVector::<MapRef>::new(Self::zone(this));
        if !Self::infer_maps(this, receiver, effect, &raw mut inferred_maps) {
            return feedback;
        }
        Self::remove_impossible_maps(this, receiver, &raw mut inferred_maps);
        // TODO(neis): After Refine, the resulting feedback can still contain
        // impossible maps when a target is kept only because more than one of its
        // sources was inferred. Think of a way to completely rule out impossible
        // maps.
        ElementAccessFeedback::refine(feedback, Self::broker(this), &raw const inferred_maps)
    }

    pub unsafe fn reduce_element_access(
        this: *mut Self,
        node: *mut Node,
        index: *mut Node,
        mut value: *mut Node,
        feedback: *const ElementAccessFeedback,
    ) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 0);
        let mut effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        let mut control = Control::new(NodeProperties::get_control_input(node, 0));
        let context = NodeProperties::get_context_input(node);
        let frame_state = FrameState::new(NodeProperties::get_frame_state_input(node));
        // TODO(neis): It's odd that we do optimizations below that don't really care
        // about the feedback, but we don't do them when the feedback is megamorphic.
        if ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(feedback)) {
            return Reducer::no_change();
        }
        let refined_feedback = Self::try_refine_element_access_feedback(this, feedback, receiver, effect);
        let mut language_mode = LanguageMode::Sloppy;
        // Only stores (via Proxy) care about strict mode.
        if matches!(Node::opcode(node), IrOpcodeValue::JSSetKeyedProperty) {
            language_mode = PropertyAccess::language_mode(JSSetKeyedPropertyNode::new(node).parameters());
        }
        let access_mode = KeyedAccessMode::access_mode(&ElementAccessFeedback::keyed_mode(refined_feedback));
        if matches!(access_mode, AccessMode::Load | AccessMode::Has)
            && matches!(Node::opcode(receiver), IrOpcodeValue::HeapConstant)
        {
            let reduction = Self::reduce_element_load_from_heap_constant(
                this,
                node,
                index,
                access_mode,
                KeyedAccessMode::load_mode(&ElementAccessFeedback::keyed_mode(refined_feedback)),
            );
            if reduction.changed() {
                return reduction;
            }
        }
        if !ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(refined_feedback))
            && ElementAccessFeedback::has_only_string_maps(refined_feedback, Self::broker(this))
        {
            return Self::reduce_element_access_on_string(
                this,
                node,
                index,
                value,
                &ElementAccessFeedback::keyed_mode(refined_feedback),
            );
        }
        rt::local!(
            access_info_factory = AccessInfoFactory::construct(Self::broker(this), TFGraph::zone(Self::graph(this)))
        );
        let mut access_infos = ZoneVector::<ElementAccessInfo>::new(Self::zone(this));
        if !AccessInfoFactory::compute_element_access_infos(
            access_info_factory,
            refined_feedback,
            &raw mut access_infos,
        ) || ZoneVector::<ElementAccessInfo>::empty(&raw const access_infos)
        {
            return Reducer::no_change();
        }
        // Do not optimize AccessMode::Define for typed arrays.
        if matches!(access_mode, AccessMode::Define) {
            for access_info in rt::each(
                ZoneVector::<ElementAccessInfo>::begin(&raw mut access_infos),
                ZoneVector::<ElementAccessInfo>::end(&raw mut access_infos),
            ) {
                if is_typed_array_or_rab_gsab_typed_array_elements_kind(ElementAccessInfo::elements_kind(access_info)) {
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
            let mut prototype_maps = ZoneVector::<MapRef>::new(Self::zone(this));
            for access_info in rt::each(
                ZoneVector::<ElementAccessInfo>::begin(&raw mut access_infos),
                ZoneVector::<ElementAccessInfo>::end(&raw mut access_infos),
            ) {
                let range = ElementAccessInfo::lookup_start_object_maps(access_info);
                for mut receiver_map in
                    rt::values(ZoneVector::<MapRef>::begin_const(range), ZoneVector::<MapRef>::end_const(range))
                {
                    // If the {receiver_map} has a prototype and its elements backing
                    // store is either holey, or we have a potentially growing store,
                    // then we need to check that all prototypes have stable maps with
                    // no element accessors and no throwing behavior for elements (and we
                    // need to guard against changes to that below).
                    if (is_holey_or_dictionary_elements_kind(MapRef::elements_kind(&raw const receiver_map))
                        || store_mode_can_grow(KeyedAccessMode::store_mode(&ElementAccessFeedback::keyed_mode(
                            feedback,
                        ))))
                        && !ElementAccessInfo::is_proxy_on_prototype(access_info)
                        && !MapRef::prototypes_elements_do_not_have_accessors_or_throw(
                            &raw mut receiver_map,
                            Self::broker(this),
                            &raw mut prototype_maps,
                        )
                    {
                        return Reducer::no_change();
                    }
                }
            }
            for prototype_map in rt::values(
                ZoneVector::<MapRef>::begin(&raw mut prototype_maps),
                ZoneVector::<MapRef>::end(&raw mut prototype_maps),
            ) {
                CompilationDependencies::depend_on_stable_map(Self::dependencies(this), prototype_map);
            }
        } else if matches!(access_mode, AccessMode::Has) {
            // If we have any fast arrays, we need to check and depend on
            // NoElementsProtector.
            for access_info in rt::each(
                ZoneVector::<ElementAccessInfo>::begin(&raw mut access_infos),
                ZoneVector::<ElementAccessInfo>::end(&raw mut access_infos),
            ) {
                if is_fast_elements_kind(ElementAccessInfo::elements_kind(access_info)) {
                    if !CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this)) {
                        return Reducer::no_change();
                    }
                    break;
                }
            }
        }
        // Collect call nodes to rewire exception edges.
        let mut if_exception_nodes = ZoneVector::<*mut Node>::new(Self::zone(this));
        let mut if_exceptions: *mut ZoneVector<*mut Node> = std::ptr::null_mut::<ZoneVector<*mut Node>>();
        let mut if_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::is_exceptional_call(node, &raw mut if_exception) {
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
                let sources = ZoneCompactSet::<MapRef>::with_first_map_ref(
                    ZoneVector::<MapRef>::begin_const(ElementAccessInfo::transition_sources(access_info)),
                    ZoneVector::<MapRef>::end_const(ElementAccessInfo::transition_sources(access_info)),
                    TFGraph::zone(Self::graph(this)),
                );
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_effect_node_control(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::transition_elements_kind_or_check_map(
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
                PropertyAccessBuilder::build_check_maps(
                    &raw mut access_builder,
                    receiver,
                    &raw mut effect,
                    control,
                    ElementAccessInfo::lookup_start_object_maps(access_info),
                    false,
                );
            }
            // Access the actual element.
            let continuation = Self::build_element_access(
                this,
                receiver,
                index,
                value,
                effect.base.to_node_ptr(),
                control.base.to_node_ptr(),
                context,
                access_info,
                language_mode,
                &ElementAccessFeedback::keyed_mode(feedback),
                if_exceptions,
                frame_state.base.base.to_node_ptr(),
            );
            value = ValueEffectControl::value(&raw const continuation);
            Effect::assign(&raw mut effect, ValueEffectControl::effect(&raw const continuation));
            Control::assign(&raw mut control, ValueEffectControl::control(&raw const continuation));
        } else {
            // The final states for every polymorphic branch. We join them with
            // Merge+Phi+effect_phi at the bottom.
            let mut values = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut effects = ZoneVector::<*mut Node>::new(Self::zone(this));
            let mut controls = ZoneVector::<*mut Node>::new(Self::zone(this));
            // Generate code for the various different element access patterns.
            let mut fallthrough_control = control.base.to_node_ptr();
            let mut j: usize = 0;
            while j < ZoneVector::<ElementAccessInfo>::size(&raw const access_infos) {
                let access_info =
                    ZoneVector::<ElementAccessInfo>::index(&raw mut access_infos, j) as *const ElementAccessInfo;
                let this_receiver = receiver;
                let this_value = value;
                let this_index = index;
                let mut this_effect = effect;
                let mut this_control = Control::new(fallthrough_control);
                // Perform possible elements kind transitions.
                let transition_target =
                    *ZoneVector::<MapRef>::front_const(ElementAccessInfo::lookup_start_object_maps(access_info));
                let range = ElementAccessInfo::transition_sources(access_info);
                for transition_source in
                    rt::values(ZoneVector::<MapRef>::begin_const(range), ZoneVector::<MapRef>::end_const(range))
                {
                    Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::transition_elements_kind(
                                Self::simplified(this),
                                ElementsTransition::new(
                                    if is_simple_map_change_transition(
                                        MapRef::elements_kind(&raw const transition_source),
                                        MapRef::elements_kind(&raw const transition_target),
                                    ) {
                                        ElementsTransitionMode::FastTransition
                                    } else {
                                        ElementsTransitionMode::SlowTransition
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
                    PropertyAccessBuilder::build_check_maps(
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
                    let maps = ZoneCompactSet::<MapRef>::with_first_map_ref(
                        ZoneVector::<MapRef>::begin_const(receiver_maps),
                        ZoneVector::<MapRef>::end_const(receiver_maps),
                        TFGraph::zone(Self::graph(this)),
                    );
                    let check = Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::compare_maps(Self::simplified(this), maps),
                            receiver,
                            this_effect,
                            fallthrough_control,
                        ),
                    );
                    let branch = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(
                            Self::common(this),
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        check,
                        fallthrough_control,
                    );
                    fallthrough_control = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    Control::assign(
                        &raw mut this_control,
                        TFGraph::new_node_operator_node(
                            Self::graph(this),
                            CommonOperatorBuilder::if_true(Self::common(this)),
                            branch,
                        ),
                    );
                    // Introduce a map_guard to learn from this on the effect chain.
                    Effect::assign(
                        &raw mut this_effect,
                        TFGraph::new_node_effect_node_control(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::map_guard(Self::simplified(this), maps),
                            receiver,
                            this_effect,
                            this_control,
                        ),
                    );
                }
                // Access the actual element.
                let continuation = Self::build_element_access(
                    this,
                    this_receiver,
                    this_index,
                    this_value,
                    this_effect.base.to_node_ptr(),
                    this_control.base.to_node_ptr(),
                    context,
                    access_info,
                    language_mode,
                    &ElementAccessFeedback::keyed_mode(feedback),
                    if_exceptions,
                    frame_state.base.base.to_node_ptr(),
                );
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut values,
                    &mut ValueEffectControl::value(&raw const continuation),
                );
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut effects,
                    &mut ValueEffectControl::effect(&raw const continuation),
                );
                ZoneVector::<*mut Node>::push_back_move(
                    &raw mut controls,
                    &mut ValueEffectControl::control(&raw const continuation),
                );
                j += 1;
            }
            // Generate the final merge point for all (polymorphic) branches.
            let control_count = ZoneVector::<*mut Node>::size(&raw const controls) as i32;
            if control_count == 0 {
                value = Effect::assign(
                    &raw mut effect,
                    Control::assign(&raw mut control, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph)),
                );
            } else if control_count == 1 {
                value = *ZoneVector::<*mut Node>::front(&raw mut values);
                Effect::assign(&raw mut effect, *ZoneVector::<*mut Node>::front(&raw mut effects));
                Control::assign(&raw mut control, *ZoneVector::<*mut Node>::front(&raw mut controls));
            } else {
                Control::assign(
                    &raw mut control,
                    TFGraph::new_node_with_input_count(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), control_count),
                        control_count,
                        ZoneVector::<*mut Node>::front(&raw mut controls),
                        false,
                    ),
                );
                ZoneVector::<*mut Node>::push_back_move(&raw mut values, &mut control.base.to_node_ptr());
                value = TFGraph::new_node_with_input_count(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, control_count),
                    control_count.wrapping_add(1),
                    ZoneVector::<*mut Node>::front(&raw mut values),
                    false,
                );
                ZoneVector::<*mut Node>::push_back_move(&raw mut effects, &mut control.base.to_node_ptr());
                Effect::assign(
                    &raw mut effect,
                    TFGraph::new_node_with_input_count(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), control_count),
                        control_count.wrapping_add(1),
                        ZoneVector::<*mut Node>::front(&raw mut effects),
                        false,
                    ),
                );
            }
        }
        // Properly rewire if_exception edges if {node} is inside a try-block.
        if !ZoneVector::<*mut Node>::empty(&raw const if_exception_nodes) {
            let if_exception_count = ZoneVector::<*mut Node>::size(if_exceptions) as i32;
            let merge = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), if_exception_count),
                if_exception_count,
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            ZoneVector::<*mut Node>::push_back(if_exceptions, &raw const merge);
            let ephi = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            let phi = TFGraph::new_node_with_input_count(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, if_exception_count),
                if_exception_count.wrapping_add(1),
                ZoneVector::<*mut Node>::front(if_exceptions),
                false,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, if_exception, phi, ephi, merge);
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            value,
            effect.base.to_node_ptr(),
            control.base.to_node_ptr(),
        );
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_element_load_from_heap_constant(
        this: *mut Self,
        node: *mut Node,
        key: *mut Node,
        access_mode: AccessMode,
        load_mode: KeyedAccessLoadMode,
    ) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let mut control = NodeProperties::get_control_input(node, 0);
        let mreceiver = HeapObjectMatcherImpl::new(receiver);
        let receiver_ref = HeapObjectMatcherImpl::ref_(&raw const mreceiver, Self::broker(this));
        // The 'in' operator throws a type_error on primitive values.
        if ObjectRef::is_null(&raw const receiver_ref.base)
            || ObjectRef::is_undefined(&raw const receiver_ref.base)
            || (ObjectRef::is_string(&raw const receiver_ref.base) && matches!(access_mode, AccessMode::Has))
        {
            return Reducer::no_change();
        }
        // Check whether we're accessing a known element on the {receiver} and can
        // constant-fold the load.
        let mkey = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(key);
        if FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is_integer(&raw const mkey)
            && FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::is_in_range(
                &raw const mkey,
                &0.0,
                &(JSObject::MAX_ELEMENT_INDEX as f64),
            )
        {
            const { assert!(JSObject::MAX_ELEMENT_INDEX <= MAX_UINT32) };
            let index: u32 = rt::f64_to_u32(
                *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&raw const mkey.base),
            );
            let mut element = OptionalRef::<ObjectRef>::new();
            if ObjectRef::is_js_object(&raw const receiver_ref.base) {
                let jsobject_ref = ObjectRef::as_js_object(&raw const receiver_ref.base);
                let elements = JSObjectRef::elements(&raw const jsobject_ref, Self::broker(this), RELAXED_LOAD);
                if elements.has_value() {
                    element = JSObjectRef::get_own_constant_element(
                        &raw const jsobject_ref,
                        Self::broker(this),
                        elements.deref(),
                        index,
                        Self::dependencies(this),
                    );
                    if !element.has_value() && ObjectRef::is_js_array(&raw const receiver_ref.base) {
                        // We didn't find a constant element, but if the receiver is a
                        // cow-array we can exploit the fact that any future write to the
                        // element will replace the whole elements storage.
                        element = JSArrayRef::get_own_cow_element(
                            &ObjectRef::as_js_array(&raw const receiver_ref.base),
                            Self::broker(this),
                            elements.deref(),
                            index,
                        );
                        if element.has_value() {
                            effect = TFGraph::new_node_node_node_operator_3(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::load_field(
                                    Self::simplified(this),
                                    &AccessBuilder::for_js_object_elements(),
                                ),
                                receiver,
                                effect,
                                control,
                            );
                            let actual_elements = effect;
                            let check = TFGraph::new_node_node_operator_node(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                                actual_elements,
                                JSGraph::constant_no_hole_object_ref(
                                    Self::jsgraph(this),
                                    elements.deref().base.base,
                                    Self::broker(this),
                                ),
                            );
                            effect = TFGraph::new_node_node_node_operator_3(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_if(
                                    Self::simplified(this),
                                    DeoptimizeReason::CowArrayElementsChanged,
                                    &FeedbackSource::new(),
                                ),
                                check,
                                effect,
                                control,
                            );
                        }
                    }
                }
            } else if ObjectRef::is_string(&raw const receiver_ref.base) {
                element = StringRef::get_char_as_string_or_undefined(
                    &ObjectRef::as_string(&raw const receiver_ref.base),
                    Self::broker(this),
                    index,
                );
            }
            if element.has_value() {
                let value: *mut Node = if matches!(access_mode, AccessMode::Has) {
                    JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr()
                } else {
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        element.deref_object_ref(),
                        Self::broker(this),
                    )
                };
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
                return AdvancedReducer::replace(value);
            }
        }
        // For constant Strings we can eagerly strength-reduce the keyed
        // accesses using the known length, which doesn't change.
        if ObjectRef::is_string(&raw const receiver_ref.base) {
            // Ensure that {key} is less than {receiver} length.
            let length = JSGraph::constant_no_hole(
                Self::jsgraph(this),
                StringRef::length(&ObjectRef::as_string(&raw const receiver_ref.base)) as f64,
            );
            // Load the single character string from {receiver} or yield
            // undefined if the {key} is out of bounds (depending on the
            // {load_mode}).
            let value = Self::build_indexed_string_load(
                this,
                receiver,
                key,
                length,
                &raw mut effect,
                &raw mut control,
                load_mode,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    /// In the case of non-keyed (named) accesses, pass the name as {static_name}
    /// and use {nullptr} for {key} (load/store modes are irrelevant).
    pub unsafe fn reduce_property_access(
        this: *mut Self,
        node: *mut Node,
        key: *mut Node,
        static_name: OptionalRef<NameRef>,
        value: *mut Node,
        source: *const FeedbackSource,
        access_mode: AccessMode,
    ) -> Reduction {
        let mut feedback = JSHeapBroker::get_feedback_for_property_access(
            Self::broker(this),
            source,
            access_mode,
            static_name,
            (*V8_FLAGS.p()).homomorphic_ic.to_bool(),
        );
        if matches!((*feedback).kind(), ProcessedFeedbackKind::ElementAccess)
            && ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(
                ProcessedFeedback::as_element_access(feedback),
            ))
        {
            let m_key = HeapObjectMatcherImpl::new(key);
            if ValueMatcherHeapObject::has_resolved_value(&raw const m_key.base)
                && ObjectRef::is_name(&HeapObjectMatcherImpl::ref_(&raw const m_key, Self::broker(this)).base)
            {
                let name_key =
                    ObjectRef::as_name(&HeapObjectMatcherImpl::ref_(&raw const m_key, Self::broker(this)).base);
                if NameRef::is_unique_name(&raw const name_key)
                    && !Name::is_array_index(NameRef::object(&raw const name_key).arrow().arrow())
                {
                    feedback = ElementAccessFeedback::refine_name_ref(
                        ProcessedFeedback::as_element_access(feedback),
                        Self::broker(this),
                        ObjectRef::as_name(&HeapObjectMatcherImpl::ref_(&raw const m_key, Self::broker(this)).base),
                    ) as *const ProcessedFeedback;
                }
            }
        }
        match (*feedback).kind() {
            ProcessedFeedbackKind::Insufficient => Self::reduce_eager_deoptimize(
                this,
                node,
                DeoptimizeReason::InsufficientTypeFeedbackForGenericNamedAccess,
            ),
            ProcessedFeedbackKind::Proxy => Reducer::no_change(),
            ProcessedFeedbackKind::NamedAccess => Self::reduce_named_access(
                this,
                node,
                value,
                ProcessedFeedback::as_named_access(feedback),
                access_mode,
                source,
                key,
            ),
            ProcessedFeedbackKind::HomomorphicPropertyAccess => Self::reduce_homomorphic_access(
                this,
                node,
                value,
                ProcessedFeedback::as_homomorphic_property_access(feedback),
                access_mode,
                key,
            ),
            ProcessedFeedbackKind::MegaDOMPropertyAccess => Self::reduce_mega_dom_property_access(
                this,
                node,
                value,
                ProcessedFeedback::as_mega_dom_property_access(feedback),
                source,
            ),
            ProcessedFeedbackKind::ElementAccess => {
                Self::reduce_element_access(this, node, key, value, ProcessedFeedback::as_element_access(feedback))
            }
            _ => unreachable!(),
        }
    }

    pub unsafe fn reduce_eager_deoptimize(this: *mut Self, node: *mut Node, reason: DeoptimizeReason) -> Reduction {
        if bitand_4::<JSNativeContextSpecializationFlag, u32>(
            Self::flags(this),
            JSNativeContextSpecializationFlag::BailoutOnUninitialized,
        )
        .not_3()
        {
            return Reducer::no_change();
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let frame_state =
            NodeProperties::find_frame_state_before(node, MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph));
        let deoptimize = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::deoptimize(Self::common(this), reason, &FeedbackSource::new()),
            frame_state,
            effect,
            control,
        );
        AdvancedReducer::merge_control_to_end(
            this as *mut AdvancedReducer,
            Self::graph(this),
            Self::common(this),
            deoptimize,
        );
        Node::trim_input_count(node, 0);
        NodeProperties::change_op(node, CommonOperatorBuilder::dead(Self::common(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_js_has_property(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSHasPropertyNode::new(node);
        let p = n.parameters();
        let value = MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph);
        if !(*PropertyAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            n.key().to_node_ptr(),
            OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
            value,
            &{ *PropertyAccess::feedback(p) },
            AccessMode::Has,
        )
    }

    pub unsafe fn reduce_js_load_property_with_enumerated_key(this: *mut Self, node: *mut Node) -> Reduction {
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

        let mut receiver = NodeProperties::get_value_input(node, 0);
        let name = JSForInNextNode::new(NodeProperties::get_value_input(node, 1));
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if !matches!(ForInParameters::mode(name.parameters()), ForInMode::UseEnumCacheKeysAndIndices) {
            return Reducer::no_change();
        }
        let mut object = name.receiver().to_node_ptr();
        let cache_type = name.cache_type().to_node_ptr();
        let index = name.index().to_node_ptr();
        let mut check_receiver = false;
        if matches!(Node::opcode(object), IrOpcodeValue::JSToObject)
            && NodeProperties::get_value_input(object, 0) == receiver
        {
            if !NodeProperties::can_be_primitive(Self::broker(this), receiver, Effect::new(effect)) {
                object = receiver;
            } else if matches!(to_object_mode_of(Node::op(object)), ToObjectMode::ForInOrWith) {
                object = receiver;
                check_receiver = true;
            }
        }
        let mut speculating_object_is_receiver = false;
        if object == receiver {
            if check_receiver {
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_receiver(Self::simplified(this)),
                    receiver,
                    effect,
                    control,
                );
                receiver = effect;
            }
        } else {
            let n = JSLoadPropertyNode::new(node);
            let p = n.parameters();
            let feedback = JSHeapBroker::get_feedback_for_property_access(
                Self::broker(this),
                &{ *PropertyAccess::feedback(p) },
                AccessMode::Load,
                OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
                (*V8_FLAGS.p()).homomorphic_ic.to_bool(),
            );
            // When the feedback is uninitialized, it is either a load from a
            // {GetEnumeratedKeyedProperty} which always hits the enum cache, or a
            // keyed load that had never been reached. In either case, we can check
            // the map of the receiver and use the enum cache if the map match the
            // {cache_type}.
            if !matches!((*feedback).kind(), ProcessedFeedbackKind::Insufficient) {
                return Reducer::no_change();
            }
            // Ensure that {receiver} is a HeapObject.
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_heap_object(Self::simplified(this)),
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
        if !NodeProperties::no_observable_side_effect_between(effect, name.base.base.to_node_ptr())
            || speculating_object_is_receiver
        {
            // Check that the {receiver} map is still valid.
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_map(
                        WriteBarrierKind::MapWriteBarrier,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false),
                    ),
                ),
                receiver,
                effect,
                control,
            );
            let receiver_map = effect;
            let check = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                receiver_map,
                cache_type,
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::WrongMap,
                    &FeedbackSource::new(),
                ),
                check,
                effect,
                control,
            );
        }
        // Load the enum cache indices from the {cache_type}.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_descriptors()),
            cache_type,
            effect,
            control,
        );
        let descriptor_array = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_descriptor_array_enum_cache(),
            ),
            descriptor_array,
            effect,
            control,
        );
        let enum_cache = effect;
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_enum_cache_indices()),
            enum_cache,
            effect,
            control,
        );
        let enum_indices = effect;
        // Ensure that the {enum_indices} are valid.
        let check = TFGraph::new_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
            TFGraph::new_node::<FixedArray>(
                Self::graph(this),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                enum_indices,
                JSGraph::empty_fixed_array_constant(Self::jsgraph(this)),
            ),
        );
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::check_if(
                Self::simplified(this),
                DeoptimizeReason::WrongEnumIndices,
                &FeedbackSource::new(),
            ),
            check,
            effect,
            control,
        );
        // Determine the key from the {enum_indices}.
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_element(
                Self::simplified(this),
                &AccessBuilder::for_fixed_array_element_with_kind(ElementsKind::PACKED_SMI_ELEMENTS),
            ),
            enum_indices,
            index,
            effect,
            control,
        );
        let key = effect;
        // Load the actual field value.
        effect = TFGraph::new_node_node_node_node_16(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field_by_index(Self::simplified(this)),
            receiver,
            key,
            effect,
            control,
        );
        let value = effect;
        AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, value, effect, control);
        AdvancedReducer::replace(value)
    }

    pub unsafe fn reduce_js_load_property(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSLoadPropertyNode::new(node);
        let p = n.parameters();
        let name = n.key().to_node_ptr();
        if matches!(Node::opcode(name), IrOpcodeValue::JSForInNext) {
            let reduction = Self::reduce_js_load_property_with_enumerated_key(this, node);
            if reduction.changed() {
                return reduction;
            }
        }
        if !(*PropertyAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        let value = MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph);
        Self::reduce_property_access(
            this,
            node,
            name,
            OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
            value,
            &{ *PropertyAccess::feedback(p) },
            AccessMode::Load,
        )
    }

    pub unsafe fn reduce_js_set_keyed_property(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSSetKeyedPropertyNode::new(node);
        let p = n.parameters();
        if !(*PropertyAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            n.key().to_node_ptr(),
            OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            &{ *PropertyAccess::feedback(p) },
            AccessMode::Store,
        )
    }

    pub unsafe fn reduce_js_define_keyed_own_property(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSDefineKeyedOwnPropertyNode::new(node);
        let p = n.parameters();
        if !(*PropertyAccess::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            n.key().to_node_ptr(),
            OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            &{ *PropertyAccess::feedback(p) },
            AccessMode::Define,
        )
    }

    /// Helpers for accessor inlining.
    pub unsafe fn inline_property_getter_call(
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
        let constant = PropertyAccessInfo::constant(access_info).value_object_ref();
        if PropertyAccessInfo::is_dictionary_proto_accessor_constant(access_info) {
            // For fast mode holders we recorded dependencies in build_property_load.
            let range = PropertyAccessInfo::lookup_start_object_maps(access_info);
            for map in rt::values(ZoneVector::<MapRef>::begin_const(range), ZoneVector::<MapRef>::end_const(range)) {
                CompilationDependencies::depend_on_constant_in_dictionary_prototype_chain(
                    Self::dependencies(this),
                    map,
                    PropertyAccessInfo::name(access_info),
                    constant,
                    PropertyKind::Accessor,
                );
            }
        }
        let target = JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), constant, Self::broker(this));
        // Introduce the call to the getter function.
        let value: *mut Node = if ObjectRef::is_js_function(&raw const constant) {
            let feedback = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            {
                let mut t = rt::room!(CallFrequency);
                let mut t_2 = rt::room!(FeedbackSource);
                *control = TFGraph::new_node_node_node_node_13(
                    Self::graph(this),
                    JSOperatorBuilder::call(
                        JSGraph::javascript(Self::jsgraph(this)),
                        JSCallOrConstructNode::arity_for_argc(0) as usize,
                        {
                            t = CallFrequency::new();
                            &raw const t
                        },
                        {
                            t_2 = FeedbackSource::new();
                            &raw const t_2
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
                *effect = *control;
                *effect
            }
        } else {
            // Disable optimizations for super ICs using API getters, so that we get
            // the correct receiver checks.
            if receiver != lookup_start_object {
                return std::ptr::null_mut::<Node>();
            }
            Self::inline_api_call(
                this,
                receiver,
                frame_state,
                std::ptr::null_mut::<Node>(),
                effect,
                control,
                ObjectRef::as_function_template_info(&raw const constant),
                &FeedbackSource::new(),
            )
        };
        // Remember to rewire the if_exception edge if this is inside a try-block.
        if !if_exceptions.is_null() {
            // Create the appropriate IfException/IfSuccess projections.
            let if_exception = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                *control,
                *effect,
            );
            let if_success = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                *control,
            );
            ZoneVector::<*mut Node>::push_back(if_exceptions, &raw const if_exception);
            *control = if_success;
        }
        value
    }

    pub unsafe fn inline_property_setter_call(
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
        let constant = PropertyAccessInfo::constant(access_info).value_object_ref();
        let target = JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), constant, Self::broker(this));
        // Introduce the call to the setter function.
        if ObjectRef::is_js_function(&raw const constant) {
            let feedback = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            {
                let mut t = rt::room!(CallFrequency);
                let mut t_2 = rt::room!(FeedbackSource);
                *control = TFGraph::new_node_node_node_node_12(
                    Self::graph(this),
                    JSOperatorBuilder::call(
                        JSGraph::javascript(Self::jsgraph(this)),
                        JSCallOrConstructNode::arity_for_argc(1) as usize,
                        {
                            t = CallFrequency::new();
                            &raw const t
                        },
                        {
                            t_2 = FeedbackSource::new();
                            &raw const t_2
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
                *effect = *control;
            }
        } else {
            Self::inline_api_call(
                this,
                receiver,
                frame_state,
                value,
                effect,
                control,
                ObjectRef::as_function_template_info(&raw const constant),
                &FeedbackSource::new(),
            );
        }
        // Remember to rewire the if_exception edge if this is inside a try-block.
        if !if_exceptions.is_null() {
            // Create the appropriate IfException/IfSuccess projections.
            let if_exception = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_exception(Self::common(this)),
                *control,
                *effect,
            );
            let if_success = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                *control,
            );
            ZoneVector::<*mut Node>::push_back(if_exceptions, &raw const if_exception);
            *control = if_success;
        }
    }
}

pub unsafe fn push_regular_api_call_inputs(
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
    let no_profiling = CompilationDependencies::depend_on_no_profiling_protector(JSHeapBroker::dependencies(broker));
    let call_api_callback = Builtins::CallableFor(
        JSGraph::isolate(jsgraph),
        if no_profiling { builtin::CallApiCallbackOptimizedNoProfiling } else { builtin::CallApiCallbackOptimized },
    );
    rt::local!(
        ZoneVector<CFunctionInfoWithDetails>,
        overloads = FunctionTemplateInfoRef::c_functions_with_signatures(&raw const function_template_info, broker)
    );
    let overloads_count = ZoneVector::<CFunctionInfoWithDetails>::size(overloads) as u32;
    let mut c_functions = ZoneVector::<usize>::with_size_usize(
        overloads_count as usize,
        MachineGraph::zone(jsgraph as *const MachineGraph),
    );
    let mut c_signatures = ZoneVector::<*const CFunctionInfo>::with_size_c_function_info(
        overloads_count as usize,
        MachineGraph::zone(jsgraph as *const MachineGraph),
    );
    for i in 0..overloads_count {
        *ZoneVector::<usize>::index(&raw mut c_functions, i as usize) =
            (*ZoneVector::<CFunctionInfoWithDetails>::index_const(overloads, i as usize)).address;
        *ZoneVector::<*const CFunctionInfo>::index(&raw mut c_signatures, i as usize) =
            (*ZoneVector::<CFunctionInfoWithDetails>::index_const(overloads, i as usize)).signature;
    }
    let func_templ = JSGraph::heap_constant_no_hole(
        jsgraph,
        Handle::<HeapObject>::from_handle::<FunctionTemplateInfo>(FunctionTemplateInfoRef::object(
            &raw const function_template_info,
        )),
    );
    let mut function = ApiFunction::new(FunctionTemplateInfoRef::callback(&raw const function_template_info, broker));
    let function_reference = TFGraph::new_node_2(
        MachineGraph::graph(jsgraph as *const MachineGraph),
        CommonOperatorBuilder::external_constant(
            MachineGraph::common(jsgraph as *const MachineGraph),
            &ExternalReference::create_isolate(
                JSGraph::isolate(jsgraph),
                &raw mut function,
                ExternalReferenceType::DIRECT_API_CALL,
                ZoneVector::<usize>::data(&raw mut c_functions),
                ZoneVector::<*const CFunctionInfo>::data(&raw mut c_signatures),
                overloads_count,
            ),
        ),
    );
    let code =
        JSGraph::heap_constant_no_hole(jsgraph, Handle::<HeapObject>::from_handle::<Code>(call_api_callback.code()));
    // Add CallApiCallbackStub's register argument as well.
    let context = JSGraph::constant_no_hole_object_ref(
        jsgraph,
        JSHeapBroker::target_native_context(broker).base.base.base,
        broker,
    );
    let v = *cursor;
    *cursor = v.wrapping_add(1);
    *inputs.offset(v as isize) = code;
    let v_2 = *cursor;
    *cursor = v_2.wrapping_add(1);
    *inputs.offset(v_2 as isize) = function_reference;
    *inputs.offset({
        let v_3 = *cursor;
        *cursor = v_3.wrapping_add(1);
        v_3
    } as isize) = JSGraph::constant_no_hole(jsgraph, argc as f64);
    let v_3 = *cursor;
    *cursor = v_3.wrapping_add(1);
    *inputs.offset(v_3 as isize) = func_templ;
    let v_4 = *cursor;
    *cursor = v_4.wrapping_add(1);
    *inputs.offset(v_4 as isize) = receiver;
    if !value.is_null() {
        let v_5 = *cursor;
        *cursor = v_5.wrapping_add(1);
        *inputs.offset(v_5 as isize) = value;
    }
    let v_5 = *cursor;
    *cursor = v_5.wrapping_add(1);
    *inputs.offset(v_5 as isize) = context;
    let v_6 = *cursor;
    *cursor = v_6.wrapping_add(1);
    *inputs.offset(v_6 as isize) = frame_state;
    *inputs.offset({
        let v_7 = *cursor;
        *cursor = v_7.wrapping_add(1);
        v_7
    } as isize) = *effect;
    *inputs.offset({
        let v_7 = *cursor;
        *cursor = v_7.wrapping_add(1);
        v_7
    } as isize) = *control;
    let call_interface_descriptor = call_api_callback.descriptor();
    // implicit receiver
    Linkage::get_stub_call_descriptor(
        MachineGraph::zone(jsgraph as *const MachineGraph),
        &raw const call_interface_descriptor,
        call_interface_descriptor.get_stack_parameter_count().wrapping_add(argc).wrapping_add(1),
        <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState),
        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        StubCallMode::CallCodeObject,
    )
}

impl JSNativeContextSpecialization {
    pub unsafe fn inline_api_call(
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
            // TODO(ishell): consider generating "return undefined" for empty function
            // instead of failing.
            if JSHeapBroker::tracing_enabled(Self::broker(this)) {
                {
                    rt::temp!(t, StdoutStream);
                    rt::temp!(t_2, basic_string<i8>);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 2>(
                            shl_3::<StdoutStream, i32>(
                                shl::<StdoutStream, 2>(
                                    shl::<StdoutStream, 55>(
                                        shl::<StdoutStream, 3>(
                                            shl_function_template_info_ref(
                                                shl::<StdoutStream, 38>(
                                                    shl::<StdoutStream, 9>(
                                                        shl_string_2(t.live(), {
                                                            JSHeapBroker::trace(t_2.p(), Self::broker(this));
                                                            t_2.live()
                                                        }),
                                                        rt::literal(b"Missing \0"),
                                                    ),
                                                    rt::literal(b"call code for function template info \0"),
                                                ),
                                                function_template_info,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        rt::literal(b"../../src/compiler/js-native-context-specialization.cc\0"),
                                    ),
                                    rt::literal(b":\0"),
                                ),
                                3039,
                            ),
                            rt::literal(b")\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return std::ptr::null_mut::<Node>();
        }
        // Only setters have a value.
        let argc: i32 = if value.is_null() { 0 } else { 1 };
        // Handles overloaded functions.
        let c_function = get_fast_api_call_target(Self::broker(this), function_template_info, argc as usize);
        if c_function.address != 0 {
            rt::local!(inputs, [*mut Node; 14]);
            let mut cursor: i32 = 0;
            let v = cursor;
            cursor = v.wrapping_add(1);
            *(inputs as *mut *mut Node).offset(v as isize) = receiver;
            if !value.is_null() {
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                *(inputs as *mut *mut Node).offset(v_2 as isize) = value;
            }
            *(inputs as *mut *mut Node).offset({
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                v_2
            } as isize) = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                maybe_callback_data.value_object_ref(),
                Self::broker(this),
            );
            let call_descriptor = push_regular_api_call_inputs(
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
            // The input_count is constant, but getters have less parameters than
            // setters.
            *control = TFGraph::new_node_with_input_count(
                Self::graph(this),
                SimplifiedOperatorBuilder::fast_api_call(Self::simplified(this), c_function, feedback, call_descriptor),
                cursor,
                inputs as *const *mut Node,
                false,
            );
            *effect = *control;
            return *effect;
        }
        rt::local!(inputs, [*mut Node; 11]);
        let mut cursor: i32 = 0;
        let call_descriptor = push_regular_api_call_inputs(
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
        *control = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            cursor,
            inputs as *const *mut Node,
            false,
        );
        *effect = *control;
        *effect
    }

    pub unsafe fn build_property_load(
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
    ) -> optional<ValueEffectControl> {
        // Determine actual holder and perform prototype chain checks.
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() && !PropertyAccessInfo::has_dictionary_holder(access_info) {
            CompilationDependencies::depend_on_stable_prototype_chains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                WhereToStart::StartAtPrototype,
                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder.value()),
            );
        }
        // Generate the actual property access.
        let value: *mut Node;
        if PropertyAccessInfo::is_not_found(access_info) {
            value = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        } else if PropertyAccessInfo::is_fast_accessor_constant(access_info)
            || PropertyAccessInfo::is_dictionary_proto_accessor_constant(access_info)
        {
            let receiver_mode: ConvertReceiverMode = if receiver == lookup_start_object {
                ConvertReceiverMode::NotNullOrUndefined
            } else {
                ConvertReceiverMode::Any
            };
            value = Self::inline_property_getter_call(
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
        } else if PropertyAccessInfo::is_module_export(access_info) {
            let cell = JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                ObjectRef::as_cell(&PropertyAccessInfo::constant(access_info).value_object_ref()).base.base,
                Self::broker(this),
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_cell_value()),
                cell,
                effect,
                control,
            );
            value = effect;
        } else if PropertyAccessInfo::is_string_length(access_info) {
            value = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_length(Self::simplified(this)),
                receiver,
            );
        } else if PropertyAccessInfo::is_string_wrapper_length(access_info) {
            value = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_wrapper_length(Self::simplified(this)),
                lookup_start_object,
            );
        } else if PropertyAccessInfo::is_typed_array_length(access_info) {
            if receiver != lookup_start_object {
                // We're accessing the TypedArray length via a prototype (a TypedArray
                // object in the prototype chain, objects below it not having a "length"
                // property, reading via super.length). That will throw a type_error.
                control = TFGraph::new_node_node_node_node_13(
                    Self::graph(this),
                    JSOperatorBuilder::call_runtime_with_arity(
                        Self::javascript(this),
                        FunctionId::ThrowTypeError,
                        3,
                        <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                    ),
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        MessageTemplate::IncompatibleMethodReceiver as i32 as f64,
                    ),
                    JSGraph::heap_constant_no_hole(
                        Self::jsgraph(this),
                        Handle::<HeapObject>::from_handle::<InternalizedString>(
                            FactoryBase::<Factory>::typed_array_length_string::<Isolate>(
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
                // Remember to rewire the if_exception edge if this is inside a try-block.
                if !if_exceptions.is_null() {
                    // Create the appropriate IfException/IfSuccess projections.
                    let if_exception = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_exception(Self::common(this)),
                        control,
                        effect,
                    );
                    let if_success = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_success(Self::common(this)),
                        control,
                    );
                    ZoneVector::<*mut Node>::push_back(if_exceptions, &raw const if_exception);
                    control = if_success;
                }
            } else {
                let maps = PropertyAccessInfo::lookup_start_object_maps(access_info);
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::typed_array_length(
                        Self::simplified(this),
                        MapRef::elements_kind(ZoneVector::<MapRef>::index_const(maps, 0)),
                    ),
                    lookup_start_object,
                    effect,
                    control,
                );
                value = effect;
            }
        } else {
            let mut access_builder = PropertyAccessBuilder::new(Self::jsgraph(this), Self::broker(this));
            if PropertyAccessInfo::is_dictionary_proto_data_constant(access_info) {
                let mut maybe_value =
                    PropertyAccessBuilder::fold_load_dict_prototype_constant(&raw mut access_builder, access_info);
                if !maybe_value.to_bool() {
                    return optional::new();
                }
                value = *optional::<*mut Node>::value_mut(&raw mut maybe_value);
            } else if PropertyAccessInfo::is_dictionary_data_field(access_info) {
                value = PropertyAccessBuilder::build_load_dictionary_field(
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
                    let if_exception = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_exception(Self::common(this)),
                        effect,
                        control,
                    );
                    let if_success = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_success(Self::common(this)),
                        control,
                    );
                    ZoneVector::<*mut Node>::push_back(if_exceptions, &raw const if_exception);
                    control = if_success;
                }
            } else {
                value = PropertyAccessBuilder::build_load_data_field(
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
            return optional::from_v_5(&mut ValueEffectControl::new(value, effect, control));
        }
        optional::new()
    }

    pub unsafe fn build_property_test(
        this: *mut Self,
        effect: *mut Node,
        control: *mut Node,
        access_info: *const PropertyAccessInfo,
    ) -> ValueEffectControl {
        // TODO(v8:11457) Support property tests for dictionary mode protoypes.
        // Determine actual holder and perform prototype chain checks.
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() {
            CompilationDependencies::depend_on_stable_prototype_chains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                WhereToStart::StartAtPrototype,
                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder.value()),
            );
        }
        ValueEffectControl::new(
            JSGraph::boolean_constant(Self::jsgraph(this), !PropertyAccessInfo::is_not_found(access_info))
                .to_node_ptr(),
            effect,
            control,
        )
    }

    /// Construct the appropriate subgraph for property access. Return {} if the
    /// property access couldn't be built.
    pub unsafe fn build_property_access(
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
    ) -> optional<ValueEffectControl> {
        match access_mode {
            AccessMode::Load => Self::build_property_load(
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
            ),
            AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define => Self::build_property_store(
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
            ),
            AccessMode::Has => optional::<ValueEffectControl>::from_v_5(&mut Self::build_property_test(
                this,
                effect,
                control,
                access_info,
            )),
        }
    }

    pub unsafe fn build_property_store(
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
    ) -> optional<ValueEffectControl> {
        // Determine actual holder and perform prototype chain checks.
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() {
            CompilationDependencies::depend_on_stable_prototype_chains(
                Self::dependencies(this),
                PropertyAccessInfo::lookup_start_object_maps(access_info),
                WhereToStart::StartAtPrototype,
                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder.value()),
            );
        }
        // Generate the actual property access.
        if PropertyAccessInfo::is_fast_accessor_constant(access_info) {
            Self::inline_property_setter_call(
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
                PropertyAccessBuilder::convert_representation(PropertyAccessInfo::field_representation(access_info));
            let mut storage = receiver;
            if !field_index.is_inobject() {
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_object_properties_or_hash_known_pointer(),
                    ),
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
            if PropertyAccessInfo::is_fast_data_constant(access_info)
                && !matches!(access_mode, AccessMode::StoreInLiteral)
                && !PropertyAccessInfo::has_transition_map(access_info)
            {
                let deoptimize = TFGraph::new_node_node_node_operator::<False>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::StoreToConstant,
                        &FeedbackSource::new(),
                    ),
                    JSGraph::false_constant(Self::jsgraph(this)),
                    effect,
                    control,
                );
                return optional::from_v_5(&mut ValueEffectControl::new(
                    JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr(),
                    deoptimize,
                    control,
                ));
            }
            rt::local!(
                field_access = FieldAccess::construct(
                    BaseTaggedness::TaggedBase,
                    field_index.offset(),
                    MaybeHandle::<Name>::from_handle::<Name>(NameRef::object(&raw const name)),
                    OptionalRef::<MapRef>::new(),
                    field_type,
                    MachineType::TypeForRepresentation(field_representation, true),
                    WriteBarrierKind::FullWriteBarrier,
                    c"BuildPropertyStore".as_ptr(),
                    PropertyAccessInfo::get_const_field_info(access_info),
                    matches!(access_mode, AccessMode::StoreInLiteral),
                    EXTERNAL_POINTER_NULL_TAG,
                    TRUSTED_POINTER_NULL_TAG,
                    false,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false)
                )
            );
            match field_representation {
                MachineRepresentation::Float64 => {
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_number(Self::simplified(this), &FeedbackSource::new()),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                    if PropertyAccessInfo::has_transition_map(access_info) {
                        // Allocate a HeapNumber for the new property.
                        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
                        AllocationBuilder::allocate(
                            &raw mut a,
                            size_of::<HeapNumber>() as i32,
                            AllocationType::Young,
                            Type::other_internal(),
                        );
                        AllocationBuilder::store_object_ref(
                            &raw mut a,
                            &AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            ),
                            JSHeapBroker::heap_number_map(Self::broker(this)).base.base,
                        );
                        let mut value_field_access = AccessBuilder::for_heap_number_value();
                        value_field_access.const_field_info = (*field_access).const_field_info;
                        AllocationBuilder::store(&raw mut a, &raw const value_field_access, value);
                        effect = AllocationBuilder::finish(&raw mut a);
                        value = effect;
                        (*field_access).type_ = Type::any();
                        (*field_access).machine_type = MachineType::TaggedPointer();
                        (*field_access).write_barrier_kind = WriteBarrierKind::PointerWriteBarrier;
                    } else {
                        // We just store directly to the HeapNumber.
                        rt::local!(
                            storage_access = FieldAccess::construct(
                                BaseTaggedness::TaggedBase,
                                field_index.offset(),
                                MaybeHandle::<Name>::from_handle::<Name>(NameRef::object(&raw const name)),
                                OptionalRef::<MapRef>::new(),
                                Type::other_internal(),
                                MachineType::TaggedPointer(),
                                WriteBarrierKind::PointerWriteBarrier,
                                c"BuildPropertyStore".as_ptr(),
                                PropertyAccessInfo::get_const_field_info(access_info),
                                matches!(access_mode, AccessMode::StoreInLiteral),
                                EXTERNAL_POINTER_NULL_TAG,
                                TRUSTED_POINTER_NULL_TAG,
                                false,
                                false,
                                StrongAlias::<SharedFlagTag, bool>::from_move(false)
                            )
                        );
                        effect = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::load_field(Self::simplified(this), storage_access),
                            storage,
                            effect,
                            control,
                        );
                        storage = effect;
                        let mut value_field_access = AccessBuilder::for_heap_number_value();
                        value_field_access.const_field_info = (*field_access).const_field_info;
                        value_field_access.is_store_in_literal = (*field_access).is_store_in_literal;
                        *field_access = value_field_access;
                    }
                }
                MachineRepresentation::TaggedSigned
                | MachineRepresentation::TaggedPointer
                | MachineRepresentation::Tagged => {
                    if matches!(field_representation, MachineRepresentation::TaggedSigned) {
                        effect = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &FeedbackSource::new()),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                        (*field_access).write_barrier_kind = WriteBarrierKind::NoWriteBarrier;
                    } else if matches!(field_representation, MachineRepresentation::TaggedPointer) {
                        let field_map = PropertyAccessInfo::field_map(access_info);
                        if field_map.has_value() {
                            // Emit a map check for the value.
                            effect = TFGraph::new_node_node_node_operator_3(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_maps(
                                    Self::simplified(this),
                                    <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None),
                                    ZoneCompactSet::<MapRef>::with_handle(field_map.deref()),
                                    &FeedbackSource::new(),
                                ),
                                value,
                                effect,
                                control,
                            );
                        } else {
                            // Ensure that {value} is a HeapObject.
                            effect = TFGraph::new_node_node_node_operator_3(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_heap_object(Self::simplified(this)),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                        (*field_access).write_barrier_kind = WriteBarrierKind::PointerWriteBarrier;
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
            let transition_map = PropertyAccessInfo::transition_map(access_info);
            if transition_map.has_value() {
                // Check if we need to grow the properties backing store
                // with this transitioning store.
                let transition_map_ref = transition_map.value();
                let back_pointer = MapRef::get_back_pointer(&raw const transition_map_ref, Self::broker(this));
                if !back_pointer.has_value() {
                    return optional::from_nullopt_t(NULLOPT);
                }
                let original_map = ObjectRef::as_map(ArrowOperatorHelper::<HeapObjectRef>::arrow(
                    &mut back_pointer.arrow(),
                ) as *const ObjectRef);
                if !field_index.is_inobject() {
                    // If slack tracking ends after this compilation started but before it's
                    // finished, then we could {original_map} could be out-of-sync with
                    // {transition_map_ref}. In particular, its unused_property_fields could
                    // be non-zero, which would lead us to not extend the property backing
                    // store, while the underlying Map has actually zero
                    // unused_property_fields. Thus, we install a dependency on {orininal_map}
                    // now, so that if such a situation happens, we'll throw away the code.
                    CompilationDependencies::depend_on_no_slack_tracking_change(Self::dependencies(this), original_map);
                }
                if MapRef::unused_property_fields(&raw const original_map) == 0 {
                    // Reallocate the properties {storage}.
                    effect = Self::build_extend_properties_backing_store(this, original_map, storage, effect, control);
                    storage = effect;
                    // Perform the actual store.
                    effect = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_field(Self::simplified(this), field_access, true),
                        storage,
                        value,
                        effect,
                        control,
                    );
                    // Atomically switch to the new properties below.
                    *field_access = AccessBuilder::for_js_object_properties_or_hash_known_pointer();
                    value = storage;
                    storage = receiver;
                }
                effect = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::begin_region(Self::common(this), RegionObservability::Observable),
                    effect,
                );
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::store_field(Self::simplified(this), field_access, true),
                    storage,
                    value,
                    effect,
                    control,
                );
                // We store the map only at the end of the transition to avoid a potential
                // race with background threads: a background thread could otherwise read
                // a map, then try to read the new field based on this map, but this field
                // hasn't been written yet.
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::store_field(
                        Self::simplified(this),
                        &AccessBuilder::for_map(
                            WriteBarrierKind::MapWriteBarrier,
                            StrongAlias::<SharedFlagTag, bool>::from_move(false),
                        ),
                        true,
                    ),
                    receiver,
                    JSGraph::constant_no_hole_object_ref(
                        Self::jsgraph(this),
                        transition_map_ref.base.base,
                        Self::broker(this),
                    ),
                    effect,
                    control,
                );
                effect = TFGraph::new_node_node_operator_t_node::<Undefined>(
                    Self::graph(this),
                    CommonOperatorBuilder::finish_region(Self::common(this)),
                    JSGraph::undefined_constant(Self::jsgraph(this)),
                    effect,
                );
            } else {
                // Regular non-transitioning field store.
                let maybe_initializing_store = matches!(access_mode, AccessMode::StoreInLiteral | AccessMode::Define);
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::store_field(Self::simplified(this), field_access, true),
                    storage,
                    value,
                    effect,
                    control,
                );
                if maybe_initializing_store && PropertyAccessInfo::field_representation(access_info).is_double() {
                    effect = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_field(
                            Self::simplified(this),
                            &AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            ),
                            true,
                        ),
                        storage,
                        JSGraph::constant_no_hole_object_ref(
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
        optional::from_v_5(&mut ValueEffectControl::new(value, effect, control))
    }

    pub unsafe fn reduce_js_define_keyed_own_property_in_literal(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSDefineKeyedOwnPropertyInLiteralNode::new(node);
        let p = n.parameters();
        if !(*FeedbackParameter::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        let mflags = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(n.flags().to_node_ptr());
        check!(
            ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const mflags.base),
            c"mflags.HasResolvedValue()"
        );
        let cflags = <Flags<DefineKeyedOwnPropertyInLiteralFlag, i32>>::with_mask(rt::f64_to_i32(*ValueMatcher::<
            f64,
            { IrOpcodeValue::NumberConstant as u32 },
        >::resolved_value(
            &raw const mflags.base,
        )));
        if bitand_4::<DefineKeyedOwnPropertyInLiteralFlag, i32>(
            cflags,
            DefineKeyedOwnPropertyInLiteralFlag::SetFunctionName,
        )
        .to_i32()
            != 0
        {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            n.name().to_node_ptr(),
            OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            &{ *FeedbackParameter::feedback(p) },
            AccessMode::StoreInLiteral,
        )
    }

    pub unsafe fn reduce_js_store_in_array_literal(this: *mut Self, node: *mut Node) -> Reduction {
        let n = JSStoreInArrayLiteralNode::new(node);
        let p = n.parameters();
        if !(*FeedbackParameter::feedback(p)).is_valid() {
            return Reducer::no_change();
        }
        Self::reduce_property_access(
            this,
            node,
            n.index().to_node_ptr(),
            OptionalRef::<NameRef>::from_nullopt_t(NULLOPT),
            n.value().to_node_ptr(),
            &{ *FeedbackParameter::feedback(p) },
            AccessMode::StoreInLiteral,
        )
    }

    pub unsafe fn reduce_js_to_object(this: *mut Self, node: *mut Node) -> Reduction {
        let receiver = NodeProperties::get_value_input(node, 0);
        let effect = Effect::new(NodeProperties::get_effect_input(node, 0));
        rt::object!(inference = MapInference::construct(Self::broker(this), receiver, effect));
        if !MapInference::have_maps(inference) || !MapInference::all_of_instance_types_are_js_receiver(inference) {
            return Reducer::no_change();
        }
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            node,
            receiver,
            effect.base.to_node_ptr(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::replace(receiver)
    }

    pub unsafe fn build_prototype_proxy_element_access(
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
    ) -> ValueEffectControl {
        let call_target = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            ElementAccessInfo::accessor(access_info).value_object_ref(),
            Self::broker(this),
        );
        let proxy_target = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            ElementAccessInfo::target(access_info).value_object_ref(),
            Self::broker(this),
        );
        let feedback = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let call_receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let receiver_mode = ConvertReceiverMode::NullOrUndefined;
        // If the Wasm function takes the index as an {externref}, it can observe
        // its type, so for spec compliance we must ensure that it shows up as a
        // string. We could consider emitting a toString conversion, but deopting
        // is probably good enough in practice.
        if ElementAccessInfo::string_keys(access_info) {
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
                index,
                effect,
                control,
            );
            index = effect;
        } else {
            effect = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    &FeedbackSource::new(),
                    FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                ),
                index,
                JSGraph::constant_no_hole(Self::jsgraph(this), MAX_INT as f64),
                effect,
                control,
            );
            index = effect;
        }
        // The fast path omits trap-result checks thanks to
        // object_is_suitable_proxy_target, but if the trap mutates a stable-map target
        // (or otherwise triggers a lazy deopt), the continuation must run the spec's
        // post-trap checks.
        let mut call: *mut Node = std::ptr::null_mut::<Node>();
        if matches!(KeyedAccessMode::access_mode(keyed_mode), AccessMode::Load) {
            let mut lazy_deopt_parameters: [*mut Node; 2] = [proxy_target, index];
            let call_frame_state = create_stub_builtin_continuation_frame_state(
                Self::jsgraph(this),
                builtin::ProxyGetPropertyTrapResultLazyDeoptContinuation,
                context,
                &raw mut lazy_deopt_parameters as *const *mut Node,
                arraysize_2!(lazy_deopt_parameters),
                frame_state,
                ContinuationFrameStateMode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_node_ptr();
            // Parameters of the "get" trap: target, name, original receiver.
            // TF "internal" parameters:
            control = TFGraph::new_node_node_node_node_10(
                Self::graph(this),
                JSOperatorBuilder::call(
                    JSGraph::javascript(Self::jsgraph(this)),
                    JSCallOrConstructNode::arity_for_argc(3) as usize,
                    &CallFrequency::new(),
                    &FeedbackSource::new(),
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
            let language_mode_smi = JSGraph::smi_constant(Self::jsgraph(this), language_mode as i32);
            let mut lazy_deopt_parameters: [*mut Node; 4] = [proxy_target, index, value, language_mode_smi];
            let call_frame_state = create_stub_builtin_continuation_frame_state(
                Self::jsgraph(this),
                builtin::ProxySetPropertyTrapResultLazyDeoptContinuation,
                context,
                &raw mut lazy_deopt_parameters as *const *mut Node,
                arraysize_2!(lazy_deopt_parameters),
                frame_state,
                ContinuationFrameStateMode::LAZY,
                std::ptr::null::<CanonicalSig>(),
            )
            .base
            .base
            .to_node_ptr();
            // Parameters of the "set" trap: target, name, value, original receiver.
            // TF "internal" parameters:
            control = TFGraph::new_node_node_node_node_9(
                Self::graph(this),
                JSOperatorBuilder::call(
                    JSGraph::javascript(Self::jsgraph(this)),
                    JSCallOrConstructNode::arity_for_argc(4) as usize,
                    &CallFrequency::new(),
                    &FeedbackSource::new(),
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
            ZoneVector::<*mut Node>::push_back_move(
                if_exceptions,
                &mut TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_exception(Self::common(this)),
                    effect,
                    control,
                ),
            );
            control = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                control,
            );
        }
        if matches!(KeyedAccessMode::access_mode(keyed_mode), AccessMode::Store)
            && matches!(language_mode, LanguageMode::Strict)
        {
            // In strict mode we have to throw if the trap returned a false-ish value:
            //     if (ToBoolean(trap_result) == false) { throw; }
            let to_bool = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
                call,
            );
            let check = TFGraph::new_node::<False>(
                Self::graph(this),
                SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                to_bool,
                JSGraph::false_constant(Self::jsgraph(this)),
            );
            let branch = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Unspecified),
                check,
                control,
            );
            control = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            );
            let call_runtime = TFGraph::new_node_node_node_node_13(
                Self::graph(this),
                JSOperatorBuilder::call_runtime_with_arity(
                    Self::javascript(this),
                    FunctionId::ThrowTypeError,
                    3,
                    <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                ),
                JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    MessageTemplate::ProxyTrapReturnedFalsishFor as i32 as f64,
                ),
                JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<InternalizedString>(FactoryBase::<Factory>::set_string_2(
                        Self::factory(this) as *mut FactoryBase<Factory>,
                    )),
                ),
                index,
                context,
                frame_state,
                effect,
                control,
            );
            if !if_exceptions.is_null() {
                ZoneVector::<*mut Node>::push_back_move(
                    if_exceptions,
                    &mut TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_exception(Self::common(this)),
                        call_runtime,
                        call_runtime,
                    ),
                );
                control = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_success(Self::common(this)),
                    call_runtime,
                );
            }
            let throw_node = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::throw(Self::common(this)),
                call_runtime,
                control,
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                throw_node,
            );
            control = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            );
        }
        ValueEffectControl::new(value, effect, control)
    }

    /// Construct the appropriate subgraph for element access.
    pub unsafe fn build_element_access(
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
    ) -> ValueEffectControl {
        // TODO(bmeurer): We currently specialize based on elements kind. We should
        // also be able to properly support strings and other JSObjects here.
        let elements_kind = ElementAccessInfo::elements_kind(access_info);
        let receiver_maps = ElementAccessInfo::lookup_start_object_maps(access_info);
        if ElementAccessInfo::is_proxy_on_prototype(access_info) {
            return Self::build_prototype_proxy_element_access(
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
        if is_typed_array_elements_kind(elements_kind) || is_rab_gsab_typed_array_elements_kind(elements_kind) {
            return Self::build_element_access_for_typed_array_or_rab_gsab_typed_array(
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
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_js_object_elements()),
            receiver,
            effect,
            control,
        );
        let mut elements = effect;
        // Don't try to store to a copy-on-write backing store (unless supported by
        // the store mode).
        if is_any_store(KeyedAccessMode::access_mode(keyed_mode))
            && is_smi_or_object_elements_kind(elements_kind)
            && !store_mode_handles_cow(KeyedAccessMode::store_mode(keyed_mode))
        {
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_maps(
                    Self::simplified(this),
                    <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None),
                    ZoneCompactSet::<MapRef>::with_handle(JSHeapBroker::fixed_array_map(Self::broker(this))),
                    &FeedbackSource::new(),
                ),
                elements,
                effect,
                control,
            );
        }
        // Check if the {receiver} is a JSArray.
        let receiver_is_jsarray = has_only_js_array_maps(Self::broker(this), receiver_maps);
        // Load the length of the {receiver}.
        effect = if receiver_is_jsarray {
            TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_array_length_with_elements_kind(elements_kind),
                ),
                receiver,
                effect,
                control,
            )
        } else {
            TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_fixed_array_length_legacy(),
                ),
                elements,
                effect,
                control,
            )
        };
        let length = effect;
        // Check if we might need to grow the {elements} backing store.
        if KeyedAccessMode::is_store(keyed_mode) && store_mode_can_grow(KeyedAccessMode::store_mode(keyed_mode)) {
            // For growing stores we validate the {index} below.
        } else if KeyedAccessMode::is_load(keyed_mode)
            && load_mode_handles_oob(KeyedAccessMode::load_mode(keyed_mode))
            && Self::can_treat_hole_as_undefined(this, receiver_maps)
        {
            // Check that the {index} is a valid array index, we do the actual
            // bounds check below and just skip the store below if it's out of
            // bounds for the {receiver}.
            effect = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    &FeedbackSource::new(),
                    FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                ),
                index,
                JSGraph::constant_no_hole(Self::jsgraph(this), Smi::MAX_VALUE as f64),
                effect,
                control,
            );
            index = effect;
        } else {
            // Check that the {index} is in the valid range for the {receiver}.
            effect = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    &FeedbackSource::new(),
                    FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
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
                element_type = Type::union_(element_type, Type::undefined(), TFGraph::zone(Self::graph(this)));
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
        if matches!(KeyedAccessMode::access_mode(keyed_mode), AccessMode::Load) {
            // Compute the real element access type, which includes the hole in case
            // of holey backing stores.
            if is_holey_elements_kind(elements_kind) {
                element_access.type_ = Type::union_(element_type, Type::hole(), TFGraph::zone(Self::graph(this)));
            }
            if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                element_access.machine_type = MachineType::AnyTagged();
            }
            // Check if we can return undefined for out-of-bounds loads.
            if load_mode_handles_oob(KeyedAccessMode::load_mode(keyed_mode))
                && Self::can_treat_hole_as_undefined(this, receiver_maps)
            {
                let check = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                    index,
                    length,
                );
                let branch = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
                    check,
                    control,
                );
                let if_true = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch,
                );
                let mut etrue = effect;
                // Do a real bounds check against {length}. This is in order to
                // protect against a potential typer bug leading to the elimination of
                // the number_less_than above.
                if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                    etrue = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_bounds(
                            Self::simplified(this),
                            &FeedbackSource::new(),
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
                etrue = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_element(Self::simplified(this), &raw const element_access),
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
                    vtrue = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::convert_tagged_hole_to_undefined(Self::simplified(this)),
                        vtrue,
                    );
                } else if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                    // Return the signaling NaN hole directly if all uses are
                    // truncating.
                    if load_mode_handles_holes(KeyedAccessMode::load_mode(keyed_mode)) {
                        vtrue = TFGraph::new_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::change_float64_or_undefined_or_hole_to_tagged(Self::simplified(
                                this,
                            )),
                            vtrue,
                        );
                    } else {
                        etrue = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_float64_hole(
                                Self::simplified(this),
                                CheckFloat64HoleMode::AllowReturnHole,
                                &FeedbackSource::new(),
                            ),
                            vtrue,
                            etrue,
                            if_true,
                        );
                        vtrue = etrue;
                    }
                }
                let if_false = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch,
                );
                let mut efalse = effect;
                // Materialize undefined for out-of-bounds loads.
                let vfalse = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
                control = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 2),
                    if_true,
                    if_false,
                );
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    etrue,
                    efalse,
                    control,
                );
                value = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                    vtrue,
                    vfalse,
                    control,
                );
            } else {
                // Perform the actual load.
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_element(Self::simplified(this), &raw const element_access),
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
                    if Self::can_treat_hole_as_undefined(this, receiver_maps) {
                        // Turn the hole into undefined.
                        value = TFGraph::new_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::convert_tagged_hole_to_undefined(Self::simplified(this)),
                            value,
                        );
                    } else {
                        // Bailout if we see the hole.
                        effect = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_not_tagged_hole(Self::simplified(this)),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                } else if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                    // Perform the hole check on the result.
                    // Check if we are allowed to return the hole directly.
                    if Self::can_treat_hole_as_undefined(this, receiver_maps) {
                        if load_mode_handles_holes(KeyedAccessMode::load_mode(keyed_mode)) {
                            // Return the signaling NaN hole directly if all uses are
                            // truncating.

                            value = TFGraph::new_node_operator_node(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::change_float64_or_undefined_or_hole_to_tagged(
                                    Self::simplified(this),
                                ),
                                value,
                            );
                        } else {
                            effect = TFGraph::new_node_node_node_operator_3(
                                Self::graph(this),
                                SimplifiedOperatorBuilder::check_float64_hole(
                                    Self::simplified(this),
                                    CheckFloat64HoleMode::AllowReturnHole,
                                    &FeedbackSource::new(),
                                ),
                                value,
                                effect,
                                control,
                            );
                            value = effect;
                        }
                    } else {
                        effect = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_float64_hole(
                                Self::simplified(this),
                                CheckFloat64HoleMode::NeverReturnHole,
                                &FeedbackSource::new(),
                            ),
                            value,
                            effect,
                            control,
                        );
                        value = effect;
                    }
                }
            }
        } else if matches!(KeyedAccessMode::access_mode(keyed_mode), AccessMode::Has) {
            // For packed arrays with NoElementsProctector valid, a bound check
            // is equivalent to has_property.
            effect = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::speculative_number_less_than(
                    Self::simplified(this),
                    NumberOperationHint::SignedSmall,
                ),
                index,
                length,
                effect,
                control,
            );
            value = effect;
            if is_holey_elements_kind(elements_kind) {
                // If the index is in bounds, do a load and hole check.

                let branch = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
                    value,
                    control,
                );
                let if_false = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch,
                );
                let mut efalse = effect;
                let vfalse = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
                element_access.type_ = Type::union_(element_type, Type::hole(), TFGraph::zone(Self::graph(this)));
                if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                    element_access.machine_type = MachineType::AnyTagged();
                }
                let if_true = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch,
                );
                let mut etrue = effect;
                etrue = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        &FeedbackSource::new(),
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    length,
                    etrue,
                    if_true,
                );
                let checked = etrue;
                etrue = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_element(Self::simplified(this), &raw const element_access),
                    elements,
                    checked,
                    etrue,
                    if_true,
                );
                let element = etrue;
                let mut vtrue: *mut Node;
                if Self::can_treat_hole_as_undefined(this, receiver_maps) {
                    if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                        // Check if we are allowed to turn the hole into undefined.
                        // Turn the hole into undefined.
                        vtrue = TFGraph::new_node::<Hole>(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                            element,
                            JSGraph::the_hole_constant(Self::jsgraph(this)),
                        );
                    } else {
                        vtrue = TFGraph::new_node_operator_node(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::number_is_float64_hole(Self::simplified(this)),
                            element,
                        );
                    }
                    // has == !is_hole
                    vtrue = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
                        vtrue,
                    );
                } else {
                    if matches!(elements_kind, ElementsKind::HOLEY_ELEMENTS | ElementsKind::HOLEY_SMI_ELEMENTS) {
                        // Bailout if we see the hole.
                        etrue = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_not_tagged_hole(Self::simplified(this)),
                            element,
                            etrue,
                            if_true,
                        );
                    } else {
                        etrue = TFGraph::new_node_node_node_operator_3(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_float64_hole(
                                Self::simplified(this),
                                CheckFloat64HoleMode::NeverReturnHole,
                                &FeedbackSource::new(),
                            ),
                            element,
                            etrue,
                            if_true,
                        );
                    }
                    vtrue = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
                }
                control = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 2),
                    if_true,
                    if_false,
                );
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    etrue,
                    efalse,
                    control,
                );
                value = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                    vtrue,
                    vfalse,
                    control,
                );
            }
        } else {
            if is_smi_elements_kind(elements_kind) {
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &FeedbackSource::new()),
                    value,
                    effect,
                    control,
                );
                value = effect;
            } else if is_double_elements_kind(elements_kind) {
                if matches!(elements_kind, ElementsKind::HOLEY_DOUBLE_ELEMENTS) {
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_number_or_undefined(
                            Self::simplified(this),
                            &FeedbackSource::new(),
                        ),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                    // Make sure we do not store signalling NaNs other than undefined.
                    value = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_silence_nan(
                            Self::simplified(this),
                            SilenceNanMode::PreserveUndefined,
                        ),
                        value,
                    );
                } else {
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::check_number(Self::simplified(this), &FeedbackSource::new()),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                    // Make sure we do not store signalling NaNs into double arrays.
                    value = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_silence_nan(
                            Self::simplified(this),
                            SilenceNanMode::SilenceUndefined,
                        ),
                        value,
                    );
                }
            }
            // Ensure that copy-on-write backing store is writable.
            if is_smi_or_object_elements_kind(elements_kind)
                && matches!(KeyedAccessMode::store_mode(keyed_mode), KeyedAccessStoreMode::HandleCOW)
            {
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ensure_writable_fast_elements(Self::simplified(this)),
                    receiver,
                    elements,
                    effect,
                    control,
                );
                elements = effect;
            } else if store_mode_can_grow(KeyedAccessMode::store_mode(keyed_mode)) {
                // Determine the length of the {elements} backing store.
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_fixed_array_length_legacy(),
                    ),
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
                let limit: *mut Node = if is_holey_elements_kind(elements_kind) {
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                        elements_length,
                        JSGraph::constant_no_hole(Self::jsgraph(this), JSObject::MAX_GAP as f64),
                    )
                } else if receiver_is_jsarray {
                    TFGraph::new_node::<Union<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                        length,
                        JSGraph::one_constant(Self::jsgraph(this)),
                    )
                } else {
                    elements_length
                };
                effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        &FeedbackSource::new(),
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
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
                effect = TFGraph::new_node_node_node_node_14(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::maybe_grow_fast_elements(
                        Self::simplified(this),
                        mode,
                        &FeedbackSource::new(),
                    ),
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
                    && matches!(KeyedAccessMode::store_mode(keyed_mode), KeyedAccessStoreMode::GrowAndHandleCOW)
                {
                    effect = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ensure_writable_fast_elements(Self::simplified(this)),
                        receiver,
                        elements,
                        effect,
                        control,
                    );
                    elements = effect;
                }
                // Also update the "length" property if {receiver} is a JSArray.
                if receiver_is_jsarray {
                    let check = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                        index,
                        length,
                    );
                    let branch = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(
                            Self::common(this),
                            BranchHint::None,
                            BranchSemantics::Unspecified,
                        ),
                        check,
                        control,
                    );
                    let if_true = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // We don't need to do anything, the {index} is within
                    // the valid bounds for the JSArray {receiver}.
                    let if_false = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    let mut efalse = effect;
                    // Update the JSArray::length field. Since this is observable,
                    // there must be no other check after this.
                    let new_length = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                        index,
                        JSGraph::one_constant(Self::jsgraph(this)),
                    );
                    efalse = TFGraph::new_node_node_node_node_16(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_field(
                            Self::simplified(this),
                            &AccessBuilder::for_js_array_length_with_elements_kind(elements_kind),
                            true,
                        ),
                        receiver,
                        new_length,
                        efalse,
                        if_false,
                    );
                    control = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                }
            }
            // Perform the actual element access.
            effect = TFGraph::new_node_node_node_node_15(
                Self::graph(this),
                SimplifiedOperatorBuilder::store_element(Self::simplified(this), &raw const element_access),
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
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        mut value: *mut Node,
        mut effect: *mut Node,
        mut control: *mut Node,
        context: *mut Node,
        elements_kind: ElementsKind,
        keyed_mode: *const KeyedAccessMode,
    ) -> ValueEffectControl {
        // AccessMode::Define is not handled here. Optimization should be skipped by
        // caller.
        let mut buffer_or_receiver = receiver;
        // Check if we can constant-fold information about the {receiver} (e.g.
        // for asm.js-like code patterns).
        let typed_array = get_typed_array_constant(Self::broker(this), receiver);
        // TODO(v8:11111): Add support for rab/gsab here.
        let length: *mut Node;
        let base_pointer: *mut Node;
        let external_pointer: *mut Node;
        if typed_array.has_value() && !is_rab_gsab_typed_array_elements_kind(elements_kind) {
            if MapRef::elements_kind(&HeapObjectRef::map(
                ArrowOperatorHelper::<JSTypedArrayRef>::arrow(&mut typed_array.arrow()) as *const HeapObjectRef,
                Self::broker(this),
            )) != elements_kind
            {
                // This case should never be reachable at runtime.
                rt::local!(assembler, JSGraphAssembler);
                {
                    let mut t = rt::room!(
                        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure
                    );
                    rt::temp!(t_2, OptionalFn_20);
                    JSGraphAssembler::construct(
                        assembler,
                        Self::broker(this),
                        (*this).jsgraph,
                        Self::zone(this),
                        BranchSemantics::JS,
                        {
                            OptionalFn_20::construct_from_v_2::<
                                JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
                            >(t_2.p(), {
                                t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure { this_: this };
                                &raw mut t
                            });
                            t_2.live()
                        },
                        false,
                    );
                }
                let _assembler = rt::guard(assembler);
                GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
                GraphAssembler::unreachable(assembler as *mut GraphAssembler);
                Self::release_effect_and_control_from_assembler(this, assembler);
                let dead = MachineGraph::dead((*this).jsgraph as *mut MachineGraph);
                return ValueEffectControl::new(dead, dead, dead);
            } else {
                length = JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    JSTypedArrayRef::byte_length(ArrowOperatorHelper::<JSTypedArrayRef>::arrow(
                        &mut typed_array.arrow(),
                    ))
                    .wrapping_shr(elements_kind_to_shift_size(elements_kind) as u32) as f64,
                );
                // Load the (known) data pointer for the {receiver} and set
                // {base_pointer} and {external_pointer} to the values that will allow
                // to generate typed element accesses using the known data pointer. The
                // data pointer might be invalid if the {buffer} was detached, so we
                // need to make sure that any access is properly guarded.
                base_pointer = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
                external_pointer = MachineGraph::pointer_constant(
                    Self::jsgraph(this) as *mut MachineGraph,
                    JSTypedArrayRef::data_ptr(ArrowOperatorHelper::<JSTypedArrayRef>::arrow(&mut typed_array.arrow())),
                );
            }
        } else {
            // Load the {receiver}s length.
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t =
                    rt::room!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2);
                rt::temp!(t_2, OptionalFn_20);
                JSGraphAssembler::construct(
                    assembler,
                    Self::broker(this),
                    (*this).jsgraph,
                    Self::zone(this),
                    BranchSemantics::JS,
                    {
                        OptionalFn_20::construct_from_v_2::<
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
                        >(t_2.p(), {
                            t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 { this_: this };
                            &raw mut t
                        });
                        t_2.live()
                    },
                    false,
                );
            }
            let _assembler = rt::guard(assembler);
            GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
            {
                let mut t = rt::room!([ElementsKind; 1]);
                rt::temp!(t_2, SetElementsKind);
                length = JSGraphAssembler::typed_array_length(
                    assembler,
                    TNode::<JSTypedArray>::unchecked_cast(receiver),
                    {
                        SetElementsKind::construct_with_il(
                            t_2.p(),
                            initializer_list::<ElementsKind> {
                                __begin: {
                                    t = [elements_kind];
                                    &raw const t
                                } as *const ElementsKind,
                                __size: 1,
                            },
                            rt::zeroed!(less<ElementsKind>),
                        );
                        t_2.live()
                    },
                    TNode::<Context>::unchecked_cast(context),
                )
                .to_node_ptr();
            }
            pair { first: effect, second: control } = Self::release_effect_and_control_from_assembler(this, assembler);
            // Load the base pointer for the {receiver}. This will always be Smi
            // zero unless we allow on-heap TypedArrays, which is only the case
            // for Chrome. Node and Electron both set this limit to 0. Setting
            // the base to Smi zero here allows the MachineLoweringReducer to
            // optimize away the tricky part of the access later.
            if JSTypedArray::MAX_SIZE_IN_HEAP == 0 {
                base_pointer = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
            } else {
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_typed_array_base_pointer(),
                    ),
                    receiver,
                    effect,
                    control,
                );
                base_pointer = effect;
            }
            // Load the external pointer for the {receiver}.
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_typed_array_external_pointer(),
                ),
                receiver,
                effect,
                control,
            );
            external_pointer = effect;
        }
        // See if we can skip the detaching check.
        let is_store = KeyedAccessMode::is_store(keyed_mode);
        let depend_on_detaching =
            CompilationDependencies::depend_on_array_buffer_detaching_protector(Self::dependencies(this));
        let depend_on_mutable: bool = if is_store {
            CompilationDependencies::depend_on_array_buffer_mutable_protector(Self::dependencies(this))
        } else {
            true
        };
        if !depend_on_mutable || !depend_on_detaching {
            // Load the buffer for the {receiver}.
            let buffer: *mut Node = if typed_array.has_value() {
                JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    JSTypedArrayRef::buffer(
                        ArrowOperatorHelper::<JSTypedArrayRef>::arrow(&mut typed_array.arrow()),
                        Self::broker(this),
                    )
                    .base,
                    Self::broker(this),
                )
            } else {
                effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(
                        Self::simplified(this),
                        &AccessBuilder::for_js_array_buffer_view_buffer(),
                    ),
                    receiver,
                    effect,
                    control,
                );
                effect
            };
            // Deopt if the {buffer} was detached or immutable.
            // Note: A detached buffer leads to megamorphic feedback.
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_js_array_buffer_bit_field(),
                ),
                buffer,
                effect,
                control,
            );
            let buffer_bit_field = effect;
            let mut check = TFGraph::new_node::<Union<Smi, HeapNumber>>(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                    buffer_bit_field,
                    JSGraph::constant_no_hole(
                        Self::jsgraph(this),
                        JSArrayBuffer::not_valid_mask(if is_store {
                            TypedArrayAccessMode::Write
                        } else {
                            TypedArrayAccessMode::Read
                        }) as f64,
                    ),
                ),
                JSGraph::zero_constant(Self::jsgraph(this)),
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::ArrayBufferWasDetached,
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
        let mut situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::BoundsCheckDone;
        let mut check = TNode::<BoolT>::new();
        if (KeyedAccessMode::is_load(keyed_mode) && load_mode_handles_oob(KeyedAccessMode::load_mode(keyed_mode)))
            || (KeyedAccessMode::is_store(keyed_mode)
                && store_mode_ignores_type_array_oob(KeyedAccessMode::store_mode(keyed_mode)))
        {
            // Only check that the {index} is in signed_small range. We do the actual
            // bounds check below and just skip the property access if it's out of
            // bounds for the {receiver}.
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &FeedbackSource::new()),
                index,
                effect,
                control,
            );
            index = effect;
            let compare_length = TNode::<Boolean>::unchecked_cast(TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                index,
                length,
            ));
            rt::local!(assembler, JSGraphAssembler);
            {
                let mut t =
                    rt::room!(JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3);
                rt::temp!(t_2, OptionalFn_20);
                JSGraphAssembler::construct(
                    assembler,
                    Self::broker(this),
                    (*this).jsgraph,
                    Self::zone(this),
                    BranchSemantics::JS,
                    {
                        OptionalFn_20::construct_from_v_2::<
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
                        >(t_2.p(), {
                            t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 { this_: this };
                            &raw mut t
                        });
                        t_2.live()
                    },
                    false,
                );
            }
            let _assembler = rt::guard(assembler);
            GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
            let check_less_than_length =
                JSGraphAssembler::enter_machine_graph::<Boolean, BoolT>(assembler, compare_length, UseInfo::bool());
            let index_int32 = JSGraphAssembler::enter_machine_graph::<Smi, Int32T>(
                assembler,
                TNode::<Smi>::unchecked_cast(index),
                UseInfo::truncating_word32(),
            );
            let check_non_negative = GraphAssembler::int32_less_than_or_equal(
                assembler as *mut GraphAssembler,
                SloppyTNode::<Int32T>::new(GraphAssembler::int32_constant(assembler as *mut GraphAssembler, 0)),
                SloppyTNode::<Int32T>::from_t_node(index_int32),
            );
            check = TNode::<BoolT>::unchecked_cast(
                GraphAssembler::word32_and(
                    assembler as *mut GraphAssembler,
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(check_less_than_length),
                    SloppyTNode::<Word32T>::from_t_node_2::<BoolT>(check_non_negative),
                )
                .to_node_ptr(),
            );
            pair { first: effect, second: control } = Self::release_effect_and_control_from_assembler(this, assembler);
            situation = BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed;
        } else {
            // Check that the {index} is in the valid range for the {receiver}.
            effect = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    &FeedbackSource::new(),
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
        match KeyedAccessMode::access_mode(keyed_mode) {
            AccessMode::Load => {
                // Check if we can return undefined for out-of-bounds loads.
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    let branch = TFGraph::new_node_node_operator_t_node::<BoolT>(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
                        check,
                        control,
                    );
                    let if_true = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the number_less_than above.
                    if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                        etrue = TFGraph::new_node_node_node_node_16(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_bounds(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                                flags::bitor::<CheckBoundsFlag, u8>(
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
                    etrue = TFGraph::new_node_node_node_node_14(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_typed_element(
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
                    let if_false = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    let efalse = effect;
                    // Materialize undefined for out-of-bounds loads.
                    let vfalse = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
                    control = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                    value = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                        vtrue,
                        vfalse,
                        control,
                    );
                } else {
                    // Perform the actual load.
                    effect = TFGraph::new_node_node_node_node_14(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_typed_element(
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
            AccessMode::StoreInLiteral | AccessMode::Define => {
                unreachable!();
            }
            AccessMode::Store => {
                if external_array_type == EXTERNAL_BIGINT64_ARRAY || external_array_type == EXTERNAL_BIG_UINT64_ARRAY {
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::speculative_to_bigint(
                            Self::simplified(this),
                            BigIntOperationHint::BigInt,
                            &FeedbackSource::new(),
                        ),
                        value,
                        effect,
                        control,
                    );
                    value = effect;
                } else {
                    // Ensure that the {value} is actually a Number or an Oddball,
                    // and truncate it to a Number appropriately.
                    // TODO(panq): Eliminate the deopt loop introduced by the speculation.
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::speculative_to_number(
                            Self::simplified(this),
                            NumberOperationHint::NumberOrOddball,
                            &FeedbackSource::new(),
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
                    value = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_to_uint8_clamped(Self::simplified(this)),
                        value,
                    );
                }
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    // We have to detect OOB stores and handle them without deopt (by
                    // simply not performing them).
                    let branch = TFGraph::new_node_node_operator_t_node::<BoolT>(
                        Self::graph(this),
                        CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
                        check,
                        control,
                    );
                    let if_true = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_true(Self::common(this)),
                        branch,
                    );
                    let mut etrue = effect;
                    // Do a real bounds check against {length}. This is in order to
                    // protect against a potential typer bug leading to the elimination
                    // of the number_less_than above.
                    if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                        etrue = TFGraph::new_node_node_node_node_16(
                            Self::graph(this),
                            SimplifiedOperatorBuilder::check_bounds(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                                flags::bitor::<CheckBoundsFlag, u8>(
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
                    etrue = TFGraph::new_node_node_node_node_13(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_typed_element(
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
                    let if_false = TFGraph::new_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::if_false(Self::common(this)),
                        branch,
                    );
                    let efalse = effect;
                    // Just ignore the out-of-bounds write.
                    control = TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::merge(Self::common(this), 2),
                        if_true,
                        if_false,
                    );
                    effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                        etrue,
                        efalse,
                        control,
                    );
                } else {
                    // Perform the actual store
                    effect = TFGraph::new_node_node_node_node_13(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::store_typed_element(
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
            AccessMode::Has => {
                if matches!(
                    situation,
                    BuildElementAccessForTypedArrayOrRabGsabTypedArraySituation::HandleOOB_SmiAndRangeCheckComputed
                ) {
                    rt::local!(assembler, JSGraphAssembler);
                    {
                        let mut t = rt::room!(
                            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4
                        );
                        rt::temp!(t_2, OptionalFn_20);
                        JSGraphAssembler::construct(
                            assembler,
                            Self::broker(this),
                            (*this).jsgraph,
                            Self::zone(this),
                            BranchSemantics::JS,
                            {
                                OptionalFn_20::construct_from_v_2::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4>(t_2.p(), {
                                t = JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 { this_: this };
                                &raw mut t
                            });
                                t_2.live()
                            },
                            false,
                        );
                    }
                    let _assembler = rt::guard(assembler);
                    GraphAssembler::initialize_effect_control(assembler as *mut GraphAssembler, effect, control);
                    {
                        rt::temp!(t, JSGraphAssemblerIfBuilder1<Boolean, Word32T>);
                        rt::temp!(t_2, function_2<TNode<Boolean>>);
                        rt::temp!(t_3, function_2<TNode<Boolean>>);
                        JSGraphAssembler::machine_select_if::<Boolean>(
                            t.p(),
                            assembler,
                            TNode::<Word32T>::from_t_node(check),
                        );
                        value = JSGraphAssemblerIfBuilder1::<Boolean, Word32T>::value::<{ PHI_MACHINE_REPRESENTATION_OF_BOOLEAN as u8 }>(JSGraphAssemblerIfBuilder1::<Boolean, Word32T>::expect_true(JSGraphAssemblerIfBuilder1::<Boolean, Word32T>::else_(JSGraphAssemblerIfBuilder1::<Boolean, Word32T>::then(t.live(), {
                            function_2::<TNode<Boolean>>::construct::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5>(t_2.p(), JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5 { assembler });
                            t_2.live()
                        }), {
                            function_2::<TNode<Boolean>>::construct::<JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6>(t_3.p(), JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6 { assembler });
                            t_3.live()
                        }))).to_node_ptr();
                    }
                    pair { first: effect, second: control } =
                        Self::release_effect_and_control_from_assembler(this, assembler);
                } else {
                    // For has-property on a typed array, all we need is a bounds check.
                    value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
                }
            }
        }
        ValueEffectControl::new(value, effect, control)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::revisit((*this).this_ as *mut AdvancedReducer, n);
    }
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
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 {
    pub this_: *mut JSNativeContextSpecialization,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) {
        AdvancedReducer::revisit((*this).this_ as *mut AdvancedReducer, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5 {
    pub assembler: *mut JSGraphAssembler,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Boolean> { JSGraphAssembler::true_constant((*this).assembler) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6 {
    pub assembler: *mut JSGraphAssembler,
}

impl JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Boolean> { JSGraphAssembler::false_constant((*this).assembler) }
}

impl builtins_array_gen::Call<*mut Node, ()>
    for JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) {
        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure::call(this, n)
    }
}

impl builtins_array_gen::Call<*mut Node, ()>
    for JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) {
        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2::call(this, n)
    }
}

impl builtins_array_gen::Call<*mut Node, ()>
    for JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3
{
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) {
        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3::call(this, n)
    }
}

impl builtins_array_gen::Call<*mut Node, ()>
    for JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4
{
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) {
        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4::call(this, n)
    }
}

impl selftest_selection::Call<TNode<Boolean>, 0>
    for JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Boolean> {
        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5::call(this)
    }
}

impl selftest_selection::Call<TNode<Boolean>, 0>
    for JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Boolean> {
        JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6::call(this)
    }
}

impl JSNativeContextSpecialization {
    /// Construct appropriate subgraph to load from a String.
    pub unsafe fn build_indexed_string_load(
        this: *mut Self,
        receiver: *mut Node,
        mut index: *mut Node,
        length: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        load_mode: KeyedAccessLoadMode,
    ) -> *mut Node {
        if load_mode_handles_oob(load_mode)
            && CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this))
        {
            // Ensure that the {index} is a valid String length.
            {
                let mut t = rt::room!(FeedbackSource);
                *effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        {
                            t = FeedbackSource::new();
                            &raw const t
                        },
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    JSGraph::constant_no_hole(Self::jsgraph(this), String::MAX_LENGTH as f64),
                    *effect,
                    *control,
                );
                index = *effect;
            }
            // Load the single character string from {receiver} or yield
            // undefined if the {index} is not within the valid bounds.
            let check = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_less_than(Self::simplified(this)),
                index,
                length,
            );
            let branch = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Unspecified),
                check,
                *control,
            );
            let if_true = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_true(Self::common(this)),
                branch,
            );
            // Do a real bounds check against {length}. This is in order to protect
            // against a potential typer bug leading to the elimination of the
            // number_less_than above.
            let mut etrue = *effect;
            if FlagValues::TURBO_TYPER_HARDENING.to_bool() {
                index = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        &FeedbackSource::new(),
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
            etrue = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_char_code_at(Self::simplified(this)),
                receiver,
                index,
                etrue,
                if_true,
            );
            let mut vtrue = etrue;
            vtrue = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_from_single_char_code(Self::simplified(this)),
                vtrue,
            );
            let if_false = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::if_false(Self::common(this)),
                branch,
            );
            let vfalse = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            *control = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::merge(Self::common(this), 2),
                if_true,
                if_false,
            );
            *effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                etrue,
                *effect,
                *control,
            );
            TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, 2),
                vtrue,
                vfalse,
                *control,
            )
        } else {
            // Ensure that {index} is less than {receiver} length.
            {
                let mut t = rt::room!(FeedbackSource);
                *effect = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        {
                            t = FeedbackSource::new();
                            &raw const t
                        },
                        FlagsBytecodeGraphBuilderFlag::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                    index,
                    length,
                    *effect,
                    *control,
                );
                index = *effect;
            }
            // Return the character from the {receiver} as single character string.
            *effect = TFGraph::new_node_node_node_node_16(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_char_code_at(Self::simplified(this)),
                receiver,
                index,
                *effect,
                *control,
            );
            let mut value = *effect;
            value = TFGraph::new_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::string_from_single_char_code(Self::simplified(this)),
                value,
            );
            value
        }
    }

    /// Construct appropriate subgraph to extend properties backing store.
    pub unsafe fn build_extend_properties_backing_store(
        this: *mut Self,
        map: MapRef,
        properties: *mut Node,
        mut effect: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        // TODO(bmeurer/jkummerow): Property deletions can undo map transitions
        // while keeping the backing store around, meaning that even though the
        // map might believe that objects have no unused property fields, there
        // might actually be some. It would be nice to not create a new backing
        // store in that case (i.e. when properties->length() >= new_length).
        // However, introducing branches and Phi nodes here would make it more
        // difficult for escape analysis to get rid of the backing stores used
        // for intermediate states of chains of property additions. That makes
        // it unclear what the best approach is here.
        let offset = MapRef::next_free_field_storage_location(&raw const map);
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
        let descs = MapRef::instance_descriptors(&raw const map, Self::broker(this));
        let mut first_out_of_object_descriptor =
            InternalIndex::new(MapRef::get_in_object_properties(&raw const map) as usize);
        let number_of_descriptors = InternalIndex::new(DescriptorArray::number_of_descriptors(
            DescriptorArrayRef::object(&raw const descs).arrow().arrow(),
        ) as usize);
        let mut i = first_out_of_object_descriptor;
        'outer: while i.lt(number_of_descriptors) {
            'next: {
                let mut details = DescriptorArrayRef::get_property_details(&raw const descs, i);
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
            InternalIndex::inc(&raw mut i);
        }
        // Collect the field values from the {properties}.
        let mut values = ZoneVectorNodePtrPair::new(Self::zone(this));
        ZoneVectorNodePtrPair::reserve_2(&raw mut values, new_length as usize);
        // Walk the property descriptors alongside the property values, to make
        // sure to get and store them with the right machine type.
        let mut descriptor = first_out_of_object_descriptor;
        let mut i: i32 = 0;
        while i < length {
            let mut details = DescriptorArrayRef::get_property_details(&raw const descs, descriptor);
            while !matches!(details.location(), PropertyLocation::Field) {
                InternalIndex::inc(&raw mut descriptor);
                details = DescriptorArrayRef::get_property_details(&raw const descs, descriptor);
            }
            let repr = details.representation();
            let field_owner_map = MapRef::find_field_owner(&raw const map, Self::broker(this), descriptor);
            CompilationDependencies::depend_on_field_representation(
                Self::dependencies(this),
                map,
                field_owner_map,
                descriptor,
                repr,
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_property_array_slot(i, repr, false),
                ),
                properties,
                effect,
                control,
            );
            let value = effect;
            ZoneVectorNodePtrPair::push_back_move_3(
                &raw mut values,
                &mut pair::<*mut Node, Representation>::with_u1(value, repr),
            );
            i += 1;
            InternalIndex::inc(&raw mut descriptor);
        }
        // Initialize the new fields to undefined.
        for _ in 0..JSObject::FIELDS_ADDED {
            ZoneVectorNodePtrPair::push_back_move_3(
                &raw mut values,
                &mut pair::<*mut Node, Representation>::with_u1_undefined(
                    JSGraph::undefined_constant(Self::jsgraph(this)),
                    Representation::tagged(),
                ),
            );
        }
        // Compute new length and hash.
        let mut hash: *mut Node;
        if length == 0 {
            hash = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::TaggedSigned,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
                    properties,
                ),
                properties,
                JSGraph::smi_constant(Self::jsgraph(this), PropertyArray::NO_HASH_SENTINEL),
            );
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), Type::signed_small()),
                hash,
                effect,
                control,
            );
            hash = effect;
            hash = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_shift_left(Self::simplified(this)),
                hash,
                JSGraph::constant_no_hole(Self::jsgraph(this), BIT_FIELD_SHIFT_10 as f64),
            );
        } else {
            effect = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                SimplifiedOperatorBuilder::load_field(
                    Self::simplified(this),
                    &AccessBuilder::for_property_array_length_and_hash(),
                ),
                properties,
                effect,
                control,
            );
            hash = effect;
            hash = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                hash,
                JSGraph::constant_no_hole(Self::jsgraph(this), BitFieldI32_10_20::MASK_I32 as f64),
            );
        }
        let mut new_length_and_hash = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::number_bitwise_or(Self::simplified(this)),
            JSGraph::constant_no_hole(Self::jsgraph(this), new_length as f64),
            hash,
        );
        // TDOO(jarin): Fix the typer to infer tighter bound for number_bitwise_or.
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            CommonOperatorBuilder::type_guard(Self::common(this), Type::signed_small()),
            new_length_and_hash,
            effect,
            control,
        );
        new_length_and_hash = effect;
        // Allocate and initialize the new properties.
        let mut a = AllocationBuilder::new(Self::jsgraph(this), Self::broker(this), effect, control);
        AllocationBuilder::allocate(
            &raw mut a,
            PropertyArray::size_for(new_length),
            AllocationType::Young,
            Type::other_internal(),
        );
        AllocationBuilder::store(
            &raw mut a,
            &AccessBuilder::for_map(
                WriteBarrierKind::MapWriteBarrier,
                StrongAlias::<SharedFlagTag, bool>::from_move(false),
            ),
            JSGraph::property_array_map_constant(Self::jsgraph(this)).to_node_ptr(),
        );
        AllocationBuilder::store(&raw mut a, &AccessBuilder::for_property_array_length_and_hash(), new_length_and_hash);
        for i in 0..new_length {
            AllocationBuilder::store(
                &raw mut a,
                &AccessBuilder::for_property_array_slot(
                    i,
                    (*ZoneVectorNodePtrPair::index(&raw mut values, i as usize)).second,
                    false,
                ),
                (*ZoneVectorNodePtrPair::index(&raw mut values, i as usize)).first,
            );
        }
        AllocationBuilder::finish(&raw mut a)
    }

    /// Construct appropriate subgraph to check that the {value} matches
    /// the previously recorded {name} feedback.
    pub unsafe fn build_check_equals_name(
        this: *mut Self,
        name: NameRef,
        value: *mut Node,
        mut effect: *mut Node,
        control: *mut Control,
    ) -> *mut Node {
        if ObjectRef::is_symbol(&raw const name.base.base) {
            // check_equals_symbol is really just a TaggedEqual and will just return false
            // if {value} is not a Symbol.
            TFGraph::new_node_node_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_equals_symbol(Self::simplified(this)),
                JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), name.base.base, Self::broker(this)),
                value,
                effect,
                *control,
            )
        } else {
            let b = Self::broker(this);
            let mut expected_primitive: *mut Node = std::ptr::null_mut::<Node>();
            if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::undefined_string(b).base.base.base.base) {
                expected_primitive = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            } else if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::null_string(b).base.base.base.base) {
                expected_primitive = JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr();
            } else if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::true_string(b).base.base.base.base) {
                expected_primitive = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
            } else if ObjectRef::equals(&raw const name.base.base, JSHeapBroker::false_string(b).base.base.base.base) {
                expected_primitive = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            }
            if !expected_primitive.is_null() {
                let cond = TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    value,
                    expected_primitive,
                );
                let branch = TFGraph::new_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Unspecified),
                    cond,
                    *control,
                );
                let if_true = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_true(Self::common(this)),
                    branch,
                );
                let etrue = effect;
                let if_false = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::if_false(Self::common(this)),
                    branch,
                );
                let mut efalse = effect;
                efalse = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
                    value,
                    efalse,
                    if_false,
                );
                let check_false = TFGraph::new_node_node_node_node_16(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_equals_internalized_string(Self::simplified(this)),
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), name.base.base, Self::broker(this)),
                    value,
                    efalse,
                    if_false,
                );
                *control = Control::new(TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::merge(Self::common(this), 2),
                    if_true,
                    if_false,
                ));
                TFGraph::new_node_node_control_node(
                    Self::graph(this),
                    CommonOperatorBuilder::effect_phi(Self::common(this), 2),
                    etrue,
                    check_false,
                    *control,
                )
            } else {
                effect = TFGraph::new_node_node_control_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
                    value,
                    effect,
                    *control,
                );
                TFGraph::new_node_node_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_equals_internalized_string(Self::simplified(this)),
                    JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), name.base.base, Self::broker(this)),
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
    pub unsafe fn can_treat_hole_as_undefined(this: *mut Self, receiver_maps: *const ZoneVector<MapRef>) -> bool {
        // Check if all {receiver_maps} have one of the initial Array.prototype
        // or Object.prototype objects as their prototype (in any of the current
        // native contexts, as the global Array protector works isolate-wide).
        for receiver_map in
            rt::values(ZoneVector::<MapRef>::begin_const(receiver_maps), ZoneVector::<MapRef>::end_const(receiver_maps))
        {
            let receiver_prototype = MapRef::prototype(&raw const receiver_map, Self::broker(this)).base;
            if !ObjectRef::is_js_object(&raw const receiver_prototype)
                || !JSObjectRef::is_array_or_object_prototype(
                    &ObjectRef::as_js_object(&raw const receiver_prototype),
                    Self::broker(this),
                )
            {
                return false;
            }
        }
        // Check if the array prototype chain is intact.
        CompilationDependencies::depend_on_no_elements_protector(Self::dependencies(this))
    }

    /// Try to infer maps for the given {object} at the current {effect}.
    pub unsafe fn infer_maps(
        this: *const Self,
        object: *mut Node,
        effect: Effect,
        maps: *mut ZoneVector<MapRef>,
    ) -> bool {
        let mut map_set = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::infer_maps_unsafe(Self::broker(this), object, effect, &raw mut map_set);
        if matches!(result, InferMapsResult::ReliableMaps) {
            let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const map_set);
            let end = ZoneCompactSet::<MapRef>::end(&raw const map_set);
            while begin.ne(end) {
                let map = begin.deref();
                ZoneVector::<MapRef>::push_back(maps, &raw const map);
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            return true;
        } else if matches!(result, InferMapsResult::UnreliableMaps) {
            // For untrusted maps, we can still use the information
            // if the maps are stable.
            let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const map_set);
            let end = ZoneCompactSet::<MapRef>::end(&raw const map_set);
            while begin.ne(end) {
                let map = begin.deref();
                if !MapRef::is_stable(&raw const map) {
                    return false;
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            let mut begin_2 = ZoneCompactSet::<MapRef>::begin(&raw const map_set);
            let end_2 = ZoneCompactSet::<MapRef>::end(&raw const map_set);
            while begin_2.ne(end_2) {
                let map = begin_2.deref();
                ZoneVector::<MapRef>::push_back(maps, &raw const map);
                ZoneCompactSetConstIterator::inc(&raw mut begin_2);
            }
            return true;
        }
        false
    }

    /// Try to infer a root map for the {object} independent of the current program
    /// location.
    pub unsafe fn infer_root_map(this: *const Self, object: *mut Node) -> OptionalRef<MapRef> {
        let m = HeapObjectMatcherImpl::new(object);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let map =
                HeapObjectRef::map(&HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)), Self::broker(this));
            return OptionalRef::from_ref_map_ref(MapRef::find_root_map(&raw const map, Self::broker(this)));
        } else if m.base.base.is_js_create() {
            let initial_map = NodeProperties::get_js_create_map(Self::broker(this), object);
            if initial_map.has_value() {
                return OptionalRef::from_ref_map_ref(initial_map.deref());
            }
        }
        OptionalRef::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn build_load_prototype_from_object(
        this: *mut Self,
        object: *mut Node,
        mut effect: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(
                Self::simplified(this),
                &AccessBuilder::for_map(
                    WriteBarrierKind::MapWriteBarrier,
                    StrongAlias::<SharedFlagTag, bool>::from_move(false),
                ),
            ),
            object,
            effect,
            control,
        );
        let map = effect;
        TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_map_prototype()),
            map,
            effect,
            control,
        )
    }

    pub unsafe fn release_effect_and_control_from_assembler(
        this: *mut Self,
        gasm: *mut JSGraphAssembler,
    ) -> pair<*mut Node, *mut Node> {
        let catch_scope = JSGraphAssembler::catch_scope(gasm);
        if CatchScope::has_handler(catch_scope) && CatchScope::has_exceptional_control_flow(catch_scope) {
            let mut handler_exception = TNode::<Object>::new();
            let mut handler_effect = Effect::new(std::ptr::null_mut::<Node>());
            let mut handler_control = Control::new(std::ptr::null_mut::<Node>());
            CatchScope::merge_exceptional_paths(
                JSGraphAssembler::catch_scope(gasm),
                &raw mut handler_exception,
                &raw mut handler_effect,
                &raw mut handler_control,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                JSGraphAssembler::outermost_handler(gasm),
                handler_exception.to_node_ptr(),
                handler_effect.base.to_node_ptr(),
                handler_control.base.to_node_ptr(),
            );
        }
        pair::<*mut Node, *mut Node>::with_u1_effect(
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
