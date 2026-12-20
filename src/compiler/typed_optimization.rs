// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/typed-optimization.cc, src/compiler/typed-optimization.h

use std::ptr;
use crate::include::v8_maybe::Maybe;
use crate::lib::optional::optional;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, bitand_4};
use crate::src::base::logging::{check, unreachable};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, HeapObjectRef, JSTypedArrayRef, MapRef, ObjectRef, OptionalMapRef, StringRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckBoundsParameters, CheckMapsParameters, CheckParameters, ElementsTransitionWithMultipleSources,
    NumberOperationHint, SimplifiedOperatorBuilder, check_bounds_flag, check_bounds_parameters_of,
    check_maps_parameters_of, elements_transition_with_multiple_sources_of, field_access_of, number_operation_hint_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::{elements_kind_to_shift_size, is_rab_gsab_typed_array_elements_kind};
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimization {
    pub base: AdvancedReducer,
    pub dependencies: *mut CompilationDependencies,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub true_type: Type,
    pub false_type: Type,
    pub type_cache: *const TypeCache,
}

impl TypedOptimization {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"TypedOptimization".as_ptr() }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimizationVtable {
    pub destroy: unsafe fn(*mut TypedOptimization),
    pub delete: unsafe fn(*mut TypedOptimization),
    pub reducer_name: unsafe fn(*const TypedOptimization) -> *const i8,
    pub finalize: unsafe fn(*mut TypedOptimization),
    pub reduce: unsafe fn(*mut TypedOptimization, *mut Node) -> Reduction,
}

impl rt::Destroy for TypedOptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedOptimization) { TypedOptimization::destroy(this) }
}

pub static TYPED_OPTIMIZATION_VTABLE: rt::Const<(rt::VTable<TypedOptimizationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedOptimizationVtable {
            destroy: TypedOptimization::destroy,
            delete: |p0| unsafe {
                TypedOptimization::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: TypedOptimization::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: TypedOptimization::reduce,
        },
    },));

impl TypedOptimization {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        dependencies: *mut CompilationDependencies,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(TYPED_OPTIMIZATION_VTABLE);
        (*this).dependencies = dependencies;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).true_type = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::true_value(broker).base,
            TFGraph::zone(Self::graph(this)),
        );
        (*this).false_type = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::false_value(broker).base,
            TFGraph::zone(Self::graph(this)),
        );
        (*this).type_cache = TypeCache::get();
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::ConvertReceiver => return Self::reduce_convert_receiver(this, node),
            IrOpcodeValue::MaybeGrowFastElements => return Self::reduce_maybe_grow_fast_elements(this, node),
            IrOpcodeValue::CheckHeapObject => return Self::reduce_check_heap_object(this, node),
            IrOpcodeValue::CheckBounds => return Self::reduce_check_bounds(this, node),
            IrOpcodeValue::CheckNotTaggedHole => return Self::reduce_check_not_tagged_hole(this, node),
            IrOpcodeValue::CheckMaps => return Self::reduce_check_maps(this, node),
            IrOpcodeValue::CheckNumber => return Self::reduce_check_number(this, node),
            IrOpcodeValue::CheckNumberFitsInt32 => return Self::reduce_check_number_fits_int32(this, node),
            IrOpcodeValue::CheckString => return Self::reduce_check_string(this, node),
            IrOpcodeValue::CheckStringOrStringWrapper => {
                return Self::reduce_check_string_or_string_wrapper(this, node);
            }
            IrOpcodeValue::CheckEqualsInternalizedString => {
                return Self::reduce_check_equals_internalized_string(this, node);
            }
            IrOpcodeValue::CheckEqualsSymbol => return Self::reduce_check_equals_symbol(this, node),
            IrOpcodeValue::LoadField => return Self::reduce_load_field(this, node),
            IrOpcodeValue::NumberCeil | IrOpcodeValue::NumberRound | IrOpcodeValue::NumberTrunc => {
                return Self::reduce_number_roundop(this, node);
            }
            IrOpcodeValue::NumberFloor => return Self::reduce_number_floor(this, node),
            IrOpcodeValue::NumberSilenceNaN => return Self::reduce_number_silence_nan(this, node),
            IrOpcodeValue::NumberToUint8Clamped => return Self::reduce_number_to_uint8_clamped(this, node),
            IrOpcodeValue::Phi => return Self::reduce_phi(this, node),
            IrOpcodeValue::ReferenceEqual => return Self::reduce_reference_equal(this, node),
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => return Self::reduce_string_comparison(this, node),
            IrOpcodeValue::StringLength => return Self::reduce_string_length(this, node),
            IrOpcodeValue::SameValue => return Self::reduce_same_value(this, node),
            IrOpcodeValue::Select => return Self::reduce_select(this, node),
            IrOpcodeValue::TypedArrayLength => return Self::reduce_typed_array_length(this, node),
            IrOpcodeValue::TypeOf => return Self::reduce_type_of(this, node),
            IrOpcodeValue::ToBoolean => return Self::reduce_to_boolean(this, node),
            IrOpcodeValue::SpeculativeToNumber => return Self::reduce_speculative_to_number(this, node),
            IrOpcodeValue::SpeculativeNumberAdd => return Self::reduce_speculative_number_add(this, node),
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeNumberMultiply
            | IrOpcodeValue::SpeculativeNumberPow
            | IrOpcodeValue::SpeculativeNumberDivide
            | IrOpcodeValue::SpeculativeNumberModulus => return Self::reduce_speculative_number_binop(this, node),
            IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                return Self::reduce_speculative_number_comparison(this, node);
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                return Self::reduce_transition_elements_kind_or_check_map(this, node);
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

