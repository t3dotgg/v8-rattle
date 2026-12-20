// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/typed-optimization.cc, src/compiler/typed-optimization.h

use crate::include::v8_maybe::Maybe;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::kTaggedBase;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{
    HeapObjectRef, JSTypedArrayRef, MapRef, ObjectRef, OptionalRef, OptionalRef_ArrowOperatorHelper, StringRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckBoundsParameters, CheckBoundsParametersOf, CheckMapsParameters, CheckMapsParametersOf, CheckParameters,
    ElementsTransitionWithMultipleSources, ElementsTransitionWithMultipleSourcesOf, FieldAccessOf,
    NumberOperationHintOf, SimplifiedOperatorBuilder, check_bounds_flag, number_operation_hint,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::{ElementsKindToShiftSize, IsRabGsabTypedArrayElementsKind};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::Null;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use rt::offset_of;

impl TypedOptimization {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        dependencies: *mut CompilationDependencies,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const TypedOptimization_VTABLE.0.0.slots as *const rt::Table;
        (*this).dependencies_ = dependencies;
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).true_type_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::true_value(broker).base,
            TFGraph::zone(Self::graph(this)),
        );
        (*this).false_type_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::false_value(broker).base,
            TFGraph::zone(Self::graph(this)),
        );
        (*this).type_cache_ = TypeCache::Get();
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kConvertReceiver => return Self::ReduceConvertReceiver(this, node),
            IrOpcode::kMaybeGrowFastElements => return Self::ReduceMaybeGrowFastElements(this, node),
            IrOpcode::kCheckHeapObject => return Self::ReduceCheckHeapObject(this, node),
            IrOpcode::kCheckBounds => return Self::ReduceCheckBounds(this, node),
            IrOpcode::kCheckNotTaggedHole => return Self::ReduceCheckNotTaggedHole(this, node),
            IrOpcode::kCheckMaps => return Self::ReduceCheckMaps(this, node),
            IrOpcode::kCheckNumber => return Self::ReduceCheckNumber(this, node),
            IrOpcode::kCheckNumberFitsInt32 => return Self::ReduceCheckNumberFitsInt32(this, node),
            IrOpcode::kCheckString => return Self::ReduceCheckString(this, node),
            IrOpcode::kCheckStringOrStringWrapper => return Self::ReduceCheckStringOrStringWrapper(this, node),
            IrOpcode::kCheckEqualsInternalizedString => return Self::ReduceCheckEqualsInternalizedString(this, node),
            IrOpcode::kCheckEqualsSymbol => return Self::ReduceCheckEqualsSymbol(this, node),
            IrOpcode::kLoadField => return Self::ReduceLoadField(this, node),
            IrOpcode::kNumberCeil | IrOpcode::kNumberRound | IrOpcode::kNumberTrunc => {
                return Self::ReduceNumberRoundop(this, node);
            }
            IrOpcode::kNumberFloor => return Self::ReduceNumberFloor(this, node),
            IrOpcode::kNumberSilenceNaN => return Self::ReduceNumberSilenceNaN(this, node),
            IrOpcode::kNumberToUint8Clamped => return Self::ReduceNumberToUint8Clamped(this, node),
            IrOpcode::kPhi => return Self::ReducePhi(this, node),
            IrOpcode::kReferenceEqual => return Self::ReduceReferenceEqual(this, node),
            IrOpcode::kStringEqual
            | IrOpcode::kStringLessThan
            | IrOpcode::kStringLessThanOrEqual
            | IrOpcode::kStringOrOddballStrictEqual => return Self::ReduceStringComparison(this, node),
            IrOpcode::kStringLength => return Self::ReduceStringLength(this, node),
            IrOpcode::kSameValue => return Self::ReduceSameValue(this, node),
            IrOpcode::kSelect => return Self::ReduceSelect(this, node),
            IrOpcode::kTypedArrayLength => return Self::ReduceTypedArrayLength(this, node),
            IrOpcode::kTypeOf => return Self::ReduceTypeOf(this, node),
            IrOpcode::kToBoolean => return Self::ReduceToBoolean(this, node),
            IrOpcode::kSpeculativeToNumber => return Self::ReduceSpeculativeToNumber(this, node),
            IrOpcode::kSpeculativeNumberAdd => return Self::ReduceSpeculativeNumberAdd(this, node),
            IrOpcode::kSpeculativeNumberSubtract
            | IrOpcode::kSpeculativeNumberMultiply
            | IrOpcode::kSpeculativeNumberPow
            | IrOpcode::kSpeculativeNumberDivide
            | IrOpcode::kSpeculativeNumberModulus => return Self::ReduceSpeculativeNumberBinop(this, node),
            IrOpcode::kSpeculativeNumberEqual
            | IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual => {
                return Self::ReduceSpeculativeNumberComparison(this, node);
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                return Self::ReduceTransitionElementsKindOrCheckMap(this, node);
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

pub unsafe fn GetStableMapFromObjectType(broker: *mut JSHeapBroker, object_type: Type) -> OptionalRef<MapRef> {
    if object_type.IsHeapConstant() {
        let object = HeapConstantType::Ref(Type::AsHeapConstant(&raw const object_type));
        let object_map = HeapObjectRef::map(&raw const object, broker);
        if MapRef::is_stable(&raw const object_map) {
            return OptionalRef::<MapRef>::new_MapRef(object_map);
        }
    }
    OptionalRef::<MapRef>::new()
}

pub unsafe fn ResolveSameValueRenames(mut node: *mut Node) -> *mut Node {
    loop {
        match Node::opcode(node) {
            IrOpcode::kCheckHeapObject
            | IrOpcode::kCheckNumber
            | IrOpcode::kCheckNumberFitsInt32
            | IrOpcode::kCheckSmi
            | IrOpcode::kFinishRegion
            | IrOpcode::kTypeGuard => {
                if Node::IsDead(node) {
                    return node;
                } else {
                    node = Node::InputAt(node, 0);
                }
            }
            _ => return node,
        }
    }
}

impl TypedOptimization {
    pub unsafe fn ReduceConvertReceiver(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let value_type = NodeProperties::GetType(value);
        let global_proxy = NodeProperties::GetValueInput(node, 2);
        if Type::Is(&raw const value_type, Type::Receiver()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                value,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(value);
        } else if Type::Is(&raw const value_type, Type::NullOrUndefined()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                global_proxy,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(global_proxy);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckHeapObject(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if !Type::Maybe(&raw const input_type, Type::SignedSmall()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceMaybeGrowFastElements(this: *mut Self, node: *mut Node) -> Reduction {
        let elements = NodeProperties::GetValueInput(node, 1);
        let index = NodeProperties::GetValueInput(node, 2);
        let length = NodeProperties::GetValueInput(node, 3);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let index_type = NodeProperties::GetType(index);
        let length_type = NodeProperties::GetType(length);
        rt::check!(Type::Is(&raw const index_type, Type::Unsigned31()), V8_Fatal, c"index_type.Is(Type::Unsigned31())");
        rt::check!(
            Type::Is(&raw const length_type, Type::Unsigned31()),
            V8_Fatal,
            c"length_type.Is(Type::Unsigned31())"
        );
        if !index_type.IsNone()
            && !length_type.IsNone()
            && Type::Max(&raw const index_type) < Type::Min(&raw const length_type)
        {
            if FlagValues::turbo_typer_hardening.to_bool() {
                let check_bounds = TFGraph::NewNode_Node_ptr_7d0a(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckBounds(
                        Self::simplified(this),
                        &FeedbackSource::new(),
                        Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kAbortOnOutOfBounds),
                    ),
                    index,
                    length,
                    effect,
                    control,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    elements,
                    check_bounds,
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(check_bounds);
            } else {
                AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
                return AdvancedReducer::Replace(elements);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckBounds(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CheckBoundsParametersOf(Node::op(node));
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if base_op_and_T_T_da37f(CheckBoundsParameters::flags(p), check_bounds_flag::kConvertStringAndMinusZero)
            .base_to_u8_const_a53a3()
            != 0
            && !Type::Maybe(&raw const input_type, Type::String_())
            && !Type::Maybe(&raw const input_type, Type::MinusZero())
        {
            NodeProperties::ChangeOp(
                node,
                SimplifiedOperatorBuilder::CheckBounds(
                    Self::simplified(this),
                    CheckParameters::feedback(CheckBoundsParameters::check_parameters(p)),
                    Flags::<u8, u8>::without(
                        &CheckBoundsParameters::flags(p),
                        Flags::<u8, u8>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
                    ),
                ),
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckNotTaggedHole(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if !Type::Maybe(&raw const input_type, Type::Hole()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }
}

/// The CheckMaps(o, ...map...) can be eliminated if map is stable,
/// o has type Constant(object) and map == object->map, and either
///  (1) map cannot transition further, or
///  (2) we can add a code dependency on the stability of map
///      (to guard the Constant type information).
pub unsafe fn CheckMapsHelper(
    object_map: OptionalRef<MapRef>,
    maps: ZoneCompactSet<MapRef>,
    dependencies: *mut CompilationDependencies,
) -> bool {
    if object_map.has_value() {
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(&raw const maps);
        while begin_1.op_ne(end_1) {
            let map = begin_1.op_deref();
            if ObjectRef::equals(&raw const map.base.base, object_map.compiler_op_deref_const_071cb().base.base) {
                if MapRef::CanTransition(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                    &mut object_map.compiler_op_arrow_const_e229c(),
                )) {
                    CompilationDependencies::DependOnStableMap(
                        dependencies,
                        object_map.compiler_op_deref_const_071cb(),
                    );
                }
                return true;
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
    }
    false
}

impl TypedOptimization {
    pub unsafe fn ReduceCheckMaps(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let object_type = NodeProperties::GetType(object);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let object_map = GetStableMapFromObjectType(Self::broker(this), object_type);
        let p = *CheckMapsParametersOf(Node::op(node));
        if CheckMapsHelper(object_map, *CheckMapsParameters::maps(&raw const p), Self::dependencies(this)) {
            return AdvancedReducer::Replace(effect);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceTransitionElementsKindOrCheckMap(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let object_type = NodeProperties::GetType(object);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let object_map = GetStableMapFromObjectType(Self::broker(this), object_type);
        let p = *ElementsTransitionWithMultipleSourcesOf(Node::op(node));
        if CheckMapsHelper(
            object_map,
            ZoneCompactSet::<MapRef>::new_MapRef(ElementsTransitionWithMultipleSources::target(&raw const p)),
            Self::dependencies(this),
        ) {
            return AdvancedReducer::Replace(effect);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckNumber(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::Number()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckNumberFitsInt32(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::Signed32()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckString(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::String_()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckStringOrStringWrapper(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::StringOrStringWrapper()) {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckEqualsInternalizedString(this: *mut Self, node: *mut Node) -> Reduction {
        let exp = NodeProperties::GetValueInput(node, 0);
        let exp_type = NodeProperties::GetType(exp);
        let val = NodeProperties::GetValueInput(node, 1);
        let val_type = NodeProperties::GetType(val);
        let effect = NodeProperties::GetEffectInput(node, 0);
        if Type::Is(&raw const val_type, exp_type) {
            return AdvancedReducer::Replace(effect);
        }
        // TODO(turbofan): Should we also try to optimize the
        // non-internalized String case for {val} here?
        Reducer::NoChange()
    }

    pub unsafe fn ReduceCheckEqualsSymbol(this: *mut Self, node: *mut Node) -> Reduction {
        let exp = NodeProperties::GetValueInput(node, 0);
        let exp_type = NodeProperties::GetType(exp);
        let val = NodeProperties::GetValueInput(node, 1);
        let val_type = NodeProperties::GetType(val);
        let effect = NodeProperties::GetEffectInput(node, 0);
        if Type::Is(&raw const val_type, exp_type) {
            return AdvancedReducer::Replace(effect);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceLoadField(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let object_type = NodeProperties::GetType(object);
        let access = FieldAccessOf(Node::op(node));
        if (*access).base_is_tagged == kTaggedBase && (*access).offset as usize == offset_of!(HeapObject, map_) {
            // We can replace LoadField[Map](o) with map if is stable, and
            // o has type Constant(object) and map == object->map, and either
            //  (1) map cannot transition further, or
            //  (2) deoptimization is enabled and we can add a code dependency on the
            //      stability of map (to guard the Constant type information).
            let object_map = GetStableMapFromObjectType(Self::broker(this), object_type);
            if object_map.has_value() {
                CompilationDependencies::DependOnStableMap(
                    Self::dependencies(this),
                    object_map.compiler_op_deref_const_071cb(),
                );
                let value = JSGraph::ConstantNoHole_ObjectRef(
                    Self::jsgraph(this),
                    object_map.compiler_op_deref_const_071cb().base.base,
                    Self::broker(this),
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
        Reducer::NoChange()
    }

    pub unsafe fn ReduceNumberFloor(this: *mut Self, mut node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
            return AdvancedReducer::Replace(input);
        }
        if Type::Is(&raw const input_type, Type::PlainNumber())
            && (Node::opcode(input) == IrOpcode::kNumberDivide
                || Node::opcode(input) == IrOpcode::kSpeculativeNumberDivide)
        {
            let lhs = NodeProperties::GetValueInput(input, 0);
            let lhs_type = NodeProperties::GetType(lhs);
            let rhs = NodeProperties::GetValueInput(input, 1);
            let rhs_type = NodeProperties::GetType(rhs);
            if lhs_type.IsNone() || rhs_type.IsNone() {
                return Reducer::NoChange();
            }
            if Type::Is(&raw const lhs_type, Type::Unsigned32()) && Type::Is(&raw const rhs_type, Type::Unsigned32()) {
                // We can replace
                //
                //   NumberFloor(NumberDivide(lhs: unsigned32,
                //                            rhs: unsigned32)): plain-number
                //
                // with
                //
                //   Unsigned32Divide(lhs, rhs)
                //
                // and have the new node typed to [0...lhs.Max],
                // as the truncated result must be lower than {lhs}'s maximum
                // value (note that {rhs} cannot be less than 1 due to the
                // plain-number type constraint on the {node}).
                node = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::Unsigned32Divide(Self::simplified(this)),
                    lhs,
                    rhs,
                );
                return AdvancedReducer::Replace(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceNumberRoundop(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceNumberSilenceNaN(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::OrderedNumber()) {
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceNumberToUint8Clamped(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, (*(*this).type_cache_).kUint8) {
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReducePhi(this: *mut Self, node: *mut Node) -> Reduction {
        // Try to narrow the type of the Phi {node}, which might be more precise now
        // after lowering based on types, i.e. a SpeculativeNumberAdd has a more
        // precise type than the JSAdd that was in the graph when the Typer was run.
        // Prevent new types from being propagated through loop-related Phis for now.
        // This is to avoid slow convergence of type narrowing when we learn very
        // precise information about loop variables.
        if Node::opcode(NodeProperties::GetControlInput(node, 0)) == IrOpcode::kLoop {
            return Reducer::NoChange();
        }
        let arity = Operator::ValueInputCount(Node::op(node));
        let mut type_ = NodeProperties::GetType(Node::InputAt(node, 0));
        for i in 1..arity {
            type_ =
                Type::Union(type_, NodeProperties::GetType(Node::InputAt(node, i)), TFGraph::zone(Self::graph(this)));
        }
        let node_type = NodeProperties::GetType(node);
        if !Type::Is(&raw const node_type, type_) {
            type_ = Type::Intersect(node_type, type_, TFGraph::zone(Self::graph(this)));
            NodeProperties::SetType(node, type_);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceReferenceEqual(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::GetValueInput(node, 0);
        let rhs = NodeProperties::GetValueInput(node, 1);
        let lhs_type = NodeProperties::GetType(lhs);
        let rhs_type = NodeProperties::GetType(rhs);
        if !Type::Maybe(&raw const lhs_type, rhs_type) {
            let replacement = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
            // Make sure we do not widen the type.
            if Type::Is(&NodeProperties::GetType(replacement), NodeProperties::GetType(node)) {
                return AdvancedReducer::Replace(JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr());
            }
        }
        if Type::Is(&raw const rhs_type, Type::Boolean())
            && rhs_type.IsHeapConstant()
            && Type::Is(&raw const lhs_type, Type::Boolean())
        {
            let mut maybe_result = ObjectRef::TryGetBooleanValue(
                &HeapConstantType::Ref(Type::AsHeapConstant(&raw const rhs_type)).base,
                Self::broker(this),
            );
            if maybe_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
                if *__Cr_optional_15d95::<bool>::__Cr_value_f7c19(&raw mut maybe_result) {
                    return AdvancedReducer::Replace(Node::InputAt(node, 0));
                } else {
                    Node::TrimInputCount(node, 1);
                    NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)));
                    return Reducer::Changed(node);
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn NumberComparisonFor(this: *mut Self, op: *const Operator) -> *const Operator {
        match Operator::opcode(op) as IrOpcode_Value {
            IrOpcode::kStringEqual | IrOpcode::kStringOrOddballStrictEqual => {
                return SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this));
            }
            IrOpcode::kStringLessThan => return SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this)),
            IrOpcode::kStringLessThanOrEqual => {
                return SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn TryReduceStringComparisonOfStringFromSingleCharCodeToConstant(
        this: *mut Self,
        comparison: *mut Node,
        string: StringRef,
        inverted: bool,
    ) -> Reduction {
        match Node::opcode(comparison) {
            IrOpcode::kStringEqual | IrOpcode::kStringOrOddballStrictEqual => {
                if StringRef::length(&raw const string) != 1 {
                    // String.fromCharCode(x) always has length 1.
                    return AdvancedReducer::Replace(
                        JSGraph::BooleanConstant(Self::jsgraph(this), false).to_Node_ptr(),
                    );
                }
            }
            IrOpcode::kStringLessThan | IrOpcode::kStringLessThanOrEqual => {
                if StringRef::length(&raw const string) == 0 {
                    // String.fromCharCode(x) <= "" is always false,
                    // "" < String.fromCharCode(x) is always true.
                    return AdvancedReducer::Replace(
                        JSGraph::BooleanConstant(Self::jsgraph(this), inverted).to_Node_ptr(),
                    );
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        Reducer::NoChange()
    }

    /// Try to reduces a string comparison of the form
    /// String.fromCharCode(x) {comparison} {constant} if inverted is false,
    /// and {constant} {comparison} String.fromCharCode(x) if inverted is true.
    pub unsafe fn TryReduceStringComparisonOfStringFromSingleCharCode(
        this: *mut Self,
        comparison: *mut Node,
        from_char_code: *mut Node,
        constant_type: Type,
        inverted: bool,
    ) -> Reduction {
        if !constant_type.IsHeapConstant() {
            return Reducer::NoChange();
        }
        let constant = HeapConstantType::Ref(Type::AsHeapConstant(&raw const constant_type)).base;
        if !ObjectRef::IsString(&raw const constant) {
            return Reducer::NoChange();
        }
        let string = ObjectRef::AsString(&raw const constant);
        // Check if comparison can be resolved statically.
        let red =
            Self::TryReduceStringComparisonOfStringFromSingleCharCodeToConstant(this, comparison, string, inverted);
        if red.Changed() {
            return red;
        }
        let mut comparison_op = Self::NumberComparisonFor(this, Node::op(comparison));
        let mut from_char_code_repl = NodeProperties::GetValueInput(from_char_code, 0);
        let from_char_code_repl_type = NodeProperties::GetType(from_char_code_repl);
        if !Type::Is(&raw const from_char_code_repl_type, (*(*this).type_cache_).kUint16) {
            // Convert to signed int32 to satisfy type of {NumberBitwiseAnd}.
            from_char_code_repl = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberToInt32(Self::simplified(this)),
                from_char_code_repl,
            );
            from_char_code_repl = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                from_char_code_repl,
                JSGraph::ConstantNoHole(Self::jsgraph(this), u16::MAX as f64),
            );
        }
        if !StringRef::GetFirstChar(&raw const string, Self::broker(this))
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
        {
            return Reducer::NoChange();
        }
        let constant_repl = JSGraph::ConstantNoHole(
            Self::jsgraph(this),
            *__Cr_optional_15d95::<u16>::__Cr_value_35947(&mut StringRef::GetFirstChar(
                &raw const string,
                Self::broker(this),
            )) as f64,
        );
        let number_comparison: *mut Node = if inverted {
            // "x..." <= String.fromCharCode(z) is true if x < z.
            if StringRef::length(&raw const string) > 1 && Node::opcode(comparison) == IrOpcode::kStringLessThanOrEqual
            {
                comparison_op = SimplifiedOperatorBuilder::NumberLessThan(Self::simplified(this));
            }
            TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), comparison_op, constant_repl, from_char_code_repl)
        } else {
            // String.fromCharCode(z) < "x..." is true if z <= x.
            if StringRef::length(&raw const string) > 1 && Node::opcode(comparison) == IrOpcode::kStringLessThan {
                comparison_op = SimplifiedOperatorBuilder::NumberLessThanOrEqual(Self::simplified(this));
            }
            TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), comparison_op, from_char_code_repl, constant_repl)
        };
        AdvancedReducer::ReplaceWithValue(
            this as *mut AdvancedReducer,
            comparison,
            number_comparison,
            std::ptr::null_mut::<Node>(),
            std::ptr::null_mut::<Node>(),
        );
        AdvancedReducer::Replace(number_comparison)
    }

    pub unsafe fn ReduceStringComparison(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::GetValueInput(node, 0);
        let rhs = NodeProperties::GetValueInput(node, 1);
        let lhs_type = NodeProperties::GetType(lhs);
        let rhs_type = NodeProperties::GetType(rhs);
        if Node::opcode(lhs) == IrOpcode::kStringFromSingleCharCode {
            if Node::opcode(rhs) == IrOpcode::kStringFromSingleCharCode {
                let mut left = NodeProperties::GetValueInput(lhs, 0);
                let mut right = NodeProperties::GetValueInput(rhs, 0);
                let left_type = NodeProperties::GetType(left);
                let right_type = NodeProperties::GetType(right);
                if !Type::Is(&raw const left_type, (*(*this).type_cache_).kUint16) {
                    // Convert to signed int32 to satisfy type of {NumberBitwiseAnd}.
                    left = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberToInt32(Self::simplified(this)),
                        left,
                    );
                    left = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                        left,
                        JSGraph::ConstantNoHole(Self::jsgraph(this), u16::MAX as f64),
                    );
                }
                if !Type::Is(&raw const right_type, (*(*this).type_cache_).kUint16) {
                    // Convert to signed int32 to satisfy type of {NumberBitwiseAnd}.
                    right = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberToInt32(Self::simplified(this)),
                        right,
                    );
                    right = TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::NumberBitwiseAnd(Self::simplified(this)),
                        right,
                        JSGraph::ConstantNoHole(Self::jsgraph(this), u16::MAX as f64),
                    );
                }
                let equal = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    Self::NumberComparisonFor(this, Node::op(node)),
                    left,
                    right,
                );
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    equal,
                    std::ptr::null_mut::<Node>(),
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(equal);
            } else {
                return Self::TryReduceStringComparisonOfStringFromSingleCharCode(this, node, lhs, rhs_type, false);
            }
        } else if Node::opcode(rhs) == IrOpcode::kStringFromSingleCharCode {
            return Self::TryReduceStringComparisonOfStringFromSingleCharCode(this, node, rhs, lhs_type, true);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceStringLength(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        match Node::opcode(input) {
            IrOpcode::kHeapConstant => {
                // Constant-fold the String::length of the {input}.
                let m = HeapObjectMatcher::new(input);
                if ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base) {
                    let length = StringRef::length(&ObjectRef::AsString(
                        &HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base,
                    ));
                    let value = JSGraph::ConstantNoHole(Self::jsgraph(this), length as f64);
                    return AdvancedReducer::Replace(value);
                }
            }
            IrOpcode::kStringConcat | IrOpcode::kNewConsString => {
                // The first value input to the {input} is the resulting length.
                return AdvancedReducer::Replace(Node::InputAt(input, 0));
            }
            IrOpcode::kStringFromSingleCharCode => {
                // Note that this isn't valid for StringFromCodePointAt, since it the
                // string it returns can be 1 or 2 characters long.
                return AdvancedReducer::Replace(JSGraph::ConstantNoHole(Self::jsgraph(this), 1.0));
            }
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceSameValue(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::GetValueInput(node, 0);
        let rhs = NodeProperties::GetValueInput(node, 1);
        let lhs_type = NodeProperties::GetType(lhs);
        let rhs_type = NodeProperties::GetType(rhs);
        if ResolveSameValueRenames(lhs) == ResolveSameValueRenames(rhs) {
            if NodeProperties::GetType(node).IsNone() {
                return Reducer::NoChange();
            }
            // SameValue(x,x) => #true
            return AdvancedReducer::Replace(JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr());
        } else if Type::Is(&raw const lhs_type, Type::Unique()) && Type::Is(&raw const rhs_type, Type::Unique()) {
            // SameValue(x:unique,y:unique) => ReferenceEqual(x,y)
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const lhs_type, Type::String_()) && Type::Is(&raw const rhs_type, Type::String_()) {
            // SameValue(x:string,y:string) => StringEqual(x,y)
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::StringEqual(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const lhs_type, Type::MinusZero()) {
            // SameValue(x:minus-zero,y) => ObjectIsMinusZero(y)
            Node::RemoveInput(node, 0);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ObjectIsMinusZero(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const rhs_type, Type::MinusZero()) {
            // SameValue(x,y:minus-zero) => ObjectIsMinusZero(x)
            Node::RemoveInput(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ObjectIsMinusZero(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const lhs_type, Type::NaN()) {
            // SameValue(x:nan,y) => ObjectIsNaN(y)
            Node::RemoveInput(node, 0);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ObjectIsNaN(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const rhs_type, Type::NaN()) {
            // SameValue(x,y:nan) => ObjectIsNaN(x)
            Node::RemoveInput(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::ObjectIsNaN(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const lhs_type, Type::PlainNumber())
            && Type::Is(&raw const rhs_type, Type::PlainNumber())
        {
            // SameValue(x:plain-number,y:plain-number) => NumberEqual(x,y)
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)));
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceSelect(this: *mut Self, node: *mut Node) -> Reduction {
        let condition = NodeProperties::GetValueInput(node, 0);
        let condition_type = NodeProperties::GetType(condition);
        let vtrue = NodeProperties::GetValueInput(node, 1);
        let vtrue_type = NodeProperties::GetType(vtrue);
        let vfalse = NodeProperties::GetValueInput(node, 2);
        let vfalse_type = NodeProperties::GetType(vfalse);
        if Type::Is(&raw const condition_type, (*this).true_type_) {
            // Select(condition:true, vtrue, vfalse) => vtrue
            return AdvancedReducer::Replace(vtrue);
        }
        if Type::Is(&raw const condition_type, (*this).false_type_) {
            // Select(condition:false, vtrue, vfalse) => vfalse
            return AdvancedReducer::Replace(vfalse);
        }
        if Type::Is(&raw const vtrue_type, (*this).true_type_) && Type::Is(&raw const vfalse_type, (*this).false_type_)
        {
            // Select(condition, vtrue:true, vfalse:false) => condition
            return AdvancedReducer::Replace(condition);
        }
        if Type::Is(&raw const vtrue_type, (*this).false_type_) && Type::Is(&raw const vfalse_type, (*this).true_type_)
        {
            // Select(condition, vtrue:false, vfalse:true) => BooleanNot(condition)
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)));
            return Reducer::Changed(node);
        }
        // Try to narrow the type of the Select {node}, which might be more precise
        // now after lowering based on types.
        let mut type_ = Type::Union(vtrue_type, vfalse_type, TFGraph::zone(Self::graph(this)));
        let node_type = NodeProperties::GetType(node);
        if !Type::Is(&raw const node_type, type_) {
            type_ = Type::Intersect(node_type, type_, TFGraph::zone(Self::graph(this)));
            NodeProperties::SetType(node, type_);
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceSpeculativeToNumber(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::Number()) {
            // SpeculativeToNumber(x:number) => x
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(input);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceTypeOf(this: *mut Self, node: *mut Node) -> Reduction {
        let input = Node::InputAt(node, 0);
        let type_ = NodeProperties::GetType(input);
        if Type::Is(&raw const type_, Type::Boolean()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::boolean_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::Number()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::number_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::String_()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::string_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::BigInt()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::bigint_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::Symbol()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::symbol_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::OtherUndetectableOrUndefined()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::undefined_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::NonCallableOrNull()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::object_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        } else if Type::Is(&raw const type_, Type::Function()) {
            return AdvancedReducer::Replace(JSGraph::ConstantNoHole_ObjectRef(
                Self::jsgraph(this),
                JSHeapBroker::function_string(Self::broker(this)).base.base.base.base,
                Self::broker(this),
            ));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceTypedArrayLength(this: *mut Self, node: *mut Node) -> Reduction {
        let input = NodeProperties::GetValueInput(node, 0);
        // Constant-fold the length of the {input} if possible.
        let m = HeapObjectMatcher::new(input);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
            && ObjectRef::IsJSTypedArray(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
        {
            let typed_array = ObjectRef::AsJSTypedArray(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
            let byte_length = JSTypedArrayRef::byte_length(&raw const typed_array);
            let elements_kind = JSTypedArrayRef::elements_kind(&raw const typed_array, Self::broker(this));
            if !IsRabGsabTypedArrayElementsKind(elements_kind) {
                let value = JSGraph::ConstantNoHole(
                    Self::jsgraph(this),
                    byte_length.wrapping_shr(ElementsKindToShiftSize(elements_kind) as u32) as f64,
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
        Reducer::NoChange()
    }

    pub unsafe fn ReduceToBoolean(this: *mut Self, node: *mut Node) -> Reduction {
        let input = Node::InputAt(node, 0);
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::Boolean()) {
            // ToBoolean(x:boolean) => x
            return AdvancedReducer::Replace(input);
        } else if Type::Is(&raw const input_type, Type::OrderedNumber()) {
            // SToBoolean(x:ordered-number) => BooleanNot(NumberEqual(x,#0))
            Node::ReplaceInput(
                node,
                0,
                TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<internal_Union_e13b5<Smi, HeapNumber>>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::NumberEqual(Self::simplified(this)),
                    input,
                    JSGraph::ZeroConstant(Self::jsgraph(this)),
                ),
            );
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const input_type, Type::Number()) {
            // ToBoolean(x:number) => NumberToBoolean(x)
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::NumberToBoolean(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const input_type, Type::DetectableReceiverOrNull()) {
            // ToBoolean(x:detectable receiver \/ null)
            //   => BooleanNot(ReferenceEqual(x,#null))
            Node::ReplaceInput(
                node,
                0,
                TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Null>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    input,
                    JSGraph::NullConstant(Self::jsgraph(this)),
                ),
            );
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const input_type, Type::ReceiverOrNullOrUndefined()) {
            // ToBoolean(x:receiver \/ null \/ undefined)
            //   => BooleanNot(ObjectIsUndetectable(x))
            Node::ReplaceInput(
                node,
                0,
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ObjectIsUndetectable(Self::simplified(this)),
                    input,
                ),
            );
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)));
            return Reducer::Changed(node);
        } else if Type::Is(&raw const input_type, Type::String_()) {
            // ToBoolean(x:string) => BooleanNot(ReferenceEqual(x,""))
            Node::ReplaceInput(
                node,
                0,
                TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<String_>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    input,
                    JSGraph::EmptyStringConstant(Self::jsgraph(this)),
                ),
            );
            Node::TrimInputCount(node, 1);
            NodeProperties::ChangeOp(node, SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)));
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }
}

pub unsafe fn BothAre(t1: Type, t2: Type, t3: Type) -> bool {
    Type::Is(&raw const t1, t3) && Type::Is(&raw const t2, t3)
}

pub unsafe fn NeitherCanBe(t1: Type, t2: Type, t3: Type) -> bool {
    !Type::Maybe(&raw const t1, t3) && !Type::Maybe(&raw const t2, t3)
}

pub unsafe fn NumberOpFromSpeculativeNumberOp(
    simplified: *mut SimplifiedOperatorBuilder,
    op: *const Operator,
) -> *const Operator {
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kSpeculativeNumberEqual => return SimplifiedOperatorBuilder::NumberEqual(simplified),
        IrOpcode::kSpeculativeNumberLessThan => return SimplifiedOperatorBuilder::NumberLessThan(simplified),
        IrOpcode::kSpeculativeNumberLessThanOrEqual => {
            return SimplifiedOperatorBuilder::NumberLessThanOrEqual(simplified);
        }
        IrOpcode::kSpeculativeNumberAdd => {
            // Handled by ReduceSpeculativeNumberAdd.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        IrOpcode::kSpeculativeNumberSubtract => return SimplifiedOperatorBuilder::NumberSubtract(simplified),
        IrOpcode::kSpeculativeNumberMultiply => return SimplifiedOperatorBuilder::NumberMultiply(simplified),
        IrOpcode::kSpeculativeNumberPow => return SimplifiedOperatorBuilder::NumberPow(simplified),
        IrOpcode::kSpeculativeNumberDivide => return SimplifiedOperatorBuilder::NumberDivide(simplified),
        IrOpcode::kSpeculativeNumberModulus => return SimplifiedOperatorBuilder::NumberModulus(simplified),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl TypedOptimization {
    pub unsafe fn ReduceSpeculativeNumberAdd(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::GetValueInput(node, 0);
        let rhs = NodeProperties::GetValueInput(node, 1);
        let lhs_type = NodeProperties::GetType(lhs);
        let rhs_type = NodeProperties::GetType(rhs);
        let hint = NumberOperationHintOf(Node::op(node));
        if (hint == number_operation_hint::kNumber || hint == number_operation_hint::kNumberOrOddball)
            && BothAre(lhs_type, rhs_type, Type::PlainPrimitive())
            && NeitherCanBe(lhs_type, rhs_type, Type::StringOrReceiver())
        {
            // SpeculativeNumberAdd(x:-string, y:-string) =>
            //     NumberAdd(ToNumber(x), ToNumber(y))
            let toNum_lhs = Self::ConvertPlainPrimitiveToNumber(this, lhs);
            let toNum_rhs = Self::ConvertPlainPrimitiveToNumber(this, rhs);
            let value = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                SimplifiedOperatorBuilder::NumberAdd(Self::simplified(this)),
                toNum_lhs,
                toNum_rhs,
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
        Reducer::NoChange()
    }

    pub unsafe fn ReduceJSToNumberInput(this: *mut Self, input: *mut Node) -> Reduction {
        // Try constant-folding of JSToNumber with constant inputs.
        let input_type = NodeProperties::GetType(input);
        if Type::Is(&raw const input_type, Type::String_()) {
            let m = HeapObjectMatcher::new(input);
            if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base)
            {
                let mut input_value =
                    ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const m, Self::broker(this)).base);
                let mut number = StringRef::ToNumber(&raw mut input_value, Self::broker(this));
                if !number.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    return Reducer::NoChange();
                }
                return AdvancedReducer::Replace(JSGraph::ConstantNoHole(
                    Self::jsgraph(this),
                    *__Cr_optional_15d95::<f64>::__Cr_value_f7c19(&raw mut number),
                ));
            }
        }
        if input_type.IsHeapConstant() {
            let mut input_value = HeapConstantType::Ref(Type::AsHeapConstant(&raw const input_type));
            let mut value = 0.0f64;
            if Maybe::<f64>::v8_To_T_const_78c1d(
                &ObjectRef::OddballToNumber(&raw const input_value.base, Self::broker(this)),
                &raw mut value,
            ) {
                return AdvancedReducer::Replace(JSGraph::ConstantNoHole(Self::jsgraph(this), value));
            }
        }
        if Type::Is(&raw const input_type, Type::Number()) {
            // JSToNumber(x:number) => x
            return Reducer::Changed(input);
        }
        if Type::Is(&raw const input_type, Type::Undefined()) {
            // JSToNumber(undefined) => #NaN
            return AdvancedReducer::Replace(JSGraph::NaNConstant(Self::jsgraph(this)).to_Node_ptr());
        }
        if Type::Is(&raw const input_type, Type::Null()) {
            // JSToNumber(null) => #0
            return AdvancedReducer::Replace(JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr());
        }
        Reducer::NoChange()
    }

    pub unsafe fn ConvertPlainPrimitiveToNumber(this: *mut Self, node: *mut Node) -> *mut Node {
        // Avoid inserting too many eager ToNumber() operations.
        let reduction = Self::ReduceJSToNumberInput(this, node);
        if reduction.Changed() {
            return reduction.replacement();
        }
        if Type::Is(&NodeProperties::GetType(node), Type::Number()) {
            return node;
        }
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::PlainPrimitiveToNumber(Self::simplified(this)),
            node,
        )
    }

    pub unsafe fn ReduceSpeculativeNumberBinop(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::GetValueInput(node, 0);
        let rhs = NodeProperties::GetValueInput(node, 1);
        let lhs_type = NodeProperties::GetType(lhs);
        let rhs_type = NodeProperties::GetType(rhs);
        let hint = NumberOperationHintOf(Node::op(node));
        if (hint == number_operation_hint::kNumber || hint == number_operation_hint::kNumberOrOddball)
            && BothAre(lhs_type, rhs_type, Type::NumberOrOddball())
        {
            // We intentionally do this only in the Number and NumberOrOddball hint case
            // because simplified lowering of these speculative ops may do some clever
            // reductions in the other cases.
            let toNum_lhs = Self::ConvertPlainPrimitiveToNumber(this, lhs);
            let toNum_rhs = Self::ConvertPlainPrimitiveToNumber(this, rhs);
            let value = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                NumberOpFromSpeculativeNumberOp(Self::simplified(this), Node::op(node)),
                toNum_lhs,
                toNum_rhs,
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
        Reducer::NoChange()
    }

    pub unsafe fn ReduceSpeculativeNumberComparison(this: *mut Self, node: *mut Node) -> Reduction {
        let lhs = NodeProperties::GetValueInput(node, 0);
        let rhs = NodeProperties::GetValueInput(node, 1);
        let lhs_type = NodeProperties::GetType(lhs);
        let rhs_type = NodeProperties::GetType(rhs);
        if BothAre(lhs_type, rhs_type, Type::Signed32()) || BothAre(lhs_type, rhs_type, Type::Unsigned32()) {
            let value = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                NumberOpFromSpeculativeNumberOp(Self::simplified(this), Node::op(node)),
                lhs,
                rhs,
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
        Reducer::NoChange()
    }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(JSGraph::isolate(Self::jsgraph(this))) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimization {
    pub base: AdvancedReducer,
    pub dependencies_: *mut CompilationDependencies,
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub true_type_: Type,
    pub false_type_: Type,
    pub type_cache_: *const TypeCache,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedOptimization_vtable {
    pub destroy: unsafe fn(*mut TypedOptimization),
    pub delete: unsafe fn(*mut TypedOptimization),
    pub reducer_name: unsafe fn(*const TypedOptimization) -> *const i8,
    pub Finalize: unsafe fn(*mut TypedOptimization),
    pub Reduce: unsafe fn(*mut TypedOptimization, *mut Node) -> Reduction,
}

impl rt::Destroy for TypedOptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedOptimization) { TypedOptimization::dtor(this) }
}

pub static TypedOptimization_VTABLE: rt::Const<(rt::VTable<TypedOptimization_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TypedOptimization_vtable {
            destroy: TypedOptimization::dtor,
            delete: |p0| unsafe {
                TypedOptimization::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: TypedOptimization::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: TypedOptimization::Reduce,
        },
    },));

impl TypedOptimization {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"TypedOptimization".as_ptr() }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies { (*this).dependencies_ }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }
}
