// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-operator-reducer.cc, src/compiler/simplified-operator-reducer.h

use std::ptr;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::base::macros::bit_cast;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Decision, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    Float64Matcher, HeapObjectBinopMatcher, HeapObjectMatcher, Int32BinopMatcher, Int32Matcher, Int64Matcher,
    NodeMatcher, NumberMatcher, Uint32Matcher, ValueMatcher,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, check_parameters_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::factory::Factory;
use crate::src::numbers::conversions::{
    double_to_int32, double_to_uint32, fast_ui2_d, is_int32_double, is_minus_zero, is_smi_double,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::operator_properties::OperatorProperties};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOperatorReducer {
    pub base: AdvancedReducer,
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub branch_semantics: BranchSemantics,
}

rt::derives!(SimplifiedOperatorReducer, base: AdvancedReducer);

impl SimplifiedOperatorReducer {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"SimplifiedOperatorReducer".p() }

    #[inline]
    pub unsafe fn replace_uint32(&self, value: u32) -> Reduction { self.replace_int32(bit_cast::<i32, _>(value.p())) }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }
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
    unsafe fn destroy(this: *mut SimplifiedOperatorReducer) { SimplifiedOperatorReducer::destroy(&*this) }
}

pub static SIMPLIFIED_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<SimplifiedOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SimplifiedOperatorReducerVtable {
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

pub unsafe fn decide_object_is_smi(input: Ptr<Node>) -> Decision {
    let m = NumberMatcher::new(input);
    if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
        return if is_smi_double(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m)) {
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
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        branch_semantics: BranchSemantics,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(SIMPLIFIED_OPERATOR_REDUCER_VTABLE));
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().branch_semantics = branch_semantics;
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::BooleanNot => {
                let m = HeapObjectMatcher::new(node.input_at(0));
                if m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().true_value()))) {
                    return self.replace_boolean(false);
                }
                if m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().false_value()))) {
                    return self.replace_boolean(true);
                }
                if m.is_boolean_not() {
                    return AdvancedReducer::replace(m.input_at(0));
                }
            }
            IrOpcodeValue::ChangeBitToTagged => {
                let m = Int32Matcher::new(node.input_at(0));
                if m.is(Ptr::to(&mut 0)) {
                    return AdvancedReducer::replace(self.jsgraph().false_constant().to_node_ptr());
                }
                if m.is(Ptr::to(&mut 1)) {
                    return AdvancedReducer::replace(self.jsgraph().true_constant().to_node_ptr());
                }
                if m.base.base.is_change_tagged_to_bit() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedToBit => {
                let m = HeapObjectMatcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    let maybe_result = m.ref_(self.broker()).try_get_boolean_value(self.broker());
                    if maybe_result.has_value() {
                        return self.replace_int32(*maybe_result.deref_mut() as i32);
                    }
                }
                if m.is_change_bit_to_tagged() {
                    return AdvancedReducer::replace(m.input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64ToTagged => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_number_float64(*m.resolved_value());
                }
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedToTagged => {
                // TODO(385155404): Handle some constants here.
            }
            IrOpcodeValue::ChangeInt31ToTaggedSigned | IrOpcodeValue::ChangeInt32ToTagged => {
                let m = Int32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    return self.replace_number_i32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m),
                    );
                }
                if m.base.base.is_change_tagged_signed_to_int32() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedToFloat64 | IrOpcodeValue::TruncateTaggedToFloat64 => {
                let m = NumberMatcher::new(node.input_at(0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
                    return self.replace_float64(
                        *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m),
                    );
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return AdvancedReducer::replace(m.base.base.node().input_at(0));
                }
                if m.base.base.is_change_int31_to_tagged_signed() || m.base.base.is_change_int32_to_tagged() {
                    return self.change(node, self.machine().change_int32_to_float64(), m.base.base.input_at(0));
                }
                if m.base.base.is_change_uint32_to_tagged() {
                    return self.change(node, self.machine().change_uint32_to_float64(), m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedSignedToInt32 | IrOpcodeValue::ChangeTaggedToInt32 => {
                let m = NumberMatcher::new(node.input_at(0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
                    return self
                        .replace_int32(double_to_int32(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m),
                        ));
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return self.change(node, self.machine().change_float64_to_int32(), m.base.base.input_at(0));
                }
                if m.base.base.is_change_int31_to_tagged_signed() || m.base.base.is_change_int32_to_tagged() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeTaggedToUint32 => {
                let m = NumberMatcher::new(node.input_at(0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
                    return self.replace_uint32(double_to_uint32(*ValueMatcher::<
                        f64,
                        { IrOpcodeValue::NumberConstant as u32 },
                    >::resolved_value(&m)));
                }
                // TODO(385155404): Consider handling change_float64_or_undefined_to_tagged
                // here.
                if m.base.base.is_change_float64_to_tagged() || m.base.base.is_change_float64_to_tagged_pointer() {
                    return self.change(node, self.machine().change_float64_to_uint32(), m.base.base.input_at(0));
                }
                if m.base.base.is_change_uint32_to_tagged() {
                    return AdvancedReducer::replace(m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::ChangeUint32ToTagged => {
                let m = Uint32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    return self
                        .replace_number(fast_ui2_d(
                            *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m),
                        ));
                }
            }
            IrOpcodeValue::TruncateNumberOrOddballToWord32 => {
                let m = NumberMatcher::new(node.input_at(0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
                    return self
                        .replace_int32(double_to_int32(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m),
                        ));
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
                    return self.change(node, self.machine().truncate_float64_to_word32(), m.base.base.input_at(0));
                }
            }
            IrOpcodeValue::CheckedFloat64ToInt32 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() && is_int32_double(m.scalar_value()) {
                    let value = self.jsgraph().int32_constant(rt::f64_to_i32(m.scalar_value()));
                    self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::CheckedInt32ToUint64 => {
                let m = Int32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2()
                    && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m) >= 0
                {
                    let value = self.jsgraph().uint64_constant(*ValueMatcher::<
                        i32,
                        { IrOpcodeValue::Int32Constant as u32 },
                    >::resolved_value_2(&m) as usize);
                    self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::CheckedInt64ToUint64 => {
                let m = Int64Matcher::new(node.input_at(0));
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m)
                    && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) >= 0
                {
                    let value = self.jsgraph().uint64_constant(*ValueMatcher::<
                        isize,
                        { IrOpcodeValue::Int64Constant as u32 },
                    >::resolved_value(&m) as usize);
                    self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::CheckedFloat64ToUint64 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() && is_uint64_double(m.scalar_value()) {
                    let value = self.jsgraph().uint64_constant(rt::f64_to_usize(m.scalar_value()));
                    self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::CheckedTaggedToUint64 => {
                let m = NumberMatcher::new(node.input_at(0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m)
                    && is_uint64_double(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                        &m,
                    ))
                {
                    let value =
                        self.jsgraph().uint64_constant(rt::f64_to_usize(*ValueMatcher::<
                            f64,
                            { IrOpcodeValue::NumberConstant as u32 },
                        >::resolved_value(&m)));
                    self.replace_with_value(node, value, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(value);
                }
            }
            IrOpcodeValue::CheckIf => {
                let m = HeapObjectMatcher::new(node.input_at(0));
                if m.is(Ptr::to(&mut Handle_2::<HeapObject>::from_handle(self.factory().true_value()))) {
                    let effect = NodeProperties::get_effect_input(node, 0);
                    return AdvancedReducer::replace(effect);
                }
            }
            IrOpcodeValue::CheckedTaggedSignedToInt32 => {
                if matches!(node.input_at(0).opcode(), IrOpcodeValue::ConvertTaggedHoleToUndefined) {
                    node.replace_input(0, node.input_at(0).input_at(0));
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::ChangeTaggedToTaggedPointer => {
                let input = node.input_at(0);
                if matches!(decide_object_is_smi(input), Decision::False) {
                    return AdvancedReducer::replace(input);
                }
            }
            IrOpcodeValue::CheckedTaggedToTaggedPointer => {
                let input = node.input_at(0);
                match decide_object_is_smi(input) {
                    Decision::False => {
                        self.replace_with_value(node, input, Ptr::null(), Ptr::null());
                        return AdvancedReducer::replace(input);
                    }
                    Decision::True => {
                        let effect = NodeProperties::get_effect_input(node, 0);
                        let control = NodeProperties::get_control_input(node, 0);
                        let deopt = self.jsgraph().graph().new_node_with_3_nodes(
                            self.simplified()
                                .check_if(DeoptimizeReason::Smi, check_parameters_of(node.op()).feedback()),
                            self.jsgraph().int32_constant(0),
                            effect,
                            control,
                        );
                        let unreachable = self.jsgraph().graph().new_node_with_2_nodes(
                            self.jsgraph().common().unreachable(),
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
                let input = node.input_at(0);
                if matches!(decide_object_is_smi(input), Decision::False) {
                    self.replace_with_value(node, input, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(input);
                }
                let m = NodeMatcher::new(input);
                if m.is_check_heap_object() {
                    self.replace_with_value(node, input, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(input);
                }
            }
            IrOpcodeValue::CheckSmi => {
                let input = node.input_at(0);
                if matches!(decide_object_is_smi(input), Decision::True) {
                    self.replace_with_value(node, input, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(input);
                }
                let m = NodeMatcher::new(input);
                if m.is_check_smi() {
                    self.replace_with_value(node, input, Ptr::null(), Ptr::null());
                    return AdvancedReducer::replace(input);
                }
            }
            IrOpcodeValue::ObjectIsSmi => {
                let input = node.input_at(0);
                match decide_object_is_smi(input) {
                    Decision::True => return self.replace_boolean(true),
                    Decision::False => return self.replace_boolean(false),
                    Decision::Unknown => {}
                }
            }
            IrOpcodeValue::NumberAbs => {
                let m = NumberMatcher::new(node.input_at(0));
                if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
                    return self
                        .replace_number(rt::math::fabs(
                            *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m),
                        ));
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                rt::local!(m = HeapObjectBinopMatcher::construct(node));
                if m.left().node() == m.right().node() {
                    return self.replace_boolean(true);
                }
            }
            IrOpcodeValue::CheckedInt32Add => {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.right().base.has_resolved_value_2() {
                    let checked_int32_add = m.left().base.base.node();
                    if matches!(checked_int32_add.opcode(), IrOpcodeValue::CheckedInt32Add) {
                        rt::local!(n = Int32BinopMatcher::construct(checked_int32_add));
                        if n.right().base.has_resolved_value_2()
                            && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*n.right(),
                            ) >= 0)
                                == (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    &*m.right(),
                                ) >= 0)
                        {
                            let mut val: i32 = 0;
                            let overflow = signed_add_overflow32(
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    &*n.right(),
                                ),
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    &*m.right(),
                                ),
                                val.p(),
                            );
                            if !overflow {
                                let mut has_no_other_uses = true;
                                let range = checked_int32_add.use_edges();
                                let begin = range.begin();
                                let end = range.end();
                                while begin.ne(end) {
                                    let edge = begin.deref();
                                    if !edge.from().is_dead() && edge.from() != node {
                                        has_no_other_uses = false;
                                        break;
                                    }
                                    begin.inc();
                                }
                                if has_no_other_uses {
                                    node.replace_input(0, n.left().base.base.node());
                                    node.replace_input(1, self.jsgraph().int32_constant(val));
                                    self.relax_effects_and_controls(checked_int32_add);
                                    checked_int32_add.kill();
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

    pub unsafe fn change(&self, node: Ptr<Node>, op: Ptr<Operator>, a: Ptr<Node>) -> Reduction {
        rt::dcheck!(node.input_count() == OperatorProperties::get_total_input_count(op));
        rt::dcheck!(1 <= node.input_count());
        node.replace_input(0, a);
        NodeProperties::change_op(node, op);
        Reducer::changed(node)
    }

    pub unsafe fn replace_boolean(&self, value: bool) -> Reduction {
        if matches!(self.branch_semantics, BranchSemantics::JS) {
            AdvancedReducer::replace(self.jsgraph().boolean_constant(value).to_node_ptr())
        } else {
            self.replace_int32(value as i32)
        }
    }

    pub unsafe fn replace_float64(&self, value: f64) -> Reduction {
        AdvancedReducer::replace(self.jsgraph().float64_constant(value))
    }

    pub unsafe fn replace_float64_float64(&self, value: Float64) -> Reduction {
        AdvancedReducer::replace(self.jsgraph().float64_constant_float64(value))
    }

    pub unsafe fn replace_int32(&self, value: i32) -> Reduction {
        AdvancedReducer::replace(self.jsgraph().int32_constant(value))
    }

    pub unsafe fn replace_number(&self, value: f64) -> Reduction {
        AdvancedReducer::replace(self.jsgraph().constant_no_hole(value))
    }

    pub unsafe fn replace_number_float64(&self, value: Float64) -> Reduction {
        AdvancedReducer::replace(self.jsgraph().constant_no_hole_float64(value))
    }

    pub unsafe fn replace_number_i32(&self, value: i32) -> Reduction {
        AdvancedReducer::replace(self.jsgraph().constant_no_hole(value as f64))
    }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.jsgraph().isolate().factory() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.jsgraph().machine() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}