pub unsafe fn get_stable_map_from_object_type(broker: *mut JSHeapBroker, object_type: Type) -> OptionalMapRef {
    if object_type.is_heap_constant() {
        let object = HeapConstantType::ref_(Type::as_heap_constant(&raw const object_type));
        let object_map = HeapObjectRef::map(&raw const object, broker);
        if MapRef::is_stable(&raw const object_map) {
            return OptionalMapRef::from_ref_map_ref(object_map);
        }
    }
    OptionalMapRef::new()
}

pub unsafe fn resolve_same_value_renames(mut node: *mut Node) -> *mut Node {
    loop {
        match Node::opcode(node) {
            IrOpcodeValue::CheckHeapObject
            | IrOpcodeValue::CheckNumber
            | IrOpcodeValue::CheckNumberFitsInt32
            | IrOpcodeValue::CheckSmi
            | IrOpcodeValue::FinishRegion
            | IrOpcodeValue::TypeGuard => {
                if Node::is_dead(node) {
                    return node;
                } else {
                    node = Node::input_at(node, 0);
                }
            }
            _ => return node,
        }
    }
}

impl TypedOptimization {
    pub unsafe fn reduce_convert_receiver(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let global_proxy = NodeProperties::get_value_input(node, 2);
        if Type::is(&raw const value_type, Type::receiver()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(value);
        } else if Type::is(&raw const value_type, Type::null_or_undefined()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                global_proxy,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(global_proxy);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_heap_object(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if !Type::maybe(&raw const input_type, Type::signed_small()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_maybe_grow_fast_elements(this: *mut Self, node: *mut Node) -> Reduction {
        let elements = NodeProperties::get_value_input(node, 1);
        let index = NodeProperties::get_value_input(node, 2);
        let length = NodeProperties::get_value_input(node, 3);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let index_type = NodeProperties::get_type(index);
        let length_type = NodeProperties::get_type(length);
        check!(Type::is(&raw const index_type, Type::unsigned31()), c"index_type.Is(Type::Unsigned31())");
        check!(Type::is(&raw const length_type, Type::unsigned31()), c"length_type.Is(Type::Unsigned31())");
        if !index_type.is_none()
            && !length_type.is_none()
            && Type::max(&raw const index_type) < Type::min(&raw const length_type)
        {
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                let check_bounds = TFGraph::new_node_with_4_nodes(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_bounds(
                        Self::simplified(this),
                        &FeedbackSource::new(),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                    ),
                    index,
                    length,
                    effect,
                    control,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    elements,
                    check_bounds,
                    ptr::null_mut(),
                );
                return AdvancedReducer::replace(check_bounds);
            } else {
                AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
                return AdvancedReducer::replace(elements);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_bounds(this: *mut Self, node: *mut Node) -> Reduction {
        let p = check_bounds_parameters_of(Node::op(node));
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if bitand_4(CheckBoundsParameters::flags(p), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO).to_mask_type()
            != 0
            && !Type::maybe(&raw const input_type, Type::string())
            && !Type::maybe(&raw const input_type, Type::minus_zero())
        {
            NodeProperties::change_op(
                node,
                SimplifiedOperatorBuilder::check_bounds(
                    Self::simplified(this),
                    CheckParameters::feedback(CheckBoundsParameters::check_parameters(p)),
                    BytecodeGraphBuilderFlags::without(
                        &CheckBoundsParameters::flags(p),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
                    ),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_not_tagged_hole(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if !Type::maybe(&raw const input_type, Type::hole()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }
}

/// The CheckMaps(o, ...map...) can be eliminated if map is stable,
/// o has type Constant(object) and map == object->map, and either
///  (1) map cannot transition further, or
///  (2) we can add a code dependency on the stability of map
///      (to guard the Constant type information).
pub unsafe fn check_maps_helper(
    object_map: OptionalMapRef,
    maps: ZoneCompactSet<MapRef>,
    dependencies: *mut CompilationDependencies,
) -> bool {
    if object_map.has_value() {
        let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const maps);
        let end = ZoneCompactSet::<MapRef>::end(&raw const maps);
        while begin.ne(end) {
            let map = begin.deref();
            if ObjectRef::equals(&raw const map.base.base, object_map.deref().base.base) {
                if MapRef::can_transition(ArrowOperatorHelper::arrow(&mut object_map.arrow())) {
                    CompilationDependencies::depend_on_stable_map(dependencies, object_map.deref());
                }
                return true;
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
    }
    false
}

impl TypedOptimization {
    pub unsafe fn reduce_check_maps(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let object_type = NodeProperties::get_type(object);
        let effect = NodeProperties::get_effect_input(node, 0);
        let object_map = get_stable_map_from_object_type(Self::broker(this), object_type);
        let p = *check_maps_parameters_of(Node::op(node));
        if check_maps_helper(object_map, *CheckMapsParameters::maps(&raw const p), Self::dependencies(this)) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_transition_elements_kind_or_check_map(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let object_type = NodeProperties::get_type(object);
        let effect = NodeProperties::get_effect_input(node, 0);
        let object_map = get_stable_map_from_object_type(Self::broker(this), object_type);
        let p = *elements_transition_with_multiple_sources_of(Node::op(node));
        if check_maps_helper(
            object_map,
            ZoneCompactSet::<MapRef>::with_handle(ElementsTransitionWithMultipleSources::target(&raw const p)),
            Self::dependencies(this),
        ) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_number(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::number()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_number_fits_int32(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::signed32()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_string(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::string()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_string_or_string_wrapper(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::string_or_string_wrapper()) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_equals_internalized_string(this: *mut Self, node: *mut Node) -> Reduction {
        let exp = NodeProperties::get_value_input(node, 0);
        let exp_type = NodeProperties::get_type(exp);
        let val = NodeProperties::get_value_input(node, 1);
        let val_type = NodeProperties::get_type(val);
        let effect = NodeProperties::get_effect_input(node, 0);
        if Type::is(&raw const val_type, exp_type) {
            return AdvancedReducer::replace(effect);
        }
        // TODO(turbofan): Should we also try to optimize the
        // non-internalized String case for {val} here?
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_equals_symbol(this: *mut Self, node: *mut Node) -> Reduction {
        let exp = NodeProperties::get_value_input(node, 0);
        let exp_type = NodeProperties::get_type(exp);
        let val = NodeProperties::get_value_input(node, 1);
        let val_type = NodeProperties::get_type(val);
        let effect = NodeProperties::get_effect_input(node, 0);
        if Type::is(&raw const val_type, exp_type) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_load_field(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let object_type = NodeProperties::get_type(object);
        let access = field_access_of(Node::op(node));
        if matches!((*access).base_is_tagged, BaseTaggedness::TaggedBase)
            && (*access).offset as usize == offset_of!(HeapObject, map)
        {
            // We can replace load_field[Map](o) with map if is stable, and
            // o has type Constant(object) and map == object->map, and either
            //  (1) map cannot transition further, or
            //  (2) deoptimization is enabled and we can add a code dependency on the
            //      stability of map (to guard the Constant type information).
            let object_map = get_stable_map_from_object_type(Self::broker(this), object_type);
            if object_map.has_value() {
                CompilationDependencies::depend_on_stable_map(Self::dependencies(this), object_map.deref());
                let value = JSGraph::constant_no_hole_object_ref(
                    Self::jsgraph(this),
                    object_map.deref().base.base,
                    Self::broker(this),
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
                return AdvancedReducer::replace(value);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_floor(this: *mut Self, mut node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
            return AdvancedReducer::replace(input);
        }
        if Type::is(&raw const input_type, Type::plain_number())
            && (matches!(Node::opcode(input), IrOpcodeValue::NumberDivide)
                || matches!(Node::opcode(input), IrOpcodeValue::SpeculativeNumberDivide))
        {
            let lhs = NodeProperties::get_value_input(input, 0);
            let lhs_type = NodeProperties::get_type(lhs);
            let rhs = NodeProperties::get_value_input(input, 1);
            let rhs_type = NodeProperties::get_type(rhs);
            if lhs_type.is_none() || rhs_type.is_none() {
                return Reducer::no_change();
            }
            if Type::is(&raw const lhs_type, Type::unsigned32()) && Type::is(&raw const rhs_type, Type::unsigned32()) {
                // We can replace
                //
                //   number_floor(number_divide(lhs: unsigned32,
                //                            rhs: unsigned32)): plain-number
                //
                // with
                //
                //   unsigned32_divide(lhs, rhs)
                //
                // and have the new node typed to [0...lhs.max],
                // as the truncated result must be lower than {lhs}'s maximum
                // value (note that {rhs} cannot be less than 1 due to the
                // plain-number type constraint on the {node}).
                node = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::unsigned32_divide(Self::simplified(this)),
                    lhs,
                    rhs,
                );
                return AdvancedReducer::replace(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_roundop(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_silence_nan(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::ordered_number()) {
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_to_uint8_clamped(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, (*(*this).type_cache).uint8) {
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_phi(this: *mut Self, node: *mut Node) -> Reduction {
        // Try to narrow the type of the Phi {node}, which might be more precise now
        // after lowering based on types, i.e. a speculative_number_add has a more
        // precise type than the JSAdd that was in the graph when the Typer was run.
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Phi));
        // Prevent new types from being propagated through loop-related Phis for now.
        // This is to avoid slow convergence of type narrowing when we learn very
        // precise information about loop variables.
        if matches!(Node::opcode(NodeProperties::get_control_input(node, 0)), IrOpcodeValue::Loop) {
            return Reducer::no_change();
        }
        let arity = Operator::value_input_count(Node::op(node));
        let mut type_ = NodeProperties::get_type(Node::input_at(node, 0));
        for i in 1..arity {
            type_ = Type::union_(
                type_,
                NodeProperties::get_type(Node::input_at(node, i)),
                TFGraph::zone(Self::graph(this)),
            );
        }
        let node_type = NodeProperties::get_type(node);
        if !Type::is(&raw const node_type, type_) {
            type_ = Type::intersect(node_type, type_, TFGraph::zone(Self::graph(this)));
            NodeProperties::set_type(node, type_);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_reference_equal(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::ReferenceEqual));
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if !Type::maybe(&raw const lhs_type, rhs_type) {
            let replacement = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
            // Make sure we do not widen the type.
            if Type::is(&NodeProperties::get_type(replacement), NodeProperties::get_type(node)) {
                return AdvancedReducer::replace(JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr());
            }
        }
        if Type::is(&raw const rhs_type, Type::boolean())
            && rhs_type.is_heap_constant()
            && Type::is(&raw const lhs_type, Type::boolean())
        {
            let mut maybe_result = ObjectRef::try_get_boolean_value(
                &HeapConstantType::ref_(Type::as_heap_constant(&raw const rhs_type)).base,
                Self::broker(this),
            );
            if maybe_result.base.base.base.base.base.has_value() {
                if *optional::value_mut(&raw mut maybe_result) {
                    return AdvancedReducer::replace(Node::input_at(node, 0));
                } else {
                    Node::trim_input_count(node, 1);
                    NodeProperties::change_op(node, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn number_comparison_for(this: *mut Self, op: *const Operator) -> *const Operator {
        match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
            Some(IrOpcodeValue::StringEqual | IrOpcodeValue::StringOrOddballStrictEqual) => {
                return SimplifiedOperatorBuilder::number_equal(Self::simplified(this));
            }
            Some(IrOpcodeValue::StringLessThan) => {
                return SimplifiedOperatorBuilder::number_less_than(Self::simplified(this));
            }
            Some(IrOpcodeValue::StringLessThanOrEqual) => {
                return SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this));
            }
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn try_reduce_string_comparison_of_string_from_single_char_code_to_constant(
        this: *mut Self,
        comparison: *mut Node,
        string: StringRef,
        inverted: bool,
    ) -> Reduction {
        match Node::opcode(comparison) {
            IrOpcodeValue::StringEqual | IrOpcodeValue::StringOrOddballStrictEqual => {
                if StringRef::length(&raw const string) != 1 {
                    // String.fromCharCode(x) always has length 1.
                    return AdvancedReducer::replace(
                        JSGraph::boolean_constant(Self::jsgraph(this), false).to_node_ptr(),
                    );
                }
            }
            IrOpcodeValue::StringLessThan | IrOpcodeValue::StringLessThanOrEqual => {
                if StringRef::length(&raw const string) == 0 {
                    // String.fromCharCode(x) <= "" is always false,
                    // "" < String.fromCharCode(x) is always true.
                    return AdvancedReducer::replace(
                        JSGraph::boolean_constant(Self::jsgraph(this), inverted).to_node_ptr(),
                    );
                }
            }
            _ => {
                unreachable!();
            }
        }
        Reducer::no_change()
    }

    /// Try to reduces a string comparison of the form
    /// String.fromCharCode(x) {comparison} {constant} if inverted is false,
    /// and {constant} {comparison} String.fromCharCode(x) if inverted is true.
    pub unsafe fn try_reduce_string_comparison_of_string_from_single_char_code(
        this: *mut Self,
        comparison: *mut Node,
        from_char_code: *mut Node,
        constant_type: Type,
        inverted: bool,
    ) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(from_char_code), IrOpcodeValue::StringFromSingleCharCode));
        if !constant_type.is_heap_constant() {
            return Reducer::no_change();
        }
        let constant = HeapConstantType::ref_(Type::as_heap_constant(&raw const constant_type)).base;
        if !ObjectRef::is_string(&raw const constant) {
            return Reducer::no_change();
        }
        let string = ObjectRef::as_string(&raw const constant);
        // Check if comparison can be resolved statically.
        let red = Self::try_reduce_string_comparison_of_string_from_single_char_code_to_constant(
            this, comparison, string, inverted,
        );
        if red.changed() {
            return red;
        }
        let mut comparison_op = Self::number_comparison_for(this, Node::op(comparison));
        let mut from_char_code_repl = NodeProperties::get_value_input(from_char_code, 0);
        let from_char_code_repl_type = NodeProperties::get_type(from_char_code_repl);
        if !Type::is(&raw const from_char_code_repl_type, (*(*this).type_cache).uint16) {
            // Convert to signed int32 to satisfy type of {number_bitwise_and}.
            from_char_code_repl = TFGraph::new_node_with_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_to_int32(Self::simplified(this)),
                from_char_code_repl,
            );
            from_char_code_repl = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                from_char_code_repl,
                JSGraph::constant_no_hole(Self::jsgraph(this), u16::MAX as f64),
            );
        }
        if !StringRef::get_first_char(&raw const string, Self::broker(this)).base.base.base.base.base.has_value() {
            return Reducer::no_change();
        }
        let constant_repl = JSGraph::constant_no_hole(
            Self::jsgraph(this),
            *optional::value_move(&mut StringRef::get_first_char(&raw const string, Self::broker(this))) as f64,
        );
        let number_comparison: *mut Node = if inverted {
            // "x..." <= String.fromCharCode(z) is true if x < z.
            if StringRef::length(&raw const string) > 1
                && matches!(Node::opcode(comparison), IrOpcodeValue::StringLessThanOrEqual)
            {
                comparison_op = SimplifiedOperatorBuilder::number_less_than(Self::simplified(this));
            }
            TFGraph::new_node_with_2_nodes(Self::graph(this), comparison_op, constant_repl, from_char_code_repl)
        } else {
            // String.fromCharCode(z) < "x..." is true if z <= x.
            if StringRef::length(&raw const string) > 1
                && matches!(Node::opcode(comparison), IrOpcodeValue::StringLessThan)
            {
                comparison_op = SimplifiedOperatorBuilder::number_less_than_or_equal(Self::simplified(this));
            }
            TFGraph::new_node_with_2_nodes(Self::graph(this), comparison_op, from_char_code_repl, constant_repl)
        };
        AdvancedReducer::replace_with_value(
            this as *mut AdvancedReducer,
            comparison,
            number_comparison,
            ptr::null_mut(),
            ptr::null_mut(),
        );
        AdvancedReducer::replace(number_comparison)
    }

    pub unsafe fn reduce_string_comparison(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::StringEqual)
                || matches!(Node::opcode(node), IrOpcodeValue::StringLessThan)
                || matches!(Node::opcode(node), IrOpcodeValue::StringLessThanOrEqual)
                || matches!(Node::opcode(node), IrOpcodeValue::StringOrOddballStrictEqual)
        );
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if matches!(Node::opcode(lhs), IrOpcodeValue::StringFromSingleCharCode) {
            if matches!(Node::opcode(rhs), IrOpcodeValue::StringFromSingleCharCode) {
                let mut left = NodeProperties::get_value_input(lhs, 0);
                let mut right = NodeProperties::get_value_input(rhs, 0);
                let left_type = NodeProperties::get_type(left);
                let right_type = NodeProperties::get_type(right);
                if !Type::is(&raw const left_type, (*(*this).type_cache).uint16) {
                    // Convert to signed int32 to satisfy type of {number_bitwise_and}.
                    left = TFGraph::new_node_with_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_to_int32(Self::simplified(this)),
                        left,
                    );
                    left = TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                        left,
                        JSGraph::constant_no_hole(Self::jsgraph(this), u16::MAX as f64),
                    );
                }
                if !Type::is(&raw const right_type, (*(*this).type_cache).uint16) {
                    // Convert to signed int32 to satisfy type of {number_bitwise_and}.
                    right = TFGraph::new_node_with_node(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_to_int32(Self::simplified(this)),
                        right,
                    );
                    right = TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::number_bitwise_and(Self::simplified(this)),
                        right,
                        JSGraph::constant_no_hole(Self::jsgraph(this), u16::MAX as f64),
                    );
                }
                let equal = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    Self::number_comparison_for(this, Node::op(node)),
                    left,
                    right,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    equal,
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
                return AdvancedReducer::replace(equal);
            } else {
                return Self::try_reduce_string_comparison_of_string_from_single_char_code(
                    this, node, lhs, rhs_type, false,
                );
            }
        } else if matches!(Node::opcode(rhs), IrOpcodeValue::StringFromSingleCharCode) {
            return Self::try_reduce_string_comparison_of_string_from_single_char_code(this, node, rhs, lhs_type, true);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_string_length(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::StringLength));
        let input = NodeProperties::get_value_input(node, 0);
        match Node::opcode(input) {
            IrOpcodeValue::HeapConstant => {
                // Constant-fold the String::length of the {input}.
                let m = HeapObjectMatcher::new(input);
                if ObjectRef::is_string(&HeapObjectMatcher::ref_(&raw const m, Self::broker(this)).base) {
                    let length = StringRef::length(&ObjectRef::as_string(
                        &HeapObjectMatcher::ref_(&raw const m, Self::broker(this)).base,
                    ));
                    let value = JSGraph::constant_no_hole(Self::jsgraph(this), length as f64);
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::StringConcat | IrOpcodeValue::NewConsString => {
                // The first value input to the {input} is the resulting length.
                return AdvancedReducer::replace(Node::input_at(input, 0));
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                // Note that this isn't valid for StringFromCodePointAt, since it the
                // string it returns can be 1 or 2 characters long.
                return AdvancedReducer::replace(JSGraph::constant_no_hole(Self::jsgraph(this), 1.0));
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_same_value(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::SameValue));
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if resolve_same_value_renames(lhs) == resolve_same_value_renames(rhs) {
            if NodeProperties::get_type(node).is_none() {
                return Reducer::no_change();
            }
            // SameValue(x,x) => #true
            return AdvancedReducer::replace(JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr());
        } else if Type::is(&raw const lhs_type, Type::unique()) && Type::is(&raw const rhs_type, Type::unique()) {
            // SameValue(x:unique,y:unique) => reference_equal(x,y)
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const lhs_type, Type::string()) && Type::is(&raw const rhs_type, Type::string()) {
            // SameValue(x:string,y:string) => StringEqual(x,y)
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::string_equal(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const lhs_type, Type::minus_zero()) {
            // SameValue(x:minus-zero,y) => object_is_minus_zero(y)
            Node::remove_input(node, 0);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_minus_zero(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const rhs_type, Type::minus_zero()) {
            // SameValue(x,y:minus-zero) => object_is_minus_zero(x)
            Node::remove_input(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_minus_zero(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const lhs_type, Type::nan()) {
            // SameValue(x:nan,y) => object_is_nan(y)
            Node::remove_input(node, 0);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_nan(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const rhs_type, Type::nan()) {
            // SameValue(x,y:nan) => object_is_nan(x)
            Node::remove_input(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::object_is_nan(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const lhs_type, Type::plain_number())
            && Type::is(&raw const rhs_type, Type::plain_number())
        {
            // SameValue(x:plain-number,y:plain-number) => number_equal(x,y)
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::number_equal(Self::simplified(this)));
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_select(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::Select));
        let condition = NodeProperties::get_value_input(node, 0);
        let condition_type = NodeProperties::get_type(condition);
        let vtrue = NodeProperties::get_value_input(node, 1);
        let vtrue_type = NodeProperties::get_type(vtrue);
        let vfalse = NodeProperties::get_value_input(node, 2);
        let vfalse_type = NodeProperties::get_type(vfalse);
        if Type::is(&raw const condition_type, (*this).true_type) {
            // Select(condition:true, vtrue, vfalse) => vtrue
            return AdvancedReducer::replace(vtrue);
        }
        if Type::is(&raw const condition_type, (*this).false_type) {
            // Select(condition:false, vtrue, vfalse) => vfalse
            return AdvancedReducer::replace(vfalse);
        }
        if Type::is(&raw const vtrue_type, (*this).true_type) && Type::is(&raw const vfalse_type, (*this).false_type) {
            // Select(condition, vtrue:true, vfalse:false) => condition
            return AdvancedReducer::replace(condition);
        }
        if Type::is(&raw const vtrue_type, (*this).false_type) && Type::is(&raw const vfalse_type, (*this).true_type) {
            // Select(condition, vtrue:false, vfalse:true) => boolean_not(condition)
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)));
            return Reducer::changed(node);
        }
        // Try to narrow the type of the Select {node}, which might be more precise
        // now after lowering based on types.
        let mut type_ = Type::union_(vtrue_type, vfalse_type, TFGraph::zone(Self::graph(this)));
        let node_type = NodeProperties::get_type(node);
        if !Type::is(&raw const node_type, type_) {
            type_ = Type::intersect(node_type, type_, TFGraph::zone(Self::graph(this)));
            NodeProperties::set_type(node, type_);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_speculative_to_number(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::SpeculativeToNumber));
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::number()) {
            // speculative_to_number(x:number) => x
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_type_of(this: *mut Self, node: *mut Node) -> Reduction {
        let input = Node::input_at(node, 0);
        let type_ = NodeProperties::get_type(input);
        if Type::is(&raw const type_, Type::boolean()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::boolean_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::number()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::number_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::string()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::string_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::bigint()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::bigint_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::symbol()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::symbol_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::other_undetectable_or_undefined()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::undefined_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::non_callable_or_null()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::object_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::is(&raw const type_, Type::function()) {
            return AdvancedReducer::replace(JSGraph::constant_no_hole_object_ref(
                Self::jsgraph(this),
                JSHeapBroker::function_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_typed_array_length(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::TypedArrayLength));
        let input = NodeProperties::get_value_input(node, 0);
        // Constant-fold the length of the {input} if possible.
        let m = HeapObjectMatcher::new(input);
        if ValueMatcher::has_resolved_value(&raw const m.base)
            && ObjectRef::is_js_typed_array(&HeapObjectMatcher::ref_(&raw const m, Self::broker(this)).base)
        {
            let typed_array =
                ObjectRef::as_js_typed_array(&HeapObjectMatcher::ref_(&raw const m, Self::broker(this)).base);
            let byte_length = JSTypedArrayRef::byte_length(&raw const typed_array);
            let elements_kind = JSTypedArrayRef::elements_kind(&raw const typed_array, Self::broker(this));
            if !is_rab_gsab_typed_array_elements_kind(elements_kind) {
                let value = JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    byte_length.wrapping_shr(elements_kind_to_shift_size(elements_kind) as u32) as f64,
                );
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
                return AdvancedReducer::replace(value);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_to_boolean(this: *mut Self, node: *mut Node) -> Reduction {
        let input = Node::input_at(node, 0);
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::boolean()) {
            // ToBoolean(x:boolean) => x
            return AdvancedReducer::replace(input);
        } else if Type::is(&raw const input_type, Type::ordered_number()) {
            // SToBoolean(x:ordered-number) => boolean_not(number_equal(x,#0))
            Node::replace_input(
                node,
                0,
                TFGraph::new_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::number_equal(Self::simplified(this)),
                    input,
                    JSGraph::zero_constant(Self::jsgraph(this)),
                ),
            );
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const input_type, Type::number()) {
            // ToBoolean(x:number) => number_to_boolean(x)
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::number_to_boolean(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const input_type, Type::detectable_receiver_or_null()) {
            // ToBoolean(x:detectable receiver \/ null)
            //   => boolean_not(reference_equal(x,#null))
            Node::replace_input(
                node,
                0,
                TFGraph::new_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    input,
                    JSGraph::null_constant(Self::jsgraph(this)),
                ),
            );
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const input_type, Type::receiver_or_null_or_undefined()) {
            // ToBoolean(x:receiver \/ null \/ undefined)
            //   => boolean_not(object_is_undetectable(x))
            Node::replace_input(
                node,
                0,
                TFGraph::new_node_with_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_undetectable(Self::simplified(this)),
                    input,
                ),
            );
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)));
            return Reducer::changed(node);
        } else if Type::is(&raw const input_type, Type::string()) {
            // ToBoolean(x:string) => boolean_not(reference_equal(x,""))
            Node::replace_input(
                node,
                0,
                TFGraph::new_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    input,
                    JSGraph::empty_string_constant(Self::jsgraph(this)),
                ),
            );
            Node::trim_input_count(node, 1);
            NodeProperties::change_op(node, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)));
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }
}

pub unsafe fn both_are(t1: Type, t2: Type, t3: Type) -> bool {
    Type::is(&raw const t1, t3) && Type::is(&raw const t2, t3)
}

pub unsafe fn neither_can_be(t1: Type, t2: Type, t3: Type) -> bool {
    !Type::maybe(&raw const t1, t3) && !Type::maybe(&raw const t2, t3)
}

pub unsafe fn number_op_from_speculative_number_op(
    simplified: *mut SimplifiedOperatorBuilder,
    op: *const Operator,
) -> *const Operator {
    match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
        Some(IrOpcodeValue::SpeculativeNumberEqual) => return SimplifiedOperatorBuilder::number_equal(simplified),
        Some(IrOpcodeValue::SpeculativeNumberLessThan) => {
            return SimplifiedOperatorBuilder::number_less_than(simplified);
        }
        Some(IrOpcodeValue::SpeculativeNumberLessThanOrEqual) => {
            return SimplifiedOperatorBuilder::number_less_than_or_equal(simplified);
        }
        Some(IrOpcodeValue::SpeculativeNumberAdd) => {
            // Handled by reduce_speculative_number_add.
            unreachable!();
        }
        Some(IrOpcodeValue::SpeculativeNumberSubtract) => {
            return SimplifiedOperatorBuilder::number_subtract(simplified);
        }
        Some(IrOpcodeValue::SpeculativeNumberMultiply) => {
            return SimplifiedOperatorBuilder::number_multiply(simplified);
        }
        Some(IrOpcodeValue::SpeculativeNumberPow) => return SimplifiedOperatorBuilder::number_pow(simplified),
        Some(IrOpcodeValue::SpeculativeNumberDivide) => return SimplifiedOperatorBuilder::number_divide(simplified),
        Some(IrOpcodeValue::SpeculativeNumberModulus) => return SimplifiedOperatorBuilder::number_modulus(simplified),
        _ => {}
    }
    unreachable!()
}

impl TypedOptimization {
    pub unsafe fn reduce_speculative_number_add(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        let hint = number_operation_hint_of(Node::op(node));
        if matches!(hint, NumberOperationHint::Number | NumberOperationHint::NumberOrOddball)
            && both_are(lhs_type, rhs_type, Type::plain_primitive())
            && neither_can_be(lhs_type, rhs_type, Type::string_or_receiver())
        {
            // speculative_number_add(x:-string, y:-string) =>
            //     NumberAdd(ToNumber(x), ToNumber(y))
            let to_num_lhs = Self::convert_plain_primitive_to_number(this, lhs);
            let to_num_rhs = Self::convert_plain_primitive_to_number(this, rhs);
            let value = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                SimplifiedOperatorBuilder::number_add(Self::simplified(this)),
                to_num_lhs,
                to_num_rhs,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_number_input(this: *mut Self, input: *mut Node) -> Reduction {
        // Try constant-folding of JSToNumber with constant inputs.
        let input_type = NodeProperties::get_type(input);
        if Type::is(&raw const input_type, Type::string()) {
            let m = HeapObjectMatcher::new(input);
            if ValueMatcher::has_resolved_value(&raw const m.base)
                && ObjectRef::is_string(&HeapObjectMatcher::ref_(&raw const m, Self::broker(this)).base)
            {
                let mut input_value =
                    ObjectRef::as_string(&HeapObjectMatcher::ref_(&raw const m, Self::broker(this)).base);
                let mut number = StringRef::to_number(&raw mut input_value, Self::broker(this));
                if !number.base.base.base.base.base.has_value() {
                    return Reducer::no_change();
                }
                return AdvancedReducer::replace(JSGraph::constant_no_hole(
                    Self::jsgraph(this),
                    *optional::value_mut(&raw mut number),
                ));
            }
        }
        if input_type.is_heap_constant() {
            let mut input_value = HeapConstantType::ref_(Type::as_heap_constant(&raw const input_type));
            let mut value = 0.0f64;
            if Maybe::to(&ObjectRef::oddball_to_number(&raw const input_value.base, Self::broker(this)), &raw mut value)
            {
                return AdvancedReducer::replace(JSGraph::constant_no_hole(Self::jsgraph(this), value));
            }
        }
        if Type::is(&raw const input_type, Type::number()) {
            // JSToNumber(x:number) => x
            return Reducer::changed(input);
        }
        if Type::is(&raw const input_type, Type::undefined()) {
            // JSToNumber(undefined) => #NaN
            return AdvancedReducer::replace(JSGraph::nan_constant(Self::jsgraph(this)).to_node_ptr());
        }
        if Type::is(&raw const input_type, Type::null()) {
            // JSToNumber(null) => #0
            return AdvancedReducer::replace(JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr());
        }
        Reducer::no_change()
    }

    pub unsafe fn convert_plain_primitive_to_number(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::dcheck!(Type::is(&NodeProperties::get_type(node), Type::plain_primitive()));
        // Avoid inserting too many eager ToNumber() operations.
        let reduction = Self::reduce_js_to_number_input(this, node);
        if reduction.changed() {
            return reduction.replacement();
        }
        if Type::is(&NodeProperties::get_type(node), Type::number()) {
            return node;
        }
        TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::plain_primitive_to_number(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn reduce_speculative_number_binop(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        let hint = number_operation_hint_of(Node::op(node));
        if matches!(hint, NumberOperationHint::Number | NumberOperationHint::NumberOrOddball)
            && both_are(lhs_type, rhs_type, Type::number_or_oddball())
        {
            // We intentionally do this only in the Number and number_or_oddball hint case
            // because simplified lowering of these speculative ops may do some clever
            // reductions in the other cases.
            let to_num_lhs = Self::convert_plain_primitive_to_number(this, lhs);
            let to_num_rhs = Self::convert_plain_primitive_to_number(this, rhs);
            let value = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                number_op_from_speculative_number_op(Self::simplified(this), Node::op(node)),
                to_num_lhs,
                to_num_rhs,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_speculative_number_comparison(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if both_are(lhs_type, rhs_type, Type::signed32()) || both_are(lhs_type, rhs_type, Type::unsigned32()) {
            let value = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                number_op_from_speculative_number_op(Self::simplified(this), Node::op(node)),
                lhs,
                rhs,
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                value,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(JSGraph::isolate(Self::jsgraph(this))) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}
