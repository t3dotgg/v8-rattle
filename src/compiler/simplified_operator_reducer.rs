// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-operator-reducer.cc, src/compiler/simplified-operator-reducer.h

use crate::lib::optional::optional;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Decision, Reducer, Reduction};
use crate::src::compiler::heap_refs::ObjectRef;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::{Node, UseEdgesIterator};
use crate::src::compiler::node_matchers::{
    BinopMatcher, BinopMatcherInt32Matcher, BoxedFloatMatcher, FloatMatcher, HeapObjectMatcherImpl, IntMatcher,
    NodeMatcher, ValueMatcher, ValueMatcherHeapObject,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{CheckParameters, SimplifiedOperatorBuilder, check_parameters_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::{
    double_to_int32, double_to_uint32, fast_ui2_d, is_int32_double, is_minus_zero, is_smi_double,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::oddball::{False, True};
use crate::src::utils::boxed_float::Float64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducer {
    pub base: AdvancedReducer,
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub branch_semantics: BranchSemantics,
}

impl SimplifiedOperatorReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"SimplifiedOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn replace_uint32(this: *mut Self, value: u32) -> Reduction {
        Self::replace_int32(this, bit_cast::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducerVtable {
    pub destroy: unsafe fn(*mut SimplifiedOperatorReducer),
    pub delete: unsafe fn(*mut SimplifiedOperatorReducer),
    pub reducer_name: unsafe fn(*const SimplifiedOperatorReducer) -> *const i8,
    pub finalize: unsafe fn(*mut SimplifiedOperatorReducer),
    pub reduce: unsafe fn(*mut SimplifiedOperatorReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for SimplifiedOperatorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimplifiedOperatorReducer) { SimplifiedOperatorReducer::destroy(this) }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<SimplifiedOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SimplifiedOperatorReducerVtable {
            destroy: SimplifiedOperatorReducer::destroy,
            delete: |p0| unsafe {
                SimplifiedOperatorReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: SimplifiedOperatorReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: SimplifiedOperatorReducer::reduce,
        },
    },));

pub unsafe fn decide_object_is_smi(input: *mut Node) -> Decision {
    let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(input);
    if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base) {
        return if is_smi_double(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
            &raw const m.base,
        )) {
            Decision::True
        } else {
            Decision::False
        };
    }
    if m.base.base.is_allocate() {
        return Decision::False;
    }
    if m.base.base.is_change_bit_to_tagged() {
        return Decision::False;
    }
    if m.base.base.is_change_float64_or_undefined_to_tagged() {
        return Decision::False;
    }
    if m.base.base.is_change_float64_to_tagged_pointer() {
        return Decision::False;
    }
    if m.base.base.is_change_tagged_to_tagged_pointer() {
        return Decision::False;
    }
    if m.base.base.is_change_int31_to_tagged_signed() {
        return Decision::True;
    }
    if m.base.base.is_change_tagged_to_tagged_signed() {
        return Decision::True;
    }
    if m.base.base.is_heap_constant() {
        return Decision::False;
    }
    Decision::Unknown
}

pub unsafe fn is_uint64_double(value: f64) -> bool {
    // It is a bit ugly to use the constant `0x1.0p64` here, but there are no nice
    // ways to express 2^64 in C++. UINT64_MAX + 1 would look good, but is
    // incorrect because of rounding.
    value >= 0.0 && value < 1.8446744073709552e19 && rt::math::floor(value) == value && !is_minus_zero(value)
}

impl SimplifiedOperatorReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        branch_semantics: BranchSemantics,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const SIMPLIFIED_OPERATOR_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).branch_semantics = branch_semantics;
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::BooleanNot => {
                let m = HeapObjectMatcherImpl::new(Node::input_at(node, 0));
                if HeapObjectMatcherImpl::is(
                    &raw const m,
                    &Handle::<HeapObject>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    )),
                ) {
                    return Self::replace_boolean(this, false);
                }
                if HeapObjectMatcherImpl::is(
                    &raw const m,
                    &Handle::<HeapObject>::from_handle::<False>(FactoryBase::<Factory>::false_value(
                        Self::factory(this) as *mut FactoryBase<Factory>,
                    )),
                ) {
                    return Self::replace_boolean(this, true);
                }
                if m.base.base.is_boolean_not() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeBitToTagged => {
                let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const m, &0) {
                    return AdvancedReducer::replace(JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr());
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const m, &1) {
                    return AdvancedReducer::replace(JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr());
                }
                if m.base.base.is_change_tagged_to_bit() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedToBit => {
                let m = HeapObjectMatcherImpl::new(Node::input_at(node, 0));
                if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
                    let mut maybe_result = ObjectRef::try_get_boolean_value(
                        &HeapObjectMatcherImpl::ref_(&raw const m, Self::broker(this)).base,
                        Self::broker(this),
                    );
                    if maybe_result.base.base.base.base.base.has_value() {
                        return Self::replace_int32(this, *optional::<bool>::deref_mut(&raw mut maybe_result) as i32);
                    }
                }
                if m.base.base.is_change_bit_to_tagged() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64ToTagged => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_number_float64(
                        this,
                        *ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::resolved_value(
                            &raw const m.base,
                        ),
                    );
                }
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedToTagged => {
                // TODO(385155404): Handle some constants here.
            }
            IrOpcodeValue::ChangeInt31ToTaggedSigned | IrOpcodeValue::ChangeInt32ToTagged => {
                let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    return Self::replace_number_i32(
                        this,
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        ),
                    );
                }
                if m.base.base.is_change_tagged_signed_to_int32() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedToFloat64 | IrOpcodeValue::TruncateTaggedToFloat64 => {
                let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base)
                {
                    return Self::replace_float64(
                        this,
                        *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                            &raw const m.base,
                        ),
                    );
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
                if m.base.base.is_change_int31_to_tagged_signed() || m.base.base.is_change_int32_to_tagged() {
                    return Self::change(
                        this,
                        node,
                        MachineOperatorBuilder::change_int32_to_float64(Self::machine(this)),
                        m.base.base.input_at(0),
                    );
                }
                if m.base.base.is_change_uint32_to_tagged() {
                    return Self::change(
                        this,
                        node,
                        MachineOperatorBuilder::change_uint32_to_float64(Self::machine(this)),
                        m.base.base.input_at(0),
                    );
                }
            }
            IrOpcodeValue::ChangeTaggedSignedToInt32 | IrOpcodeValue::ChangeTaggedToInt32 => {
                let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base)
                {
                    return Self::replace_int32(
                        this,
                        double_to_int32(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                                &raw const m.base,
                            ),
                        ),
                    );
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return Self::change(
                        this,
                        node,
                        MachineOperatorBuilder::change_float64_to_int32(Self::machine(this)),
                        m.base.base.input_at(0),
                    );
                }
                if m.base.base.is_change_int31_to_tagged_signed() || m.base.base.is_change_int32_to_tagged() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedToUint32 => {
                let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base)
                {
                    return Self::replace_uint32(
                        this,
                        double_to_uint32(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                                &raw const m.base,
                            ),
                        ),
                    );
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return Self::change(
                        this,
                        node,
                        MachineOperatorBuilder::change_float64_to_uint32(Self::machine(this)),
                        m.base.base.input_at(0),
                    );
                }
                if m.base.base.is_change_uint32_to_tagged() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeUint32ToTagged => {
                let m = IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    return Self::replace_number(
                        this,
                        fast_ui2_d(*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        )),
                    );
                }
            }
            IrOpcodeValue::TruncateNumberOrOddballToWord32 => {
                let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base)
                {
                    return Self::replace_int32(
                        this,
                        double_to_int32(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                                &raw const m.base,
                            ),
                        ),
                    );
                }
                if m.base.base.is_change_int31_to_tagged_signed()
                    || m.base.base.is_change_int32_to_tagged()
                    || m.base.base.is_change_uint32_to_tagged()
                {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return Self::change(
                        this,
                        node,
                        MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this)),
                        m.base.base.input_at(0),
                    );
                }
            }
            IrOpcodeValue::CheckedFloat64ToInt32 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) && is_int32_double(BoxedFloatMatcher::scalar_value(&raw const m))
                {
                    let value = MachineGraph::int32_constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        rt::f64_to_i32(BoxedFloatMatcher::scalar_value(&raw const m)),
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
            IrOpcodeValue::CheckedInt32ToUint64 => {
                let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2()
                    && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        &raw const m.base,
                    ) >= 0
                {
                    let value = MachineGraph::uint64_constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        ) as usize,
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
            IrOpcodeValue::CheckedInt64ToUint64 => {
                let m = IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base)
                    && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &raw const m.base,
                    ) >= 0
                {
                    let value = MachineGraph::uint64_constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            &raw const m.base,
                        ) as usize,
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
            IrOpcodeValue::CheckedFloat64ToUint64 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) && is_uint64_double(BoxedFloatMatcher::scalar_value(&raw const m))
                {
                    let value = MachineGraph::uint64_constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        rt::f64_to_usize(BoxedFloatMatcher::scalar_value(&raw const m)),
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
            IrOpcodeValue::CheckedTaggedToUint64 => {
                let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base)
                    && is_uint64_double(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                        &raw const m.base,
                    ))
                {
                    let value = MachineGraph::uint64_constant(
                        Self::jsgraph(this) as *mut MachineGraph,
                        rt::f64_to_usize(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                                &raw const m.base,
                            ),
                        ),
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
            IrOpcodeValue::CheckIf => {
                let m = HeapObjectMatcherImpl::new(Node::input_at(node, 0));
                if HeapObjectMatcherImpl::is(
                    &raw const m,
                    &Handle::<HeapObject>::from_handle::<True>(FactoryBase::<Factory>::true_value(
                        Self::factory(this) as *mut FactoryBase<Factory>
                    )),
                ) {
                    let effect = NodeProperties::get_effect_input(node, 0);
                    return AdvancedReducer::replace(effect);
                }
            }
            IrOpcodeValue::CheckedTaggedSignedToInt32 => {
                if matches!(Node::opcode(Node::input_at(node, 0)), IrOpcodeValue::ConvertTaggedHoleToUndefined) {
                    Node::replace_input(node, 0, Node::input_at(Node::input_at(node, 0), 0));
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::ChangeTaggedToTaggedPointer => {
                let input = Node::input_at(node, 0);
                if matches!(decide_object_is_smi(input), Decision::False) {
                    return AdvancedReducer::replace(input);
                }
            }
            IrOpcodeValue::CheckedTaggedToTaggedPointer => {
                let input = Node::input_at(node, 0);
                match decide_object_is_smi(input) {
                    Decision::False => {
                        AdvancedReducer::replace_with_value(
                            this as *mut AdvancedReducer,
                            node,
                            input,
                            std::ptr::null_mut::<Node>(),
                            std::ptr::null_mut::<Node>(),
                        );
                        return AdvancedReducer::replace(input);
                    }
                    Decision::True => {
                        let effect = NodeProperties::get_effect_input(node, 0);
                        let control = NodeProperties::get_control_input(node, 0);
                        let deopt = TFGraph::new_node_node_node_operator_3(
                            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                            SimplifiedOperatorBuilder::check_if(
                                Self::simplified(this),
                                DeoptimizeReason::Smi,
                                CheckParameters::feedback(check_parameters_of(Node::op(node))),
                            ),
                            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
                            effect,
                            control,
                        );
                        let unreachable = TFGraph::new_node_node_operator_node(
                            MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph),
                            CommonOperatorBuilder::unreachable(MachineGraph::common(
                                Self::jsgraph(this) as *const MachineGraph
                            )),
                            deopt,
                            control,
                        );
                        NodeProperties::replace_effect_input(node, unreachable, 0);
                        return Reducer::changed(node);
                    }
                    Decision::Unknown => {}
                }
            }
            IrOpcodeValue::CheckHeapObject => {
                let input = Node::input_at(node, 0);
                if matches!(decide_object_is_smi(input), Decision::False) {
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::replace(input);
                }
                let m = NodeMatcher::new(input);
                if m.is_check_heap_object() {
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::replace(input);
                }
            }
            IrOpcodeValue::CheckSmi => {
                let input = Node::input_at(node, 0);
                if matches!(decide_object_is_smi(input), Decision::True) {
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::replace(input);
                }
                let m = NodeMatcher::new(input);
                if m.is_check_smi() {
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        node,
                        input,
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    return AdvancedReducer::replace(input);
                }
            }
            IrOpcodeValue::ObjectIsSmi => {
                let input = Node::input_at(node, 0);
                match decide_object_is_smi(input) {
                    Decision::True => return Self::replace_boolean(this, true),
                    Decision::False => return Self::replace_boolean(this, false),
                    Decision::Unknown => {}
                }
            }
            IrOpcodeValue::NumberAbs => {
                let m = FloatMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&raw const m.base)
                {
                    return Self::replace_number(
                        this,
                        rt::math::fabs(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                            &raw const m.base,
                        )),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                rt::local!(
                    m = BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::construct(node)
                );
                if (*BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::left(m))
                    .base
                    .base
                    .node()
                    == (*BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::right(m))
                        .base
                        .base
                        .node()
                {
                    return Self::replace_boolean(this, true);
                }
            }
            IrOpcodeValue::CheckedInt32Add => {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
                    let checked_int32_add = (*BinopMatcherInt32Matcher::left(m)).base.base.node();
                    if matches!(Node::opcode(checked_int32_add), IrOpcodeValue::CheckedInt32Add) {
                        rt::local!(n = BinopMatcherInt32Matcher::construct(checked_int32_add));
                        if (*BinopMatcherInt32Matcher::right(n)).base.has_resolved_value_2()
                            && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::right(n)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ) >= 0)
                                == (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    BinopMatcherInt32Matcher::right(m)
                                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                ) >= 0)
                        {
                            let mut val: i32 = 0;
                            let overflow = signed_add_overflow32(
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    BinopMatcherInt32Matcher::right(n)
                                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                ),
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    BinopMatcherInt32Matcher::right(m)
                                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                ),
                                &raw mut val,
                            );
                            if !overflow {
                                let mut has_no_other_uses = true;
                                let range = Node::use_edges(checked_int32_add);
                                let mut begin = range.begin();
                                let end = range.end();
                                while begin.ne(end) {
                                    let edge = begin.deref();
                                    if !Node::is_dead(edge.from()) && edge.from() != node {
                                        has_no_other_uses = false;
                                        break;
                                    }
                                    UseEdgesIterator::inc(&raw mut begin);
                                }
                                if has_no_other_uses {
                                    Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(n)).base.base.node());
                                    Node::replace_input(
                                        node,
                                        1,
                                        MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, val),
                                    );
                                    AdvancedReducer::relax_effects_and_controls(
                                        this as *mut AdvancedReducer,
                                        checked_int32_add,
                                    );
                                    Node::kill(checked_int32_add);
                                    return Reducer::changed(node);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn change(this: *mut Self, node: *mut Node, op: *const Operator, a: *mut Node) -> Reduction {
        Node::replace_input(node, 0, a);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn replace_boolean(this: *mut Self, value: bool) -> Reduction {
        if matches!((*this).branch_semantics, BranchSemantics::JS) {
            AdvancedReducer::replace(JSGraph::boolean_constant(Self::jsgraph(this), value).to_node_ptr())
        } else {
            Self::replace_int32(this, value as i32)
        }
    }

    pub unsafe fn replace_float64(this: *mut Self, value: f64) -> Reduction {
        AdvancedReducer::replace(MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn replace_float64_float64(this: *mut Self, value: Float64) -> Reduction {
        AdvancedReducer::replace(MachineGraph::float64_constant_float64(
            Self::jsgraph(this) as *mut MachineGraph,
            value,
        ))
    }

    pub unsafe fn replace_int32(this: *mut Self, value: i32) -> Reduction {
        AdvancedReducer::replace(MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, value))
    }

    pub unsafe fn replace_number(this: *mut Self, value: f64) -> Reduction {
        AdvancedReducer::replace(JSGraph::constant_no_hole(Self::jsgraph(this), value))
    }

    pub unsafe fn replace_number_float64(this: *mut Self, value: Float64) -> Reduction {
        AdvancedReducer::replace(JSGraph::constant_no_hole_float64(Self::jsgraph(this), value))
    }

    pub unsafe fn replace_number_i32(this: *mut Self, value: i32) -> Reduction {
        AdvancedReducer::replace(JSGraph::constant_no_hole(Self::jsgraph(this), value as f64))
    }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { Isolate::factory(JSGraph::isolate(Self::jsgraph(this))) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}
