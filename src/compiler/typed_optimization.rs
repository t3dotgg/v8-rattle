// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/typed-optimization.cc, src/compiler/typed-optimization.h

use std::ptr;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, bitand_4};
use crate::src::base::logging::{check, unreachable};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, OptionalMapRef, StringRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    NumberOperationHint, SimplifiedOperatorBuilder, check_bounds_flag, check_bounds_parameters_of,
    check_maps_parameters_of, elements_transition_with_multiple_sources_of, field_access_of, number_operation_hint_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::{elements_kind_to_shift_size, is_rab_gsab_typed_array_elements_kind};
use crate::src::objects::heap_object::HeapObject;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimization {
    pub base: AdvancedReducer,
    pub dependencies: Ptr<CompilationDependencies>,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub true_type: Type,
    pub false_type: Type,
    pub type_cache: Ptr<TypeCache>,
}

rt::derives!(TypedOptimization, base: AdvancedReducer);

impl TypedOptimization {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"TypedOptimization".p() }

    #[inline]
    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.dependencies }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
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
    unsafe fn destroy(this: *mut TypedOptimization) { TypedOptimization::destroy(&*this) }
}

pub static TYPED_OPTIMIZATION_VTABLE: rt::Const<(rt::VTable<TypedOptimizationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TypedOptimizationVtable {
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

impl TypedOptimization {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        dependencies: Ptr<CompilationDependencies>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(TYPED_OPTIMIZATION_VTABLE));
        self.m().dependencies = dependencies;
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().true_type =
            Type::constant_js_heap_broker_object_ref(broker, broker.true_value().base, self.graph().zone());
        self.m().false_type =
            Type::constant_js_heap_broker_object_ref(broker, broker.false_value().base, self.graph().zone());
        self.m().type_cache = TypeCache::get();
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::ConvertReceiver => return self.reduce_convert_receiver(node),
            IrOpcodeValue::MaybeGrowFastElements => return self.reduce_maybe_grow_fast_elements(node),
            IrOpcodeValue::CheckHeapObject => return self.reduce_check_heap_object(node),
            IrOpcodeValue::CheckBounds => return self.reduce_check_bounds(node),
            IrOpcodeValue::CheckNotTaggedHole => return self.reduce_check_not_tagged_hole(node),
            IrOpcodeValue::CheckMaps => return self.reduce_check_maps(node),
            IrOpcodeValue::CheckNumber => return self.reduce_check_number(node),
            IrOpcodeValue::CheckNumberFitsInt32 => return self.reduce_check_number_fits_int32(node),
            IrOpcodeValue::CheckString => return self.reduce_check_string(node),
            IrOpcodeValue::CheckStringOrStringWrapper => return self.reduce_check_string_or_string_wrapper(node),
            IrOpcodeValue::CheckEqualsInternalizedString => return self.reduce_check_equals_internalized_string(node),
            IrOpcodeValue::CheckEqualsSymbol => return self.reduce_check_equals_symbol(node),
            IrOpcodeValue::LoadField => return self.reduce_load_field(node),
            IrOpcodeValue::NumberCeil | IrOpcodeValue::NumberRound | IrOpcodeValue::NumberTrunc => {
                return self.reduce_number_roundop(node);
            }
            IrOpcodeValue::NumberFloor => return self.reduce_number_floor(node),
            IrOpcodeValue::NumberSilenceNaN => return self.reduce_number_silence_nan(node),
            IrOpcodeValue::NumberToUint8Clamped => return self.reduce_number_to_uint8_clamped(node),
            IrOpcodeValue::Phi => return self.reduce_phi(node),
            IrOpcodeValue::ReferenceEqual => return self.reduce_reference_equal(node),
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => return self.reduce_string_comparison(node),
            IrOpcodeValue::StringLength => return self.reduce_string_length(node),
            IrOpcodeValue::SameValue => return self.reduce_same_value(node),
            IrOpcodeValue::Select => return self.reduce_select(node),
            IrOpcodeValue::TypedArrayLength => return self.reduce_typed_array_length(node),
            IrOpcodeValue::TypeOf => return self.reduce_type_of(node),
            IrOpcodeValue::ToBoolean => return self.reduce_to_boolean(node),
            IrOpcodeValue::SpeculativeToNumber => return self.reduce_speculative_to_number(node),
            IrOpcodeValue::SpeculativeNumberAdd => return self.reduce_speculative_number_add(node),
            IrOpcodeValue::SpeculativeNumberSubtract
            | IrOpcodeValue::SpeculativeNumberMultiply
            | IrOpcodeValue::SpeculativeNumberPow
            | IrOpcodeValue::SpeculativeNumberDivide
            | IrOpcodeValue::SpeculativeNumberModulus => return self.reduce_speculative_number_binop(node),
            IrOpcodeValue::SpeculativeNumberEqual
            | IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual => {
                return self.reduce_speculative_number_comparison(node);
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                return self.reduce_transition_elements_kind_or_check_map(node);
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

pub unsafe fn get_stable_map_from_object_type(broker: Ptr<JSHeapBroker>, object_type: Type) -> OptionalMapRef {
    if object_type.is_heap_constant() {
        let object = object_type.as_heap_constant().ref_();
        let object_map = object.map(broker);
        if object_map.is_stable() {
            return OptionalMapRef::from_ref_map_ref(object_map);
        }
    }
    OptionalMapRef::new()
}

pub unsafe fn resolve_same_value_renames(mut node: Ptr<Node>) -> Ptr<Node> {
    loop {
        match node.opcode() {
            IrOpcodeValue::CheckHeapObject
            | IrOpcodeValue::CheckNumber
            | IrOpcodeValue::CheckNumberFitsInt32
            | IrOpcodeValue::CheckSmi
            | IrOpcodeValue::FinishRegion
            | IrOpcodeValue::TypeGuard => {
                if node.is_dead() {
                    return node;
                } else {
                    node = node.input_at(0);
                }
            }
            _ => return node,
        }
    }
}

impl TypedOptimization {
    pub unsafe fn reduce_convert_receiver(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let value_type = NodeProperties::get_type(value);
        let global_proxy = NodeProperties::get_value_input(node, 2);
        if value_type.is(Type::receiver()) {
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        } else if value_type.is(Type::null_or_undefined()) {
            self.replace_with_value(node, global_proxy, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(global_proxy);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_heap_object(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if !input_type.maybe(Type::signed_small()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_maybe_grow_fast_elements(&self, node: Ptr<Node>) -> Reduction {
        let elements = NodeProperties::get_value_input(node, 1);
        let index = NodeProperties::get_value_input(node, 2);
        let length = NodeProperties::get_value_input(node, 3);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let index_type = NodeProperties::get_type(index);
        let length_type = NodeProperties::get_type(length);
        check!(index_type.is(Type::unsigned31()), c"index_type.Is(Type::Unsigned31())");
        check!(length_type.is(Type::unsigned31()), c"length_type.Is(Type::Unsigned31())");
        if !index_type.is_none() && !length_type.is_none() && index_type.max() < length_type.min() {
            if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                let check_bounds = self.graph().new_node_with_4_nodes(
                    self.simplified().check_bounds(
                        Ptr::to(&mut FeedbackSource::new()),
                        BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS),
                    ),
                    index,
                    length,
                    effect,
                    control,
                );
                self.replace_with_value(node, elements, check_bounds, Ptr::null());
                return AdvancedReducer::replace(check_bounds);
            } else {
                self.relax_effects_and_controls(node);
                return AdvancedReducer::replace(elements);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_bounds(&self, node: Ptr<Node>) -> Reduction {
        let p = check_bounds_parameters_of(node.op());
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if bitand_4(p.flags(), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO).to_mask_type() != 0
            && !input_type.maybe(Type::string())
            && !input_type.maybe(Type::minus_zero())
        {
            NodeProperties::change_op(
                node,
                self.simplified().check_bounds(
                    p.check_parameters().feedback(),
                    p.flags().without(BytecodeGraphBuilderFlags::from_flag(
                        check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO,
                    )),
                ),
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_not_tagged_hole(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if !input_type.maybe(Type::hole()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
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
    dependencies: Ptr<CompilationDependencies>,
) -> bool {
    if object_map.has_value() {
        let begin = maps.begin();
        let end = maps.end();
        while begin.ne(end) {
            let map = begin.deref();
            if map.equals(object_map.deref().base.base) {
                if Ptr::to(&mut object_map.arrow()).arrow().can_transition() {
                    dependencies.depend_on_stable_map(object_map.deref());
                }
                return true;
            }
            begin.inc();
        }
    }
    false
}

impl TypedOptimization {
    pub unsafe fn reduce_check_maps(&self, node: Ptr<Node>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let object_type = NodeProperties::get_type(object);
        let effect = NodeProperties::get_effect_input(node, 0);
        let object_map = get_stable_map_from_object_type(self.broker(), object_type);
        let p = *check_maps_parameters_of(node.op());
        if check_maps_helper(object_map, *p.maps(), self.dependencies()) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_transition_elements_kind_or_check_map(&self, node: Ptr<Node>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let object_type = NodeProperties::get_type(object);
        let effect = NodeProperties::get_effect_input(node, 0);
        let object_map = get_stable_map_from_object_type(self.broker(), object_type);
        let p = *elements_transition_with_multiple_sources_of(node.op());
        if check_maps_helper(object_map, ZoneCompactSet::<MapRef>::with_handle(p.target()), self.dependencies()) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_number(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::number()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_number_fits_int32(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::signed32()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_string(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::string()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_string_or_string_wrapper(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::string_or_string_wrapper()) {
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_equals_internalized_string(&self, node: Ptr<Node>) -> Reduction {
        let exp = NodeProperties::get_value_input(node, 0);
        let exp_type = NodeProperties::get_type(exp);
        let val = NodeProperties::get_value_input(node, 1);
        let val_type = NodeProperties::get_type(val);
        let effect = NodeProperties::get_effect_input(node, 0);
        if val_type.is(exp_type) {
            return AdvancedReducer::replace(effect);
        }
        // TODO(turbofan): Should we also try to optimize the
        // non-internalized String case for {val} here?
        Reducer::no_change()
    }

    pub unsafe fn reduce_check_equals_symbol(&self, node: Ptr<Node>) -> Reduction {
        let exp = NodeProperties::get_value_input(node, 0);
        let exp_type = NodeProperties::get_type(exp);
        let val = NodeProperties::get_value_input(node, 1);
        let val_type = NodeProperties::get_type(val);
        let effect = NodeProperties::get_effect_input(node, 0);
        if val_type.is(exp_type) {
            return AdvancedReducer::replace(effect);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_load_field(&self, node: Ptr<Node>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let object_type = NodeProperties::get_type(object);
        let access = field_access_of(node.op());
        if matches!(access.base_is_tagged, BaseTaggedness::TaggedBase)
            && access.offset as usize == offset_of!(HeapObject, map)
        {
            // We can replace load_field[Map](o) with map if is stable, and
            // o has type Constant(object) and map == object->map, and either
            //  (1) map cannot transition further, or
            //  (2) deoptimization is enabled and we can add a code dependency on the
            //      stability of map (to guard the Constant type information).
            let object_map = get_stable_map_from_object_type(self.broker(), object_type);
            if object_map.has_value() {
                self.dependencies().depend_on_stable_map(object_map.deref());
                let value = self.jsgraph().constant_no_hole_object_ref(object_map.deref().base.base, self.broker());
                self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(value);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_floor(&self, mut node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
            return AdvancedReducer::replace(input);
        }
        if input_type.is(Type::plain_number())
            && (matches!(input.opcode(), IrOpcodeValue::NumberDivide)
                || matches!(input.opcode(), IrOpcodeValue::SpeculativeNumberDivide))
        {
            let lhs = NodeProperties::get_value_input(input, 0);
            let lhs_type = NodeProperties::get_type(lhs);
            let rhs = NodeProperties::get_value_input(input, 1);
            let rhs_type = NodeProperties::get_type(rhs);
            if lhs_type.is_none() || rhs_type.is_none() {
                return Reducer::no_change();
            }
            if lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()) {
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
                node = self.graph().new_node_with_2_nodes(self.simplified().unsigned32_divide(), lhs, rhs);
                return AdvancedReducer::replace(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_roundop(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_silence_nan(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::ordered_number()) {
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_number_to_uint8_clamped(&self, node: Ptr<Node>) -> Reduction {
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(self.type_cache.uint8) {
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_phi(&self, node: Ptr<Node>) -> Reduction {
        // Try to narrow the type of the Phi {node}, which might be more precise now
        // after lowering based on types, i.e. a speculative_number_add has a more
        // precise type than the JSAdd that was in the graph when the Typer was run.
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Phi));
        // Prevent new types from being propagated through loop-related Phis for now.
        // This is to avoid slow convergence of type narrowing when we learn very
        // precise information about loop variables.
        if matches!(NodeProperties::get_control_input(node, 0).opcode(), IrOpcodeValue::Loop) {
            return Reducer::no_change();
        }
        let arity = node.op().value_input_count();
        let mut type_ = NodeProperties::get_type(node.input_at(0));
        for i in 1..arity {
            type_ = Type::union_(type_, NodeProperties::get_type(node.input_at(i)), self.graph().zone());
        }
        let node_type = NodeProperties::get_type(node);
        if !node_type.is(type_) {
            type_ = Type::intersect(node_type, type_, self.graph().zone());
            NodeProperties::set_type(node, type_);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_reference_equal(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::ReferenceEqual));
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if !lhs_type.maybe(rhs_type) {
            let replacement = self.jsgraph().false_constant().to_node_ptr();
            // Make sure we do not widen the type.
            if NodeProperties::get_type(replacement).is(NodeProperties::get_type(node)) {
                return AdvancedReducer::replace(self.jsgraph().false_constant().to_node_ptr());
            }
        }
        if rhs_type.is(Type::boolean()) && rhs_type.is_heap_constant() && lhs_type.is(Type::boolean()) {
            let maybe_result = rhs_type.as_heap_constant().ref_().try_get_boolean_value(self.broker());
            if maybe_result.has_value() {
                if *maybe_result.value_mut() {
                    return AdvancedReducer::replace(node.input_at(0));
                } else {
                    node.trim_input_count(1);
                    NodeProperties::change_op(node, self.simplified().boolean_not());
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn number_comparison_for(&self, op: Ptr<Operator>) -> Ptr<Operator> {
        match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
            Some(IrOpcodeValue::StringEqual | IrOpcodeValue::StringOrOddballStrictEqual) => {
                return self.simplified().number_equal();
            }
            Some(IrOpcodeValue::StringLessThan) => return self.simplified().number_less_than(),
            Some(IrOpcodeValue::StringLessThanOrEqual) => return self.simplified().number_less_than_or_equal(),
            _ => {}
        }
        unreachable!()
    }

    pub unsafe fn try_reduce_string_comparison_of_string_from_single_char_code_to_constant(
        &self,
        comparison: Ptr<Node>,
        string: StringRef,
        inverted: bool,
    ) -> Reduction {
        match comparison.opcode() {
            IrOpcodeValue::StringEqual | IrOpcodeValue::StringOrOddballStrictEqual => {
                if string.length() != 1 {
                    // String.fromCharCode(x) always has length 1.
                    return AdvancedReducer::replace(self.jsgraph().boolean_constant(false).to_node_ptr());
                }
            }
            IrOpcodeValue::StringLessThan | IrOpcodeValue::StringLessThanOrEqual => {
                if string.length() == 0 {
                    // String.fromCharCode(x) <= "" is always false,
                    // "" < String.fromCharCode(x) is always true.
                    return AdvancedReducer::replace(self.jsgraph().boolean_constant(inverted).to_node_ptr());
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
        &self,
        comparison: Ptr<Node>,
        from_char_code: Ptr<Node>,
        constant_type: Type,
        inverted: bool,
    ) -> Reduction {
        rt::dcheck!(matches!(from_char_code.opcode(), IrOpcodeValue::StringFromSingleCharCode));
        if !constant_type.is_heap_constant() {
            return Reducer::no_change();
        }
        let constant = constant_type.as_heap_constant().ref_().base;
        if !constant.is_string() {
            return Reducer::no_change();
        }
        let string = constant.as_string();
        // Check if comparison can be resolved statically.
        let red =
            self.try_reduce_string_comparison_of_string_from_single_char_code_to_constant(comparison, string, inverted);
        if red.changed() {
            return red;
        }
        let mut comparison_op = self.number_comparison_for(comparison.op());
        let mut from_char_code_repl = NodeProperties::get_value_input(from_char_code, 0);
        let from_char_code_repl_type = NodeProperties::get_type(from_char_code_repl);
        if !from_char_code_repl_type.is(self.type_cache.uint16) {
            // Convert to signed int32 to satisfy type of {number_bitwise_and}.
            from_char_code_repl =
                self.graph().new_node_with_node(self.simplified().number_to_int32(), from_char_code_repl);
            from_char_code_repl = self.graph().new_node_with_2_nodes(
                self.simplified().number_bitwise_and(),
                from_char_code_repl,
                self.jsgraph().constant_no_hole(u16::MAX as f64),
            );
        }
        if !string.get_first_char(self.broker()).has_value() {
            return Reducer::no_change();
        }
        let constant_repl =
            self.jsgraph().constant_no_hole(*Ptr::to(&mut string.get_first_char(self.broker())).value_move() as f64);
        let number_comparison: Ptr<Node> = if inverted {
            // "x..." <= String.fromCharCode(z) is true if x < z.
            if string.length() > 1 && matches!(comparison.opcode(), IrOpcodeValue::StringLessThanOrEqual) {
                comparison_op = self.simplified().number_less_than();
            }
            self.graph().new_node_with_2_nodes(comparison_op, constant_repl, from_char_code_repl)
        } else {
            // String.fromCharCode(z) < "x..." is true if z <= x.
            if string.length() > 1 && matches!(comparison.opcode(), IrOpcodeValue::StringLessThan) {
                comparison_op = self.simplified().number_less_than_or_equal();
            }
            self.graph().new_node_with_2_nodes(comparison_op, from_char_code_repl, constant_repl)
        };
        self.replace_with_value(comparison, number_comparison, Ptr::null(), Ptr::null());
        AdvancedReducer::replace(number_comparison)
    }

    pub unsafe fn reduce_string_comparison(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::StringEqual)
                || matches!(node.opcode(), IrOpcodeValue::StringLessThan)
                || matches!(node.opcode(), IrOpcodeValue::StringLessThanOrEqual)
                || matches!(node.opcode(), IrOpcodeValue::StringOrOddballStrictEqual)
        );
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if matches!(lhs.opcode(), IrOpcodeValue::StringFromSingleCharCode) {
            if matches!(rhs.opcode(), IrOpcodeValue::StringFromSingleCharCode) {
                let mut left = NodeProperties::get_value_input(lhs, 0);
                let mut right = NodeProperties::get_value_input(rhs, 0);
                let left_type = NodeProperties::get_type(left);
                let right_type = NodeProperties::get_type(right);
                if !left_type.is(self.type_cache.uint16) {
                    // Convert to signed int32 to satisfy type of {number_bitwise_and}.
                    left = self.graph().new_node_with_node(self.simplified().number_to_int32(), left);
                    left = self.graph().new_node_with_2_nodes(
                        self.simplified().number_bitwise_and(),
                        left,
                        self.jsgraph().constant_no_hole(u16::MAX as f64),
                    );
                }
                if !right_type.is(self.type_cache.uint16) {
                    // Convert to signed int32 to satisfy type of {number_bitwise_and}.
                    right = self.graph().new_node_with_node(self.simplified().number_to_int32(), right);
                    right = self.graph().new_node_with_2_nodes(
                        self.simplified().number_bitwise_and(),
                        right,
                        self.jsgraph().constant_no_hole(u16::MAX as f64),
                    );
                }
                let equal = self.graph().new_node_with_2_nodes(self.number_comparison_for(node.op()), left, right);
                self.replace_with_value(node, equal, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(equal);
            } else {
                return self.try_reduce_string_comparison_of_string_from_single_char_code(node, lhs, rhs_type, false);
            }
        } else if matches!(rhs.opcode(), IrOpcodeValue::StringFromSingleCharCode) {
            return self.try_reduce_string_comparison_of_string_from_single_char_code(node, rhs, lhs_type, true);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_string_length(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::StringLength));
        let input = NodeProperties::get_value_input(node, 0);
        match input.opcode() {
            IrOpcodeValue::HeapConstant => {
                // Constant-fold the String::length of the {input}.
                let m = HeapObjectMatcher::new(input);
                if m.ref_(self.broker()).is_string() {
                    let length = m.ref_(self.broker()).as_string().length();
                    let value = self.jsgraph().constant_no_hole(length as f64);
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::StringConcat | IrOpcodeValue::NewConsString => {
                // The first value input to the {input} is the resulting length.
                return AdvancedReducer::replace(input.input_at(0));
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                // Note that this isn't valid for StringFromCodePointAt, since it the
                // string it returns can be 1 or 2 characters long.
                return AdvancedReducer::replace(self.jsgraph().constant_no_hole(1.0));
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_same_value(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::SameValue));
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if resolve_same_value_renames(lhs) == resolve_same_value_renames(rhs) {
            if NodeProperties::get_type(node).is_none() {
                return Reducer::no_change();
            }
            // SameValue(x,x) => #true
            return AdvancedReducer::replace(self.jsgraph().true_constant().to_node_ptr());
        } else if lhs_type.is(Type::unique()) && rhs_type.is(Type::unique()) {
            // SameValue(x:unique,y:unique) => reference_equal(x,y)
            NodeProperties::change_op(node, self.simplified().reference_equal());
            return Reducer::changed(node);
        } else if lhs_type.is(Type::string()) && rhs_type.is(Type::string()) {
            // SameValue(x:string,y:string) => StringEqual(x,y)
            NodeProperties::change_op(node, self.simplified().string_equal());
            return Reducer::changed(node);
        } else if lhs_type.is(Type::minus_zero()) {
            // SameValue(x:minus-zero,y) => object_is_minus_zero(y)
            node.remove_input(0);
            NodeProperties::change_op(node, self.simplified().object_is_minus_zero());
            return Reducer::changed(node);
        } else if rhs_type.is(Type::minus_zero()) {
            // SameValue(x,y:minus-zero) => object_is_minus_zero(x)
            node.remove_input(1);
            NodeProperties::change_op(node, self.simplified().object_is_minus_zero());
            return Reducer::changed(node);
        } else if lhs_type.is(Type::nan()) {
            // SameValue(x:nan,y) => object_is_nan(y)
            node.remove_input(0);
            NodeProperties::change_op(node, self.simplified().object_is_nan());
            return Reducer::changed(node);
        } else if rhs_type.is(Type::nan()) {
            // SameValue(x,y:nan) => object_is_nan(x)
            node.remove_input(1);
            NodeProperties::change_op(node, self.simplified().object_is_nan());
            return Reducer::changed(node);
        } else if lhs_type.is(Type::plain_number()) && rhs_type.is(Type::plain_number()) {
            // SameValue(x:plain-number,y:plain-number) => number_equal(x,y)
            NodeProperties::change_op(node, self.simplified().number_equal());
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_select(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Select));
        let condition = NodeProperties::get_value_input(node, 0);
        let condition_type = NodeProperties::get_type(condition);
        let vtrue = NodeProperties::get_value_input(node, 1);
        let vtrue_type = NodeProperties::get_type(vtrue);
        let vfalse = NodeProperties::get_value_input(node, 2);
        let vfalse_type = NodeProperties::get_type(vfalse);
        if condition_type.is(self.true_type) {
            // Select(condition:true, vtrue, vfalse) => vtrue
            return AdvancedReducer::replace(vtrue);
        }
        if condition_type.is(self.false_type) {
            // Select(condition:false, vtrue, vfalse) => vfalse
            return AdvancedReducer::replace(vfalse);
        }
        if vtrue_type.is(self.true_type) && vfalse_type.is(self.false_type) {
            // Select(condition, vtrue:true, vfalse:false) => condition
            return AdvancedReducer::replace(condition);
        }
        if vtrue_type.is(self.false_type) && vfalse_type.is(self.true_type) {
            // Select(condition, vtrue:false, vfalse:true) => boolean_not(condition)
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().boolean_not());
            return Reducer::changed(node);
        }
        // Try to narrow the type of the Select {node}, which might be more precise
        // now after lowering based on types.
        let mut type_ = Type::union_(vtrue_type, vfalse_type, self.graph().zone());
        let node_type = NodeProperties::get_type(node);
        if !node_type.is(type_) {
            type_ = Type::intersect(node_type, type_, self.graph().zone());
            NodeProperties::set_type(node, type_);
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_speculative_to_number(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::SpeculativeToNumber));
        let input = NodeProperties::get_value_input(node, 0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::number()) {
            // speculative_to_number(x:number) => x
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(input);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_type_of(&self, node: Ptr<Node>) -> Reduction {
        let input = node.input_at(0);
        let type_ = NodeProperties::get_type(input);
        if type_.is(Type::boolean()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().boolean_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::number()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().number_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::string()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().string_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::bigint()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().bigint_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::symbol()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().symbol_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::other_undetectable_or_undefined()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().undefined_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::non_callable_or_null()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().object_string().base.base.base.base, self.broker()),
            );
        } else if type_.is(Type::function()) {
            return AdvancedReducer::replace(
                self.jsgraph()
                    .constant_no_hole_object_ref(self.broker().function_string().base.base.base.base, self.broker()),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_typed_array_length(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::TypedArrayLength));
        let input = NodeProperties::get_value_input(node, 0);
        // Constant-fold the length of the {input} if possible.
        let m = HeapObjectMatcher::new(input);
        if m.has_resolved_value() && m.ref_(self.broker()).is_js_typed_array() {
            let typed_array = m.ref_(self.broker()).as_js_typed_array();
            let byte_length = typed_array.byte_length();
            let elements_kind = typed_array.elements_kind(self.broker());
            if !is_rab_gsab_typed_array_elements_kind(elements_kind) {
                let value = self.jsgraph().constant_no_hole(
                    byte_length.wrapping_shr(elements_kind_to_shift_size(elements_kind) as u32) as f64,
                );
                self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                return AdvancedReducer::replace(value);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_to_boolean(&self, node: Ptr<Node>) -> Reduction {
        let input = node.input_at(0);
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::boolean()) {
            // ToBoolean(x:boolean) => x
            return AdvancedReducer::replace(input);
        } else if input_type.is(Type::ordered_number()) {
            // SToBoolean(x:ordered-number) => boolean_not(number_equal(x,#0))
            node.replace_input(
                0,
                self.graph().new_node(self.simplified().number_equal(), input, self.jsgraph().zero_constant()),
            );
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().boolean_not());
            return Reducer::changed(node);
        } else if input_type.is(Type::number()) {
            // ToBoolean(x:number) => number_to_boolean(x)
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().number_to_boolean());
            return Reducer::changed(node);
        } else if input_type.is(Type::detectable_receiver_or_null()) {
            // ToBoolean(x:detectable receiver \/ null)
            //   => boolean_not(reference_equal(x,#null))
            node.replace_input(
                0,
                self.graph().new_node(self.simplified().reference_equal(), input, self.jsgraph().null_constant()),
            );
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().boolean_not());
            return Reducer::changed(node);
        } else if input_type.is(Type::receiver_or_null_or_undefined()) {
            // ToBoolean(x:receiver \/ null \/ undefined)
            //   => boolean_not(object_is_undetectable(x))
            node.replace_input(0, self.graph().new_node_with_node(self.simplified().object_is_undetectable(), input));
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().boolean_not());
            return Reducer::changed(node);
        } else if input_type.is(Type::string()) {
            // ToBoolean(x:string) => boolean_not(reference_equal(x,""))
            node.replace_input(
                0,
                self.graph().new_node(
                    self.simplified().reference_equal(),
                    input,
                    self.jsgraph().empty_string_constant(),
                ),
            );
            node.trim_input_count(1);
            NodeProperties::change_op(node, self.simplified().boolean_not());
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }
}

pub unsafe fn both_are(t1: Type, t2: Type, t3: Type) -> bool { t1.is(t3) && t2.is(t3) }

pub unsafe fn neither_can_be(t1: Type, t2: Type, t3: Type) -> bool { !t1.maybe(t3) && !t2.maybe(t3) }

pub unsafe fn number_op_from_speculative_number_op(
    simplified: Ptr<SimplifiedOperatorBuilder>,
    op: Ptr<Operator>,
) -> Ptr<Operator> {
    match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
        Some(IrOpcodeValue::SpeculativeNumberEqual) => return simplified.number_equal(),
        Some(IrOpcodeValue::SpeculativeNumberLessThan) => return simplified.number_less_than(),
        Some(IrOpcodeValue::SpeculativeNumberLessThanOrEqual) => return simplified.number_less_than_or_equal(),
        Some(IrOpcodeValue::SpeculativeNumberAdd) => {
            // Handled by reduce_speculative_number_add.
            unreachable!();
        }
        Some(IrOpcodeValue::SpeculativeNumberSubtract) => return simplified.number_subtract(),
        Some(IrOpcodeValue::SpeculativeNumberMultiply) => return simplified.number_multiply(),
        Some(IrOpcodeValue::SpeculativeNumberPow) => return simplified.number_pow(),
        Some(IrOpcodeValue::SpeculativeNumberDivide) => return simplified.number_divide(),
        Some(IrOpcodeValue::SpeculativeNumberModulus) => return simplified.number_modulus(),
        _ => {}
    }
    unreachable!()
}

impl TypedOptimization {
    pub unsafe fn reduce_speculative_number_add(&self, node: Ptr<Node>) -> Reduction {
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        let hint = number_operation_hint_of(node.op());
        if matches!(hint, NumberOperationHint::Number | NumberOperationHint::NumberOrOddball)
            && both_are(lhs_type, rhs_type, Type::plain_primitive())
            && neither_can_be(lhs_type, rhs_type, Type::string_or_receiver())
        {
            // speculative_number_add(x:-string, y:-string) =>
            //     NumberAdd(ToNumber(x), ToNumber(y))
            let to_num_lhs = self.convert_plain_primitive_to_number(lhs);
            let to_num_rhs = self.convert_plain_primitive_to_number(rhs);
            let value = self.graph().new_node_with_2_nodes(self.simplified().number_add(), to_num_lhs, to_num_rhs);
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_js_to_number_input(&self, input: Ptr<Node>) -> Reduction {
        // Try constant-folding of JSToNumber with constant inputs.
        let input_type = NodeProperties::get_type(input);
        if input_type.is(Type::string()) {
            let m = HeapObjectMatcher::new(input);
            if m.has_resolved_value() && m.ref_(self.broker()).is_string() {
                let input_value = m.ref_(self.broker()).as_string();
                let number = input_value.to_number(self.broker());
                if !number.has_value() {
                    return Reducer::no_change();
                }
                return AdvancedReducer::replace(self.jsgraph().constant_no_hole(*number.value_mut()));
            }
        }
        if input_type.is_heap_constant() {
            let input_value = input_type.as_heap_constant().ref_();
            let mut value = 0.0f64;
            if input_value.oddball_to_number(self.broker()).to(value.p()) {
                return AdvancedReducer::replace(self.jsgraph().constant_no_hole(value));
            }
        }
        if input_type.is(Type::number()) {
            // JSToNumber(x:number) => x
            return Reducer::changed(input);
        }
        if input_type.is(Type::undefined()) {
            // JSToNumber(undefined) => #NaN
            return AdvancedReducer::replace(self.jsgraph().nan_constant().to_node_ptr());
        }
        if input_type.is(Type::null()) {
            // JSToNumber(null) => #0
            return AdvancedReducer::replace(self.jsgraph().zero_constant().to_node_ptr());
        }
        Reducer::no_change()
    }

    pub unsafe fn convert_plain_primitive_to_number(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(NodeProperties::get_type(node).is(Type::plain_primitive()));
        // Avoid inserting too many eager ToNumber() operations.
        let reduction = self.reduce_js_to_number_input(node);
        if reduction.changed() {
            return reduction.replacement();
        }
        if NodeProperties::get_type(node).is(Type::number()) {
            return node;
        }
        self.graph().new_node_with_node(self.simplified().plain_primitive_to_number(), node)
    }

    pub unsafe fn reduce_speculative_number_binop(&self, node: Ptr<Node>) -> Reduction {
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        let hint = number_operation_hint_of(node.op());
        if matches!(hint, NumberOperationHint::Number | NumberOperationHint::NumberOrOddball)
            && both_are(lhs_type, rhs_type, Type::number_or_oddball())
        {
            // We intentionally do this only in the Number and number_or_oddball hint case
            // because simplified lowering of these speculative ops may do some clever
            // reductions in the other cases.
            let to_num_lhs = self.convert_plain_primitive_to_number(lhs);
            let to_num_rhs = self.convert_plain_primitive_to_number(rhs);
            let value = self.graph().new_node_with_2_nodes(
                number_op_from_speculative_number_op(self.simplified(), node.op()),
                to_num_lhs,
                to_num_rhs,
            );
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_speculative_number_comparison(&self, node: Ptr<Node>) -> Reduction {
        let lhs = NodeProperties::get_value_input(node, 0);
        let rhs = NodeProperties::get_value_input(node, 1);
        let lhs_type = NodeProperties::get_type(lhs);
        let rhs_type = NodeProperties::get_type(rhs);
        if both_are(lhs_type, rhs_type, Type::signed32()) || both_are(lhs_type, rhs_type, Type::unsigned32()) {
            let value = self.graph().new_node_with_2_nodes(
                number_op_from_speculative_number_op(self.simplified(), node.op()),
                lhs,
                rhs,
            );
            self.replace_with_value(node, value, Ptr::null(), Ptr::null());
            return AdvancedReducer::replace(value);
        }
        Reducer::no_change()
    }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.jsgraph().isolate().factory() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
