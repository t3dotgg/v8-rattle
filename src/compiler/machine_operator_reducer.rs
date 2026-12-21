// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-operator-reducer.cc, src/compiler/machine-operator-reducer.h

use std::ptr;
use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::lib::math::{isnan, isnormal_f64};
use crate::lib::optional::{
    NULLOPT, OptionalBitfieldCheck, OptionalMoveBaseNodeU32, OptionalMoveBaseNodeUsize, optional, optional_2,
    optional_3,
};
use crate::lib::utility::{make_pair, pair};
use crate::src::base::bits::{
    count_trailing_zeros, is_power_of_two_i32, is_power_of_two_usize, rotate_right32, signed_add_overflow32,
    signed_div32, signed_div64, signed_mod32, signed_mod64, signed_mul_overflow32, signed_sub_overflow32,
    unsigned_div32, unsigned_div64, unsigned_mod32, unsigned_mod64, which_power_of_two,
};
use crate::src::base::division_by_constant::{
    signed_division_by_constant_u32, signed_division_by_constant_usize, unsigned_division_by_constant_u32,
    unsigned_division_by_constant_usize,
};
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::{check_eq_3, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_log2_of};
use crate::src::common::globals::{BranchHint, MAX_INT, MAX_UINT32_STATIC};
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, branch_hint_of, deoptimize_parameters_of, negate_branch_hint,
    projection_index_of, trap_id_of,
};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    MachineOperatorBuilder, ShiftKind, load_representation_of, store_representation_of,
    unaligned_store_representation_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{
    Float32BinopMatcher, Float32Matcher, Float64BinopMatcher, Float64Matcher, Int32AddMatcher, Int32BinopMatcher,
    Int32Matcher, Int64AddMatcher, Int64BinopMatcher, Int64Matcher, IntMatcher, NodeMatcher, Uint32BinopMatcher,
    Uint32Matcher, Uint64BinopMatcher, ValueMatcher,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, op_parameter};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::overflowing_math;
use crate::src::copies::base::bits::{
    count_leading_zeros_u32, count_leading_zeros_usize, count_trailing_zeros_i32, count_trailing_zeros_isize,
    count_trailing_zeros_u32, is_power_of_two_u32, which_power_of_two_i32, which_power_of_two_isize,
    which_power_of_two_u32,
};
use crate::src::copies::base::overflowing_math::{
    add_with_wraparound, add_with_wraparound_isize, divide_f64, mul_with_wraparound_i32, mul_with_wraparound_isize,
    shl_with_wraparound_i32, shl_with_wraparound_isize, sub_with_wraparound_i32, sub_with_wraparound_isize,
};
use crate::src::copies::lib::math::copysign;
use crate::src::numbers::conversions::{
    double_to_float32, double_to_int32, fast_d2_i_checked, fast_d2_ui, fast_i2_d, fast_ui2_d,
};
use crate::src::numbers::ieee754::pow;
use crate::src::utils::utils::{abs_i32, abs_isize, modulo};
use rt::{Place as _, Ptr, Text as _};

/// Performs constant folding and strength reduction on nodes that have
/// machine operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorReducer {
    pub base: AdvancedReducer,
    pub mcgraph: Ptr<MachineGraph>,
    pub signalling_nan_propagation: SignallingNanPropagation,
}

rt::derives!(MachineOperatorReducer, base: AdvancedReducer);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignallingNanPropagation {
    SilenceSignallingNan,
    PropagateSignallingNan,
}

impl MachineOperatorReducer {
    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"MachineOperatorReducer".p() }

    #[inline]
    pub unsafe fn uint32_constant(&self, value: u32) -> Ptr<Node> { self.int32_constant(bit_cast::<i32, _>(value.p())) }

    #[inline]
    pub unsafe fn uint64_constant(&self, value: usize) -> Ptr<Node> {
        self.int64_constant(bit_cast::<isize, _>(value.p()))
    }

    #[inline]
    pub unsafe fn word32_and(&self, lhs: Ptr<Node>, rhs: u32) -> Ptr<Node> {
        self.word32_and_node(lhs, self.uint32_constant(rhs))
    }

    #[inline]
    pub unsafe fn word64_and(&self, lhs: Ptr<Node>, rhs: usize) -> Ptr<Node> {
        self.word64_and_node(lhs, self.uint64_constant(rhs))
    }

    #[inline]
    pub unsafe fn replace_bool(&self, value: bool) -> Reduction { self.replace_int32(if value { 1 } else { 0 }) }

    #[inline]
    pub unsafe fn replace_float32(&self, value: f32) -> Reduction {
        AdvancedReducer::replace(self.float32_constant(value))
    }

    #[inline]
    pub unsafe fn replace_float64(&self, value: f64) -> Reduction {
        AdvancedReducer::replace(self.float64_constant(value))
    }

    #[inline]
    pub unsafe fn replace_int32(&self, value: i32) -> Reduction { AdvancedReducer::replace(self.int32_constant(value)) }

    #[inline]
    pub unsafe fn replace_uint32(&self, value: u32) -> Reduction {
        AdvancedReducer::replace(self.uint32_constant(value))
    }

    #[inline]
    pub unsafe fn replace_int64(&self, value: isize) -> Reduction {
        AdvancedReducer::replace(self.int64_constant(value))
    }

    #[inline]
    pub unsafe fn replace_uint64(&self, value: usize) -> Reduction {
        AdvancedReducer::replace(self.uint64_constant(value))
    }

    #[inline]
    pub unsafe fn mcgraph(&self) -> Ptr<MachineGraph> { self.mcgraph }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorReducerVtable {
    pub destroy: unsafe fn(*mut MachineOperatorReducer),
    pub delete: unsafe fn(*mut MachineOperatorReducer),
    pub reducer_name: unsafe fn(*const MachineOperatorReducer) -> *const i8,
    pub finalize: unsafe fn(*mut MachineOperatorReducer),
    pub reduce: unsafe fn(*mut MachineOperatorReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for MachineOperatorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MachineOperatorReducer) { MachineOperatorReducer::destroy(&*this) }
}

pub static MACHINE_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<MachineOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MachineOperatorReducerVtable {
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

/// Some optimizations performed by the MachineOperatorReducer can be applied
/// to both Word32 and Word64 operations. Those are implemented in a generic
/// way to be reused for different word sizes.
/// This class adapts a generic algorithm to Word32 operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word32Adapter {
    pub r: Ptr<MachineOperatorReducer>,
}

impl Word32Adapter {
    /// WORD_SIZE refers to the N for which this adapter specializes.
    pub const WORD_SIZE: usize = 32;

    #[inline]
    pub unsafe fn new(reducer: Ptr<MachineOperatorReducer>) -> Self { Self { r: reducer } }

    #[inline]
    pub unsafe fn is_word_n_and_int32_matcher(x: Int32Matcher) -> bool { x.base.base.is_word32_and() }

    #[inline]
    pub unsafe fn is_word_n_and_node_matcher(x: NodeMatcher) -> bool { x.is_word32_and() }

    #[inline]
    pub unsafe fn is_word_n_shl(x: Int32Matcher) -> bool { x.base.base.is_word32_shl() }

    #[inline]
    pub unsafe fn is_word_n_shr<T: Copy>(x: IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.is_word32_shr()
    }

    #[inline]
    pub unsafe fn is_word_n_sar<T: Copy>(x: IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.is_word32_sar()
    }

    #[inline]
    pub unsafe fn is_word_n_sar_shift_out_zeros(op: Ptr<Operator>) -> bool {
        op.opcode() as i32 == IrOpcodeValue::Word32Sar as i32
            && matches!(
                *op_parameter::<ShiftKind, OpEqualTo<ShiftKind>, OpHash<ShiftKind>>(op),
                ShiftKind::ShiftOutZeros
            )
    }

    #[inline]
    pub unsafe fn is_word_n_xor(x: Int32Matcher) -> bool { x.base.base.is_word32_xor() }

    #[inline]
    pub unsafe fn is_int_n_add(x: Int32Matcher) -> bool { x.base.base.is_int32_add() }

    #[inline]
    pub unsafe fn is_int_n_mul(x: Int32Matcher) -> bool { x.base.base.is_int32_mul() }

    #[inline]
    pub unsafe fn int_n_add(&self, machine: Ptr<MachineOperatorBuilder>) -> Ptr<Operator> { machine.int32_add() }

    #[inline]
    pub unsafe fn word_n_equal(machine: Ptr<MachineOperatorBuilder>) -> Ptr<Operator> { machine.word32_equal() }

    #[inline]
    pub unsafe fn replace_int_n(&self, value: i32) -> Reduction { self.r.replace_int32(value) }

    #[inline]
    pub unsafe fn reduce_word_n_and(&self, node: Ptr<Node>) -> Reduction { self.r.reduce_word32_and(node) }

    #[inline]
    pub unsafe fn reduce_int_n_add(&self, node: Ptr<Node>) -> Reduction { self.r.reduce_int32_add(node) }

    #[inline]
    pub unsafe fn try_match_word_n_ror(&self, node: Ptr<Node>) -> Reduction { self.r.try_match_word32_ror(node) }

    #[inline]
    pub unsafe fn int_n_constant(&self, value: i32) -> Ptr<Node> { self.r.int32_constant(value) }

    #[inline]
    pub unsafe fn uint_n_constant(&self, value: u32) -> Ptr<Node> { self.r.uint32_constant(value) }

    #[inline]
    pub unsafe fn word_n_and(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> { self.r.word32_and_node(lhs, rhs) }

    #[inline]
    pub unsafe fn reduce_word_n_comparisons(&self, node: Ptr<Node>) -> Reduction {
        self.r.reduce_word32_comparisons(node)
    }
}

/// Some optimizations performed by the MachineOperatorReducer can be applied
/// to both Word32 and Word64 operations. Those are implemented in a generic
/// way to be reused for different word sizes.
/// This class adapts a generic algorithm to Word64 operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word64Adapter {
    pub r: Ptr<MachineOperatorReducer>,
}

impl Word64Adapter {
    /// WORD_SIZE refers to the N for which this adapter specializes.
    pub const WORD_SIZE: usize = 64;

    #[inline]
    pub unsafe fn new(reducer: Ptr<MachineOperatorReducer>) -> Self { Self { r: reducer } }

    #[inline]
    pub unsafe fn is_word_n_and_int64_matcher(x: Ptr<Int64Matcher>) -> bool { x.base.base.is_word64_and() }

    #[inline]
    pub unsafe fn is_word_n_and_node_matcher(x: NodeMatcher) -> bool { x.is_word64_and() }

    #[inline]
    pub unsafe fn is_word_n_shl(x: Ptr<Int64Matcher>) -> bool { x.base.base.is_word64_shl() }

    #[inline]
    pub unsafe fn is_word_n_shr<T: Copy>(x: Ptr<IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>>) -> bool {
        x.is_word64_shr()
    }

    #[inline]
    pub unsafe fn is_word_n_sar<T: Copy>(x: Ptr<IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>>) -> bool {
        x.is_word64_sar()
    }

    #[inline]
    pub unsafe fn is_word_n_sar_shift_out_zeros(op: Ptr<Operator>) -> bool {
        op.opcode() as i32 == IrOpcodeValue::Word64Sar as i32
            && matches!(
                *op_parameter::<ShiftKind, OpEqualTo<ShiftKind>, OpHash<ShiftKind>>(op),
                ShiftKind::ShiftOutZeros
            )
    }

    #[inline]
    pub unsafe fn is_word_n_xor(x: Ptr<Int64Matcher>) -> bool { x.base.base.is_word64_xor() }

    #[inline]
    pub unsafe fn is_int_n_add(x: Ptr<Int64Matcher>) -> bool { x.base.base.is_int64_add() }

    #[inline]
    pub unsafe fn is_int_n_mul(x: Ptr<Int64Matcher>) -> bool { x.base.base.is_int64_mul() }

    #[inline]
    pub unsafe fn int_n_add(machine: Ptr<MachineOperatorBuilder>) -> Ptr<Operator> { machine.int64_add() }

    #[inline]
    pub unsafe fn word_n_equal(machine: Ptr<MachineOperatorBuilder>) -> Ptr<Operator> { machine.word64_equal() }

    #[inline]
    pub unsafe fn replace_int_n(&self, value: isize) -> Reduction { self.r.replace_int64(value) }

    #[inline]
    pub unsafe fn reduce_word_n_and(&self, node: Ptr<Node>) -> Reduction { self.r.reduce_word64_and(node) }

    #[inline]
    pub unsafe fn reduce_int_n_add(&self, node: Ptr<Node>) -> Reduction { self.r.reduce_int64_add(node) }

    #[inline]
    pub unsafe fn try_match_word_n_ror(&self, node: Ptr<Node>) -> Reduction {
        // TODO(nicohartmann@): Add a MachineOperatorReducer::TryMatchWord64Ror.
        Reducer::no_change()
    }

    #[inline]
    pub unsafe fn int_n_constant(&self, value: isize) -> Ptr<Node> { self.r.int64_constant(value) }

    #[inline]
    pub unsafe fn uint_n_constant(&self, value: usize) -> Ptr<Node> { self.r.uint64_constant(value) }

    #[inline]
    pub unsafe fn word_n_and(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> { self.r.word64_and_node(lhs, rhs) }

    #[inline]
    pub unsafe fn reduce_word_n_comparisons(&self, node: Ptr<Node>) -> Reduction {
        self.r.reduce_word64_comparisons(node)
    }
}

/// TODO(jgruber): Consider replacing all uses of this function by
/// std::numeric_limits<T>::quiet_NaN().
// DCHECK(std::isnan(x.resolved_value()));
pub unsafe fn silence_nan(x: Float32Matcher) -> f32 { f32::NAN }

// DCHECK(x.resolved_value().is_nan());
pub unsafe fn silence_nan_float64_matcher(x: Float64Matcher) -> f64 { f64::NAN }

impl MachineOperatorReducer {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        mcgraph: Ptr<MachineGraph>,
        signalling_nan_propagation: SignallingNanPropagation,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(MACHINE_OPERATOR_REDUCER_VTABLE));
        self.m().mcgraph = mcgraph;
        self.m().signalling_nan_propagation = signalling_nan_propagation;
    }

    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    pub unsafe fn float32_constant(&self, value: f32) -> Ptr<Node> {
        self.graph().new_node_2(self.common().float32_constant(value))
    }

    pub unsafe fn float64_constant(&self, value: f64) -> Ptr<Node> { self.mcgraph().float64_constant(value) }

    pub unsafe fn int32_constant(&self, value: i32) -> Ptr<Node> { self.mcgraph().int32_constant(value) }

    pub unsafe fn int64_constant(&self, value: isize) -> Ptr<Node> {
        self.graph().new_node_2(self.common().int64_constant(value))
    }

    pub unsafe fn float64_mul(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_2_nodes(self.machine().float64_mul(), lhs, rhs)
    }

    pub unsafe fn float64_pow_half(&self, mut value: Ptr<Node>) -> Ptr<Node> {
        value = self.graph().new_node_with_2_nodes(self.machine().float64_add(), self.float64_constant(0.0), value);
        let d = Diamond::new(
            self.graph(),
            self.common(),
            self.graph().new_node_with_2_nodes(
                self.machine().float64_less_than_or_equal(),
                value,
                self.float64_constant(-f64::INFINITY),
            ),
            BranchHint::False,
            BranchSemantics::Unspecified,
        );
        d.phi(
            MachineRepresentation::Float64,
            self.float64_constant(f64::INFINITY),
            self.graph().new_node_with_node(self.machine().float64_sqrt(), value),
        )
    }

    pub unsafe fn word32_and_node(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_2_nodes(self.machine().word32_and(), lhs, rhs);
        let reduction = self.reduce_word32_and(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn word32_sar(&self, lhs: Ptr<Node>, rhs: u32) -> Ptr<Node> {
        if rhs == 0 {
            return lhs;
        }
        self.graph().new_node_with_2_nodes(self.machine().word32_sar(), lhs, self.uint32_constant(rhs))
    }

    pub unsafe fn word64_sar(&self, lhs: Ptr<Node>, rhs: u32) -> Ptr<Node> {
        if rhs == 0 {
            return lhs;
        }
        self.graph().new_node_with_2_nodes(self.machine().word64_sar(), lhs, self.uint64_constant(rhs as usize))
    }

    pub unsafe fn word32_shr(&self, lhs: Ptr<Node>, rhs: u32) -> Ptr<Node> {
        if rhs == 0 {
            return lhs;
        }
        self.graph().new_node_with_2_nodes(self.machine().word32_shr(), lhs, self.uint32_constant(rhs))
    }

    pub unsafe fn word64_shr(&self, lhs: Ptr<Node>, rhs: u32) -> Ptr<Node> {
        if rhs == 0 {
            return lhs;
        }
        self.graph().new_node_with_2_nodes(self.machine().word64_shr(), lhs, self.uint64_constant(rhs as usize))
    }

    pub unsafe fn word32_equal(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_2_nodes(self.machine().word32_equal(), lhs, rhs)
    }

    pub unsafe fn word64_equal(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_2_nodes(self.machine().word64_equal(), lhs, rhs)
    }

    pub unsafe fn word64_and_node(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_2_nodes(self.machine().word64_and(), lhs, rhs);
        let reduction = self.reduce_word64_and(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int32_add(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_2_nodes(self.machine().int32_add(), lhs, rhs);
        let reduction = self.reduce_int32_add(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int64_add(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_2_nodes(self.machine().int64_add(), lhs, rhs);
        let reduction = self.reduce_int64_add(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int32_sub(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_2_nodes(self.machine().int32_sub(), lhs, rhs);
        let reduction = self.reduce_int32_sub(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int64_sub(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_2_nodes(self.machine().int64_sub(), lhs, rhs);
        let reduction = self.reduce_int64_sub(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int32_mul(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_2_nodes(self.machine().int32_mul(), lhs, rhs)
    }

    pub unsafe fn int64_mul(&self, lhs: Ptr<Node>, rhs: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_2_nodes(self.machine().int64_mul(), lhs, rhs)
    }

    pub unsafe fn int32_div(&self, dividend: Ptr<Node>, divisor: i32) -> Ptr<Node> {
        rt::dcheck!(0 != divisor);
        rt::dcheck!(i32::MIN != divisor);
        let mag = signed_division_by_constant_u32(bit_cast::<u32, _>(divisor.p()));
        let mut quotient = self.graph().new_node_with_2_nodes(
            self.machine().int32_mul_high(),
            dividend,
            self.uint32_constant(mag.multiplier),
        );
        if divisor > 0 && bit_cast::<i32, _>(mag.multiplier.p()) < 0 {
            quotient = self.int32_add(quotient, dividend);
        } else if divisor < 0 && bit_cast::<i32, _>(mag.multiplier.p()) > 0 {
            quotient = self.int32_sub(quotient, dividend);
        }
        self.int32_add(self.word32_sar(quotient, mag.shift), self.word32_shr(dividend, 31))
    }

    pub unsafe fn int64_div(&self, dividend: Ptr<Node>, divisor: isize) -> Ptr<Node> {
        rt::dcheck!(0 != divisor);
        rt::dcheck!(isize::MIN != divisor);
        let mag = signed_division_by_constant_usize(bit_cast::<usize, _>(divisor.p()));
        let mut quotient = self.graph().new_node_with_2_nodes(
            self.machine().int64_mul_high(),
            dividend,
            self.uint64_constant(mag.multiplier),
        );
        if divisor > 0 && bit_cast::<isize, _>(mag.multiplier.p()) < 0 {
            quotient = self.int64_add(quotient, dividend);
        } else if divisor < 0 && bit_cast::<isize, _>(mag.multiplier.p()) > 0 {
            quotient = self.int64_sub(quotient, dividend);
        }
        self.int64_add(self.word64_sar(quotient, mag.shift), self.word64_shr(dividend, 63))
    }

    pub unsafe fn uint32_div(&self, mut dividend: Ptr<Node>, mut divisor: u32) -> Ptr<Node> {
        rt::dcheck!(0 < divisor);
        // If the divisor is even, we can avoid using the expensive fixup by shifting
        // the dividend upfront.
        let shift = count_trailing_zeros_u32(divisor);
        dividend = self.word32_shr(dividend, shift);
        divisor = divisor.wrapping_shr(shift);
        // Compute the magic number for the (shifted) divisor.
        let mag = unsigned_division_by_constant_u32(divisor, shift);
        let mut quotient = self.graph().new_node_with_2_nodes(
            self.machine().uint32_mul_high(),
            dividend,
            self.uint32_constant(mag.multiplier),
        );
        if mag.add {
            rt::dcheck!(1 <= mag.shift);
            quotient = self.word32_shr(
                self.int32_add(self.word32_shr(self.int32_sub(dividend, quotient), 1), quotient),
                mag.shift.wrapping_sub(1),
            );
        } else {
            quotient = self.word32_shr(quotient, mag.shift);
        }
        quotient
    }

    pub unsafe fn uint64_div(&self, mut dividend: Ptr<Node>, mut divisor: usize) -> Ptr<Node> {
        rt::dcheck!(0 < divisor);
        // If the divisor is even, we can avoid using the expensive fixup by shifting
        // the dividend upfront.
        let shift = count_trailing_zeros(divisor);
        dividend = self.word64_shr(dividend, shift);
        divisor = divisor.wrapping_shr(shift);
        // Compute the magic number for the (shifted) divisor.
        let mag = unsigned_division_by_constant_usize(divisor, shift);
        let mut quotient = self.graph().new_node_with_2_nodes(
            self.machine().uint64_mul_high(),
            dividend,
            self.uint64_constant(mag.multiplier),
        );
        if mag.add {
            rt::dcheck!(1 <= mag.shift);
            quotient = self.word64_shr(
                self.int64_add(self.word64_shr(self.int64_sub(dividend, quotient), 1), quotient),
                mag.shift.wrapping_sub(1),
            );
        } else {
            quotient = self.word64_shr(quotient, mag.shift);
        }
        quotient
    }

    pub unsafe fn truncate_int64_to_int32(&self, value: Ptr<Node>) -> Ptr<Node> {
        let node = self.graph().new_node_with_node(self.machine().truncate_int64_to_int32(), value);
        let reduction = self.reduce_truncate_int64_to_int32(node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn change_int32_to_int64(&self, value: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_node(self.machine().change_int32_to_int64(), value)
    }

    /// Perform constant folding and strength reduction on machine operators.
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::Projection => {
                return self.reduce_projection(projection_index_of(node.op()), node.input_at(0));
            }
            IrOpcodeValue::Word32And => return self.reduce_word32_and(node),
            IrOpcodeValue::Word64And => return self.reduce_word64_and(node),
            IrOpcodeValue::Word32Or => return self.reduce_word32_or(node),
            IrOpcodeValue::Word64Or => return self.reduce_word64_or(node),
            IrOpcodeValue::Word32Xor => return self.reduce_word32_xor(node),
            IrOpcodeValue::Word64Xor => return self.reduce_word64_xor(node),
            IrOpcodeValue::Word32Shl => return self.reduce_word32_shl(node),
            IrOpcodeValue::Word64Shl => return self.reduce_word64_shl(node),
            IrOpcodeValue::Word32Shr => return self.reduce_word32_shr(node),
            IrOpcodeValue::Word64Shr => return self.reduce_word64_shr(node),
            IrOpcodeValue::Word32Sar => return self.reduce_word32_sar(node),
            IrOpcodeValue::Word64Sar => return self.reduce_word64_sar(node),
            IrOpcodeValue::Word32Ror => {
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.right().is(Ptr::to(&mut 0)) {
                    // x ror 0 => x
                    return AdvancedReducer::replace(m.left().base.base.node());
                }
                if m.is_foldable() {
                    // K ror K => K  (K stands for arbitrary constants)
                    return self.replace_int32(rotate_right32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                            as u32,
                        (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right())
                            & 31) as u32,
                    ) as i32);
                }
            }
            IrOpcodeValue::Word32Equal => return self.reduce_word32_equal(node),
            IrOpcodeValue::Word64Equal => return self.reduce_word64_equal(node),
            IrOpcodeValue::Int32Add => return self.reduce_int32_add(node),
            IrOpcodeValue::Int64Add => return self.reduce_int64_add(node),
            IrOpcodeValue::Int32Sub => return self.reduce_int32_sub(node),
            IrOpcodeValue::Int64Sub => return self.reduce_int64_sub(node),
            IrOpcodeValue::Int32Mul => {
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.right().is(Ptr::to(&mut 0)) {
                    // x * 0 => 0
                    return AdvancedReducer::replace(m.right().base.base.node());
                }
                if m.right().is(Ptr::to(&mut 1)) {
                    // x * 1 => x
                    return AdvancedReducer::replace(m.left().base.base.node());
                }
                if m.is_foldable() {
                    // K * K => K  (K stands for arbitrary constants)
                    return self.replace_int32(mul_with_wraparound_i32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
                    ));
                }
                if m.right().is(Ptr::to(&mut -1)) {
                    // x * -1 => 0 - x
                    node.replace_input(0, self.int32_constant(0));
                    node.replace_input(1, m.left().base.base.node());
                    NodeProperties::change_op(node, self.machine().int32_sub());
                    return Reducer::changed(node);
                }
                if m.right().is_power_of2() {
                    // x * 2^n => x << n
                    node.replace_input(
                        1,
                        self.int32_constant(which_power_of_two_i32(*ValueMatcher::<
                            i32,
                            { IrOpcodeValue::Int32Constant as u32 },
                        >::resolved_value_2(
                            &*m.right()
                        ))),
                    );
                    NodeProperties::change_op(node, self.machine().word32_shl());
                    return Reducer::changed(node).followed_by(self.reduce_word32_shl(node));
                }
                // (x * int32_constant(a)) * int32_constant(b)) => x * int32_constant(a * b)
                if m.right().base.has_resolved_value_2() && m.left().base.base.is_int32_mul() {
                    rt::local!(n = Int32BinopMatcher::construct(m.left().base.base.node()));
                    if n.right().base.has_resolved_value_2() && m.owns_input(m.left().base.base.node()) {
                        node.replace_input(
                            1,
                            self.int32_constant(mul_with_wraparound_i32(
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    &*m.right(),
                                ),
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    &*n.right(),
                                ),
                            )),
                        );
                        node.replace_input(0, n.left().base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
            IrOpcodeValue::Int32MulWithOverflow => {
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.right().is(Ptr::to(&mut 2)) {
                    node.replace_input(1, m.left().base.base.node());
                    NodeProperties::change_op(node, self.machine().int32_add_with_overflow());
                    return Reducer::changed(node);
                }
                if m.right().is(Ptr::to(&mut -1)) {
                    node.replace_input(0, self.int32_constant(0));
                    node.replace_input(1, m.left().base.base.node());
                    NodeProperties::change_op(node, self.machine().int32_sub_with_overflow());
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Int64Mul => return self.reduce_int64_mul(node),
            IrOpcodeValue::Int32Div => return self.reduce_int32_div(node),
            IrOpcodeValue::Int64Div => return self.reduce_int64_div(node),
            IrOpcodeValue::Uint32Div => return self.reduce_uint32_div(node),
            IrOpcodeValue::Uint64Div => return self.reduce_uint64_div(node),
            IrOpcodeValue::Int32Mod => return self.reduce_int32_mod(node),
            IrOpcodeValue::Int64Mod => return self.reduce_int64_mod(node),
            IrOpcodeValue::Uint32Mod => return self.reduce_uint32_mod(node),
            IrOpcodeValue::Uint64Mod => return self.reduce_uint64_mod(node),
            IrOpcodeValue::Int32LessThan => {
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.is_foldable() {
                    // K < K => K  (K stands for arbitrary constants)
                    return self.replace_bool(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                            < *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*m.right(),
                            ),
                    );
                }
                if m.left_equals_right() {
                    // x < x => false
                    return self.replace_bool(false);
                }
                if m.left().base.base.is_word32_or() && m.right().is(Ptr::to(&mut 0)) {
                    // (x | K) < 0 => true or (K | x) < 0 => true iff K < 0
                    rt::local!(mleftmatcher = Int32BinopMatcher::construct(m.left().base.base.node()));
                    if mleftmatcher.left().is_negative() || mleftmatcher.right().is_negative() {
                        return self.replace_bool(true);
                    }
                }
                return self.reduce_word32_comparisons(node);
            }
            IrOpcodeValue::Int32LessThanOrEqual => {
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.is_foldable() {
                    // K <= K => K  (K stands for arbitrary constants)
                    return self.replace_bool(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                            <= *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*m.right(),
                            ),
                    );
                }
                if m.left_equals_right() {
                    // x <= x => true
                    return self.replace_bool(true);
                }
                return self.reduce_word32_comparisons(node);
            }
            IrOpcodeValue::Uint32LessThan => {
                rt::local!(m = Uint32BinopMatcher::construct(node));
                if m.left().is(MAX_UINT32_STATIC.p()) {
                    // M < x => false
                    return self.replace_bool(false);
                }
                if m.right().is(Ptr::to(&mut 0)) {
                    // x < 0 => false
                    return self.replace_bool(false);
                }
                if m.is_foldable() {
                    // K < K => K  (K stands for arbitrary constants)
                    return self.replace_bool(
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                            < *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*m.right(),
                            ),
                    );
                }
                if m.left_equals_right() {
                    // x < x => false
                    return self.replace_bool(false);
                }
                if m.left().base.base.is_word32_sar() && m.right().base.has_resolved_value_2() {
                    rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
                    if mleft.right().base.has_resolved_value_2() {
                        // (x >> K) < C => x < (C << K)
                        // when C < (M >> K)
                        let c = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &*m.right(),
                        );
                        let k = (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &*mleft.right(),
                        ) & 0x1F) as u32;
                        if c < (MAX_INT >> k) as u32 {
                            node.replace_input(0, mleft.left().base.base.node());
                            node.replace_input(1, self.uint32_constant(c << k));
                            return Reducer::changed(node);
                        }
                        // TODO(turbofan): else the comparison is always true.
                    }
                }
                return self.reduce_word32_comparisons(node);
            }
            IrOpcodeValue::Uint32LessThanOrEqual => return self.reduce_uint_n_less_than_or_equal_word32_adapter(node),
            IrOpcodeValue::Float32Sub => {
                rt::local!(m = Float32BinopMatcher::construct(node));
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.right().is(Ptr::to(&mut 0.0))
                    && copysign(
                        1.0,
                        *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(&*m.right()),
                    ) > 0.0
                {
                    // x - 0 => x
                    return AdvancedReducer::replace(m.left().base.base.node());
                }
                if m.right().is_nan() {
                    // x - NaN => NaN
                    return self.replace_float32(silence_nan(*m.right()));
                }
                if m.left().is_nan() {
                    // NaN - x => NaN
                    return self.replace_float32(silence_nan(*m.left()));
                }
                if m.is_foldable() {
                    // L - R => (L - R)
                    return self.replace_float32(
                        *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(&*m.left())
                            - *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                                &*m.right(),
                            ),
                    );
                }
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.left().is_minus_zero()
                {
                    // -0.0 - round_down(-0.0 - R) => round_up(R)
                    if self.machine().float32_round_up().is_supported() && m.right().base.base.is_float32_round_down() {
                        if matches!(m.right().base.base.input_at(0).opcode(), IrOpcodeValue::Float32Sub) {
                            rt::local!(mright0 = Float32BinopMatcher::construct(m.right().base.base.input_at(0)));
                            if mright0.left().is_minus_zero() {
                                return AdvancedReducer::replace(self.graph().new_node_with_node(
                                    self.machine().float32_round_up().op(),
                                    mright0.right().base.base.node(),
                                ));
                            }
                        }
                    }
                    // -0.0 - R => -R
                    node.remove_input(0);
                    NodeProperties::change_op(node, self.machine().float32_neg());
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Float64Add => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if m.right().is_nan() {
                    // x + NaN => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.right()));
                }
                if m.left().is_nan() {
                    // NaN + x => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.left()));
                }
                if m.is_foldable() {
                    // K + K => K  (K stands for arbitrary constants)
                    return self.replace_float64(m.left().scalar_value() + m.right().scalar_value());
                }
            }
            IrOpcodeValue::Float64Sub => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.right().is_zero()
                {
                    // x - 0 => x
                    return AdvancedReducer::replace(m.left().node());
                }
                if m.right().is_nan() {
                    // x - NaN => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.right()));
                }
                if m.left().is_nan() {
                    // NaN - x => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.left()));
                }
                if m.is_foldable() {
                    // L - R => (L - R)
                    return self.replace_float64(m.left().scalar_value() - m.right().scalar_value());
                }
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.left().is_minus_zero()
                {
                    // -0.0 - round_down(-0.0 - R) => round_up(R)
                    if self.machine().float64_round_up().is_supported() && m.right().is_float64_round_down() {
                        if matches!(m.right().input_at(0).opcode(), IrOpcodeValue::Float64Sub) {
                            rt::local!(mright0 = Float64BinopMatcher::construct(m.right().input_at(0)));
                            if mright0.left().is_minus_zero() {
                                return AdvancedReducer::replace(self.graph().new_node_with_node(
                                    self.machine().float64_round_up().op(),
                                    mright0.right().node(),
                                ));
                            }
                        }
                    }
                    // -0.0 - R => -R
                    node.remove_input(0);
                    NodeProperties::change_op(node, self.machine().float64_neg());
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Float64Mul => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.right().is(Ptr::to(&mut 1.0))
                {
                    // x * 1.0 => x
                    return AdvancedReducer::replace(m.left().node());
                }
                if m.right().is(Ptr::to(&mut -1.0)) {
                    // x * -1.0 => -0.0 - x
                    node.replace_input(0, self.float64_constant(-0.0));
                    node.replace_input(1, m.left().node());
                    NodeProperties::change_op(node, self.machine().float64_sub());
                    return Reducer::changed(node);
                }
                if m.right().is_nan() {
                    // x * NaN => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.right()));
                }
                if m.is_foldable() {
                    // K * K => K  (K stands for arbitrary constants)
                    return self.replace_float64(m.left().scalar_value() * m.right().scalar_value());
                }
                if m.right().is(Ptr::to(&mut 2.0)) {
                    // x * 2.0 => x + x
                    node.replace_input(1, m.left().node());
                    NodeProperties::change_op(node, self.machine().float64_add());
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Float64Div => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.right().is(Ptr::to(&mut 1.0))
                {
                    // x / 1.0 => x
                    return AdvancedReducer::replace(m.left().node());
                }
                // TODO(ahaas): We could do x / 1.0 = x if we knew that x is not an sNaN.
                if m.right().is_nan() {
                    // x / NaN => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.right()));
                }
                if m.left().is_nan() {
                    // NaN / x => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.left()));
                }
                if m.is_foldable() {
                    // K / K => K  (K stands for arbitrary constants)
                    return self.replace_float64(divide_f64(m.left().scalar_value(), m.right().scalar_value()));
                }
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.right().is(Ptr::to(&mut -1.0))
                {
                    // x / -1.0 => -x
                    node.remove_input(1);
                    NodeProperties::change_op(node, self.machine().float64_neg());
                    return Reducer::changed(node);
                }
                if m.right().is_normal() && m.right().is_positive_or_negative_power_of2() {
                    // All reciprocals of non-denormal powers of two can be represented
                    // exactly, so division by power of two can be reduced to
                    // multiplication by reciprocal, with the same result.
                    let recip: f64 = 1.0 / m.right().scalar_value();
                    if isnormal_f64(recip) {
                        node.replace_input(1, self.float64_constant(recip));
                        NodeProperties::change_op(node, self.machine().float64_mul());
                        return Reducer::changed(node);
                    }
                }
            }
            IrOpcodeValue::Float64Mod => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if m.right().is(Ptr::to(&mut 0.0)) {
                    // x % 0 => NaN
                    return self.replace_float64(f64::NAN);
                }
                if m.right().is_nan() {
                    // x % NaN => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.right()));
                }
                if m.left().is_nan() {
                    // NaN % x => NaN
                    return self.replace_float64(silence_nan_float64_matcher(*m.left()));
                }
                if m.is_foldable() {
                    // K % K => K  (K stands for arbitrary constants)
                    return self.replace_float64(modulo(m.left().scalar_value(), m.right().scalar_value()));
                }
            }
            IrOpcodeValue::Float64Acos => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(acos(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Acosh => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(acosh(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Asin => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(asin(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Asinh => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(asinh(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Atan => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(atan(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Atanh => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(atanh(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Atan2 => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if m.right().is_nan() {
                    return self.replace_float64(silence_nan_float64_matcher(*m.right()));
                }
                if m.left().is_nan() {
                    return self.replace_float64(silence_nan_float64_matcher(*m.left()));
                }
                if m.is_foldable() {
                    return self.replace_float64(atan2(m.left().scalar_value(), m.right().scalar_value()));
                }
            }
            IrOpcodeValue::Float64Cbrt => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(cbrt(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Cos => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(cos(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Cosh => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(cosh(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Exp => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(exp(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Expm1 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(expm1(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Log => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(log(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Log1p => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(log1p(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Log10 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(log10(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Log2 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(log2(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Pow => {
                rt::local!(m = Float64BinopMatcher::construct(node));
                if m.is_foldable() {
                    return self.replace_float64(pow(m.left().scalar_value(), m.right().scalar_value()));
                } else if m.right().is(Ptr::to(&mut 0.0)) {
                    // x ** +-0.0 => 1.0
                    return self.replace_float64(1.0);
                } else if m.right().is(Ptr::to(&mut 2.0)) {
                    // x ** 2.0 => x * x
                    node.replace_input(1, m.left().node());
                    NodeProperties::change_op(node, self.machine().float64_mul());
                    return Reducer::changed(node);
                } else if m.right().is(Ptr::to(&mut 0.5)) {
                    // x ** 0.5 => if x <= -Infinity then Infinity else sqrt(0.0 + x)
                    return AdvancedReducer::replace(self.float64_pow_half(m.left().node()));
                }
            }
            IrOpcodeValue::Float64Sin => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(sin(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Sinh => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(sinh(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Tan => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(tan(m.scalar_value()));
                }
            }
            IrOpcodeValue::Float64Tanh => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_float64(tanh(m.scalar_value()));
                }
            }
            IrOpcodeValue::ChangeFloat32ToFloat64 => {
                let m = Float32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    if matches!(self.signalling_nan_propagation, SignallingNanPropagation::SilenceSignallingNan)
                        && isnan(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(&m))
                    {
                        return self.replace_float64(silence_nan(m) as f64);
                    }
                    return self.replace_float64(
                        *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(&m) as f64,
                    );
                }
            }
            IrOpcodeValue::ChangeFloat64ToInt32 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_int32(fast_d2_i_checked(m.scalar_value()));
                }
                if m.is_change_int32_to_float64() {
                    return AdvancedReducer::replace(m.node().input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64ToInt64 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_int64(rt::f64_to_isize(m.scalar_value()));
                }
                if m.is_change_int64_to_float64() {
                    return AdvancedReducer::replace(m.node().input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64ToUint32 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_int32(fast_d2_ui(m.scalar_value()) as i32);
                }
                if m.is_change_uint32_to_float64() {
                    return AdvancedReducer::replace(m.node().input_at(0));
                }
            }
            IrOpcodeValue::ChangeInt32ToFloat64 => {
                let m = Int32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    return self
                        .replace_float64(fast_i2_d(
                            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m),
                        ));
                }
            }
            IrOpcodeValue::ChangeInt32ToInt64 => {
                let m = Int32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    return self.replace_int64(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m) as isize,
                    );
                }
            }
            IrOpcodeValue::ChangeInt64ToFloat64 => {
                let m = Int64Matcher::new(node.input_at(0));
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
                    return self.replace_float64(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) as f64,
                    );
                }
                if m.base.base.is_change_float64_to_int64() {
                    return AdvancedReducer::replace(m.base.base.node().input_at(0));
                }
            }
            IrOpcodeValue::ChangeUint32ToFloat64 => {
                let m = Uint32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    return self
                        .replace_float64(fast_ui2_d(
                            *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m),
                        ));
                }
            }
            IrOpcodeValue::ChangeUint32ToUint64 => {
                let m = Uint32Matcher::new(node.input_at(0));
                if m.base.has_resolved_value_2() {
                    return self.replace_int64(
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&m) as isize,
                    );
                }
            }
            IrOpcodeValue::TruncateFloat64ToWord32 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_int32(double_to_int32(m.scalar_value()));
                }
                if m.is_change_int32_to_float64() {
                    return AdvancedReducer::replace(m.node().input_at(0));
                }
                return Reducer::no_change();
            }
            IrOpcodeValue::TruncateInt64ToInt32 => return self.reduce_truncate_int64_to_int32(node),
            IrOpcodeValue::TruncateFloat64ToFloat32 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    if matches!(self.signalling_nan_propagation, SignallingNanPropagation::SilenceSignallingNan)
                        && m.is_nan()
                    {
                        return self.replace_float32(double_to_float32(silence_nan_float64_matcher(m)));
                    }
                    return self.replace_float32(double_to_float32(m.scalar_value()));
                }
                if matches!(self.signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.is_change_float32_to_float64()
                {
                    return AdvancedReducer::replace(m.node().input_at(0));
                }
            }
            IrOpcodeValue::RoundFloat64ToInt32 => {
                let m = Float64Matcher::new(node.input_at(0));
                if m.has_resolved_value() {
                    return self.replace_int32(double_to_int32(m.scalar_value()));
                }
                if m.is_change_int32_to_float64() {
                    return AdvancedReducer::replace(m.node().input_at(0));
                }
            }
            IrOpcodeValue::Float64InsertLowWord32 => return self.reduce_float64_insert_low_word32(node),
            IrOpcodeValue::Float64InsertHighWord32 => return self.reduce_float64_insert_high_word32(node),
            IrOpcodeValue::Store | IrOpcodeValue::UnalignedStore => return self.reduce_store(node),
            IrOpcodeValue::Float64Equal | IrOpcodeValue::Float64LessThan | IrOpcodeValue::Float64LessThanOrEqual => {
                return self.reduce_float64_compare(node);
            }
            IrOpcodeValue::Float64RoundDown => return self.reduce_float64_round_down(node),
            IrOpcodeValue::BitcastTaggedToWord | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits => {
                let m = NodeMatcher::new(node.input_at(0));
                if m.is_bitcast_word_to_tagged_signed() {
                    self.relax_effects_and_controls(node);
                    return AdvancedReducer::replace(m.input_at(0));
                }
            }
            IrOpcodeValue::Branch
            | IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless => return self.reduce_conditional(node),
            IrOpcodeValue::Int64LessThan => {
                rt::local!(m = Int64BinopMatcher::construct(node));
                if m.is_foldable_int64_matcher() {
                    // K < K => K  (K stands for arbitrary constants)
                    return self.replace_bool(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                            < *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                &*m.right(),
                            ),
                    );
                }
                return self.reduce_word64_comparisons(node);
            }
            IrOpcodeValue::Int64LessThanOrEqual => {
                rt::local!(m = Int64BinopMatcher::construct(node));
                if m.is_foldable_int64_matcher() {
                    // K <= K => K  (K stands for arbitrary constants)
                    return self.replace_bool(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                            <= *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                &*m.right(),
                            ),
                    );
                }
                return self.reduce_word64_comparisons(node);
            }
            IrOpcodeValue::Uint64LessThan => {
                rt::local!(m = Uint64BinopMatcher::construct(node));
                if m.is_foldable_uint64_matcher() {
                    // K < K => K  (K stands for arbitrary constants)
                    return self.replace_bool(
                        *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                            < *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                &*m.right(),
                            ),
                    );
                }
                return self.reduce_word64_comparisons(node);
            }
            IrOpcodeValue::Uint64LessThanOrEqual => return self.reduce_uint_n_less_than_or_equal_word64_adapter(node),
            IrOpcodeValue::Float32Select
            | IrOpcodeValue::Float64Select
            | IrOpcodeValue::Word32Select
            | IrOpcodeValue::Word64Select => {
                let match_ = Int32Matcher::new(node.input_at(0));
                if match_.base.has_resolved_value_2() {
                    if match_.is(Ptr::to(&mut 0)) {
                        return AdvancedReducer::replace(node.input_at(2));
                    } else {
                        return AdvancedReducer::replace(node.input_at(1));
                    }
                }
            }
            IrOpcodeValue::Load | IrOpcodeValue::TrappingLoad | IrOpcodeValue::LoadTrapOnNull => {
                let input0 = node.input_at(0);
                let input1 = node.input_at(1);
                if matches!(input0.opcode(), IrOpcodeValue::Int64Add) {
                    rt::local!(m = Int64BinopMatcher::construct(input0));
                    if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
                        let value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            &*m.right(),
                        );
                        node.replace_input(0, m.left().base.base.node());
                        let new_node = self.int64_add(input1, self.int64_constant(value));
                        node.replace_input(1, new_node);
                        return Reducer::changed(node);
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_truncate_int64_to_int32(&self, node: Ptr<Node>) -> Reduction {
        let m = Int64Matcher::new(node.input_at(0));
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            return self.replace_int32(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) as i32,
            );
        }
        if m.base.base.is_change_int32_to_int64() || m.base.base.is_change_uint32_to_uint64() {
            return AdvancedReducer::replace(m.base.base.node().input_at(0));
        }
        // truncate_int64_to_int32(bitcast_tagged_to_word_for_tag_and_smi_bits(load(x))) =>
        // load(x)
        // where the new Load uses Int32 rather than the tagged representation.
        if m.base.base.is_bitcast_tagged_to_word_for_tag_and_smi_bits() && m.base.base.node().use_count() == 1 {
            let input = m.base.base.node().input_at(0);
            if matches!(input.opcode(), IrOpcodeValue::Load) || matches!(input.opcode(), IrOpcodeValue::LoadImmutable) {
                let load_rep = load_representation_of(input.op());
                if element_size_log2_of(load_rep.representation()) == 2 {
                    // Ensure that the value output of the load is only ever used by the
                    // bitcast_tagged_to_word_for_tag_and_smi_bits.
                    let mut value_edges: i32 = 0;
                    let range = input.use_edges();
                    let begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let edge = begin.deref();
                        if NodeProperties::is_value_edge(edge) {
                            value_edges = value_edges.wrapping_add(1);
                        }
                        begin.inc();
                    }
                    if value_edges == 1 {
                        // Removing the input is required as node is replaced by the Load, but
                        // is still used by the bitcast_tagged_to_word_for_tag_and_smi_bits, so
                        // will prevent future can_cover calls being true.
                        m.base.base.node().remove_input(0);
                        NodeProperties::change_op(
                            input,
                            if matches!(input.opcode(), IrOpcodeValue::Load) {
                                self.machine().load(MachineType::Int32())
                            } else {
                                self.machine().load_immutable(MachineType::Int32())
                            },
                        );
                        return AdvancedReducer::replace(input);
                    }
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_add(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Int32Add));
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x + 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K + K => K  (K stands for arbitrary constants)
            return self.replace_int32(add_with_wraparound(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.left().base.base.is_int32_sub() {
            rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
            if mleft.left().is(Ptr::to(&mut 0)) {
                // (0 - x) + y => y - x
                node.replace_input(0, m.right().base.base.node());
                node.replace_input(1, mleft.right().base.base.node());
                NodeProperties::change_op(node, self.machine().int32_sub());
                return Reducer::changed(node).followed_by(self.reduce_int32_sub(node));
            }
        }
        if m.right().base.base.is_int32_sub() {
            rt::local!(mright = Int32BinopMatcher::construct(m.right().base.base.node()));
            if mright.left().is(Ptr::to(&mut 0)) {
                // y + (0 - x) => y - x
                node.replace_input(1, mright.right().base.base.node());
                NodeProperties::change_op(node, self.machine().int32_sub());
                return Reducer::changed(node).followed_by(self.reduce_int32_sub(node));
            }
        }
        // (x + int32_constant(a)) + int32_constant(b)) => x + int32_constant(a + b)
        if m.right().base.has_resolved_value_2() && m.left().base.base.is_int32_add() {
            rt::local!(n = Int32BinopMatcher::construct(m.left().base.base.node()));
            if n.right().base.has_resolved_value_2() && m.owns_input(m.left().base.base.node()) {
                node.replace_input(
                    1,
                    self.int32_constant(add_with_wraparound(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*n.right()),
                    )),
                );
                node.replace_input(0, n.left().base.base.node());
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_add(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Int64Add));
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x + 0 => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            return self.replace_int64(add_with_wraparound_isize(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        // (x + int64_constant(a)) + int64_constant(b) => x + int64_constant(a + b)
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right())
            && m.left().base.base.is_int64_add()
        {
            rt::local!(n = Int64BinopMatcher::construct(m.left().base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*n.right())
                && m.owns_input(m.left().base.base.node())
            {
                node.replace_input(
                    1,
                    self.int64_constant(add_with_wraparound_isize(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*n.right()),
                    )),
                );
                node.replace_input(0, n.left().base.base.node());
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_sub(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Int32Sub));
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x - 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K - K => K  (K stands for arbitrary constants)
            return self.replace_int32(sub_with_wraparound_i32(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.left_equals_right() {
            // x - x => 0
            return self.replace_int32(0);
        }
        if m.right().base.has_resolved_value_2() {
            // x - K => x + -K
            node.replace_input(
                1,
                self.int32_constant(negate_with_wraparound(*ValueMatcher::<
                    i32,
                    { IrOpcodeValue::Int32Constant as u32 },
                >::resolved_value_2(&*m.right()))),
            );
            NodeProperties::change_op(node, self.machine().int32_add());
            return Reducer::changed(node).followed_by(self.reduce_int32_add(node));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_sub(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Int64Sub));
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x - 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K - K => K  (K stands for arbitrary constants)
            return self.replace_int64(sub_with_wraparound_isize(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if m.left_equals_right() {
            // x - x => 0
            return AdvancedReducer::replace(self.int64_constant(0));
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            // x - K => x + -K
            node.replace_input(
                1,
                self.int64_constant(overflowing_math::negate_with_wraparound(*ValueMatcher::<
                    isize,
                    { IrOpcodeValue::Int64Constant as u32 },
                >::resolved_value(
                    &*m.right()
                ))),
            );
            NodeProperties::change_op(node, self.machine().int64_add());
            return Reducer::changed(node).followed_by(self.reduce_int64_add(node));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_mul(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Int64Mul));
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x * 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x * 1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K * K => K  (K stands for arbitrary constants)
            return self.replace_int64(mul_with_wraparound_isize(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x * -1 => 0 - x
            node.replace_input(0, self.int64_constant(0));
            node.replace_input(1, m.left().base.base.node());
            NodeProperties::change_op(node, self.machine().int64_sub());
            return Reducer::changed(node);
        }
        if m.right().is_power_of2() {
            // x * 2^n => x << n
            node.replace_input(
                1,
                self.int64_constant(which_power_of_two_isize(*ValueMatcher::<
                    isize,
                    { IrOpcodeValue::Int64Constant as u32 },
                >::resolved_value(&*m.right())) as isize),
            );
            NodeProperties::change_op(node, self.machine().word64_shl());
            return Reducer::changed(node).followed_by(self.reduce_word64_shl(node));
        }
        // (x * int64_constant(a)) * int64_constant(b)) => x * int64_constant(a * b)
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right())
            && m.left().base.base.is_int64_mul()
        {
            rt::local!(n = Int64BinopMatcher::construct(m.left().base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*n.right())
                && m.owns_input(m.left().base.base.node())
            {
                node.replace_input(
                    1,
                    self.int64_constant(mul_with_wraparound_isize(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*n.right()),
                    )),
                );
                node.replace_input(0, n.left().base.base.node());
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_div(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 / x => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x / 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x / 1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K / K => K  (K stands for arbitrary constants)
            return self.replace_int32(signed_div32(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.left_equals_right() {
            // x / x => x != 0
            let zero = self.int32_constant(0);
            return AdvancedReducer::replace(
                self.word32_equal(self.word32_equal(m.left().base.base.node(), zero), zero),
            );
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x / -1 => 0 - x
            node.replace_input(0, self.int32_constant(0));
            node.replace_input(1, m.left().base.base.node());
            node.trim_input_count(2);
            NodeProperties::change_op(node, self.machine().int32_sub());
            return Reducer::changed(node);
        }
        if m.right().base.has_resolved_value_2() {
            let divisor = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
            let dividend = m.left().base.base.node();
            let mut quotient = dividend;
            if is_power_of_two_u32(abs_i32(divisor)) {
                let shift = which_power_of_two_u32(abs_i32(divisor)) as u32;
                rt::dcheck!(0 != shift);
                if shift > 1 {
                    quotient = self.word32_sar(quotient, 31);
                }
                quotient = self.int32_add(self.word32_shr(quotient, 32u32.wrapping_sub(shift)), dividend);
                quotient = self.word32_sar(quotient, shift);
            } else {
                quotient = self.int32_div(quotient, abs_i32(divisor) as i32);
            }
            if divisor < 0 {
                node.replace_input(0, self.int32_constant(0));
                node.replace_input(1, quotient);
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().int32_sub());
                return Reducer::changed(node);
            }
            return AdvancedReducer::replace(quotient);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_div(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 / x => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x / 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x / 1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K / K => K  (K stands for arbitrary constants)
            return self.replace_int64(signed_div64(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if m.left_equals_right() {
            // x / x => x != 0
            let zero = self.int64_constant(0);
            // {word64_equal} can get reduced to a bool/int32, but we need this
            // operation to produce an int64.
            return AdvancedReducer::replace(
                self.change_int32_to_int64(self.word64_equal(self.word64_equal(m.left().base.base.node(), zero), zero)),
            );
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x / -1 => 0 - x
            node.replace_input(0, self.int64_constant(0));
            node.replace_input(1, m.left().base.base.node());
            node.trim_input_count(2);
            NodeProperties::change_op(node, self.machine().int64_sub());
            return Reducer::changed(node);
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            let divisor = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
            let dividend = m.left().base.base.node();
            let mut quotient = dividend;
            if is_power_of_two_usize(abs_isize(divisor)) {
                let shift = which_power_of_two(abs_isize(divisor)) as u32;
                rt::dcheck!(0 != shift);
                if shift > 1 {
                    quotient = self.word64_sar(quotient, 63);
                }
                quotient = self.int64_add(self.word64_shr(quotient, 64u32.wrapping_sub(shift)), dividend);
                quotient = self.word64_sar(quotient, shift);
            } else {
                quotient = self.int64_div(quotient, abs_isize(divisor) as isize);
            }
            if divisor < 0 {
                node.replace_input(0, self.int64_constant(0));
                node.replace_input(1, quotient);
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().int64_sub());
                return Reducer::changed(node);
            }
            return AdvancedReducer::replace(quotient);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint32_div(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 / x => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x / 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x / 1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K / K => K  (K stands for arbitrary constants)
            return self.replace_uint32(unsigned_div32(
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.left_equals_right() {
            // x / x => x != 0
            let zero = self.int32_constant(0);
            return AdvancedReducer::replace(
                self.word32_equal(self.word32_equal(m.left().base.base.node(), zero), zero),
            );
        }
        if m.right().base.has_resolved_value_2() {
            let dividend = m.left().base.base.node();
            let divisor = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
            if is_power_of_two_u32(divisor) {
                // x / 2^n => x >> n
                node.replace_input(
                    1,
                    self.uint32_constant(which_power_of_two_u32(*ValueMatcher::<
                        u32,
                        { IrOpcodeValue::Int32Constant as u32 },
                    >::resolved_value_2(&*m.right())) as u32),
                );
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().word32_shr());
                return Reducer::changed(node);
            } else {
                return AdvancedReducer::replace(self.uint32_div(dividend, divisor));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint64_div(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Uint64BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 / x => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x / 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x / 1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_uint64_matcher() {
            // K / K => K  (K stands for arbitrary constants)
            return self.replace_uint64(unsigned_div64(
                *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if m.left_equals_right() {
            // x / x => x != 0
            let zero = self.int64_constant(0);
            // {word64_equal} can get reduced to a bool/int32, but we need this
            // operation to produce an int64.
            return AdvancedReducer::replace(
                self.change_int32_to_int64(self.word64_equal(self.word64_equal(m.left().base.base.node(), zero), zero)),
            );
        }
        if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            let dividend = m.left().base.base.node();
            let divisor = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
            if is_power_of_two_usize(divisor) {
                // x / 2^n => x >> n
                node.replace_input(
                    1,
                    self.uint64_constant(which_power_of_two(*ValueMatcher::<
                        usize,
                        { IrOpcodeValue::Int64Constant as u32 },
                    >::resolved_value(&*m.right())) as usize),
                );
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().word64_shr());
                return Reducer::changed(node);
            } else {
                return AdvancedReducer::replace(self.uint64_div(dividend, divisor));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_mod(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 % x  => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x % 0  => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x % 1  => 0
            return self.replace_int32(0);
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x % -1 => 0
            return self.replace_int32(0);
        }
        if m.left_equals_right() {
            // x % x  => 0
            return self.replace_int32(0);
        }
        if m.is_foldable() {
            // K % K => K  (K stands for arbitrary constants)
            return self.replace_int32(signed_mod32(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.right().base.has_resolved_value_2() {
            let dividend = m.left().base.base.node();
            let divisor =
                abs_i32(*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()));
            if is_power_of_two_u32(divisor) {
                let mask = divisor.wrapping_sub(1);
                let zero = self.int32_constant(0);
                let d = Diamond::new(
                    self.graph(),
                    self.common(),
                    self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), dividend, zero),
                    BranchHint::False,
                    BranchSemantics::Unspecified,
                );
                return AdvancedReducer::replace(d.phi(
                    MachineRepresentation::Word32,
                    self.int32_sub(zero, self.word32_and(self.int32_sub(zero, dividend), mask)),
                    self.word32_and(dividend, mask),
                ));
            } else {
                let quotient = self.int32_div(dividend, divisor as i32);
                rt::dcheck!(dividend == node.input_at(0));
                node.replace_input(1, self.int32_mul(quotient, self.int32_constant(divisor as i32)));
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().int32_sub());
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_mod(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 % x  => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x % 0  => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x % 1  => 0
            return self.replace_int64(0);
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x % -1 => 0
            return self.replace_int64(0);
        }
        if m.left_equals_right() {
            // x % x  => 0
            return self.replace_int64(0);
        }
        if m.is_foldable_int64_matcher() {
            // K % K => K  (K stands for arbitrary constants)
            return self.replace_int64(signed_mod64(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            let dividend = m.left().base.base.node();
            let divisor =
                abs_isize(*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()));
            if is_power_of_two_usize(divisor) {
                let mask = divisor.wrapping_sub(1);
                let zero = self.int64_constant(0);
                let d = Diamond::new(
                    self.graph(),
                    self.common(),
                    self.graph().new_node_with_2_nodes(self.machine().int64_less_than(), dividend, zero),
                    BranchHint::False,
                    BranchSemantics::Unspecified,
                );
                return AdvancedReducer::replace(d.phi(
                    MachineRepresentation::Word64,
                    self.int64_sub(zero, self.word64_and(self.int64_sub(zero, dividend), mask)),
                    self.word64_and(dividend, mask),
                ));
            } else {
                let quotient = self.int64_div(dividend, divisor as isize);
                rt::dcheck!(dividend == node.input_at(0));
                node.replace_input(1, self.int64_mul(quotient, self.int64_constant(divisor as isize)));
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().int64_sub());
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint32_mod(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 % x => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x % 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x % 1 => 0
            return self.replace_uint32(0);
        }
        if m.left_equals_right() {
            // x % x  => 0
            return self.replace_uint32(0);
        }
        if m.is_foldable() {
            // K % K => K  (K stands for arbitrary constants)
            return self.replace_uint32(unsigned_mod32(
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.right().base.has_resolved_value_2() {
            let dividend = m.left().base.base.node();
            let divisor = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
            if is_power_of_two_u32(divisor) {
                // x % 2^n => x & 2^n-1
                node.replace_input(
                    1,
                    self.uint32_constant(
                        (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()))
                            .wrapping_sub(1),
                    ),
                );
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().word32_and());
            } else {
                let quotient = self.uint32_div(dividend, divisor);
                rt::dcheck!(dividend == node.input_at(0));
                node.replace_input(1, self.int32_mul(quotient, self.uint32_constant(divisor)));
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().int32_sub());
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint64_mod(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Uint64BinopMatcher::construct(node));
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 % x => 0
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x % 0 => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // x % 1 => 0
            return self.replace_uint64(0);
        }
        if m.left_equals_right() {
            // x % x  => 0
            return self.replace_uint64(0);
        }
        if m.is_foldable_uint64_matcher() {
            // K % K => K  (K stands for arbitrary constants)
            return self.replace_uint64(unsigned_mod64(
                *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            let dividend = m.left().base.base.node();
            let divisor = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
            if is_power_of_two_usize(divisor) {
                // x % 2^n => x & 2^n-1
                node.replace_input(
                    1,
                    self.uint64_constant(
                        (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()))
                            .wrapping_sub(1),
                    ),
                );
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().word64_and());
            } else {
                let quotient = self.uint64_div(dividend, divisor);
                rt::dcheck!(dividend == node.input_at(0));
                node.replace_input(1, self.int64_mul(quotient, self.uint64_constant(divisor)));
                node.trim_input_count(2);
                NodeProperties::change_op(node, self.machine().int64_sub());
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_store(&self, node: Ptr<Node>) -> Reduction {
        let nm = NodeMatcher::new(node);
        // DCHECK(nm.is_store() || nm.is_unaligned_store());
        let rep: MachineRepresentation = if nm.is_store() {
            store_representation_of(node.op()).representation()
        } else {
            *unaligned_store_representation_of(node.op())
        };
        let value_input: i32 = 2;
        let value = node.input_at(value_input);
        match value.opcode() {
            IrOpcodeValue::Word32And => {
                rt::local!(m = Uint32BinopMatcher::construct(value));
                if m.right().base.has_resolved_value_2()
                    && ((matches!(rep, MachineRepresentation::Word8)
                        && (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &*m.right(),
                        ) & 0xFF)
                            == 0xFF)
                        || (matches!(rep, MachineRepresentation::Word16)
                            && (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*m.right(),
                            ) & 0xFFFF)
                                == 0xFFFF))
                {
                    node.replace_input(value_input, m.left().base.base.node());
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Word32Sar => {
                rt::local!(m = Int32BinopMatcher::construct(value));
                if m.left().base.base.is_word32_shl()
                    && ((matches!(rep, MachineRepresentation::Word8)
                        && m.right().is_in_range(Ptr::to(&mut 1), Ptr::to(&mut 24)))
                        || (matches!(rep, MachineRepresentation::Word16)
                            && m.right().is_in_range(Ptr::to(&mut 1), Ptr::to(&mut 16))))
                {
                    rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
                    if mleft
                        .right()
                        .is(ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()))
                    {
                        node.replace_input(value_input, mleft.left().base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_projection(&self, index: usize, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::Int32AddWithOverflow => {
                rt::dcheck!(index == 0 || index == 1);
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.is_foldable() {
                    let mut val: i32 = 0;
                    let ovf = signed_add_overflow32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
                        val.p(),
                    );
                    return self.replace_int32(if index == 0 { val } else { ovf as i32 });
                }
                if m.right().is(Ptr::to(&mut 0)) {
                    return AdvancedReducer::replace(if index == 0 {
                        m.left().base.base.node()
                    } else {
                        m.right().base.base.node()
                    });
                }
            }
            IrOpcodeValue::Int32SubWithOverflow => {
                rt::dcheck!(index == 0 || index == 1);
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.is_foldable() {
                    let mut val: i32 = 0;
                    let ovf = signed_sub_overflow32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
                        val.p(),
                    );
                    return self.replace_int32(if index == 0 { val } else { ovf as i32 });
                }
                if m.right().is(Ptr::to(&mut 0)) {
                    return AdvancedReducer::replace(if index == 0 {
                        m.left().base.base.node()
                    } else {
                        m.right().base.base.node()
                    });
                }
            }
            IrOpcodeValue::Int32MulWithOverflow => {
                rt::dcheck!(index == 0 || index == 1);
                rt::local!(m = Int32BinopMatcher::construct(node));
                if m.is_foldable() {
                    let mut val: i32 = 0;
                    let ovf = signed_mul_overflow32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
                        val.p(),
                    );
                    return self.replace_int32(if index == 0 { val } else { ovf as i32 });
                }
                if m.right().is(Ptr::to(&mut 0)) {
                    return AdvancedReducer::replace(m.right().base.base.node());
                }
                if m.right().is(Ptr::to(&mut 1)) {
                    return if index == 0 {
                        AdvancedReducer::replace(m.left().base.base.node())
                    } else {
                        self.replace_int32(0)
                    };
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }
}

/// Returns true if "value << shift >> shift == value". This can be interpreted
/// as "left shifting |value| by |shift| doesn't shift away significant bits".
/// Or, equivalently, "left shifting |value| by |shift| doesn't have signed
/// overflow".
pub unsafe fn can_revert_left_shift_with_right_shift_i32(value: i32, shift: i32) -> bool {
    if shift < 0 || shift >= 31 + 1 {
        // This shift would be UB in C++
        return false;
    }
    if ((value as u32).wrapping_shl(shift as u32) as i32).wrapping_shr(shift as u32) != value {
        return false;
    }
    true
}

pub unsafe fn can_revert_left_shift_with_right_shift_isize(value: isize, shift: isize) -> bool {
    if shift < 0 || shift >= (63i32 + 1) as isize {
        // This shift would be UB in C++
        return false;
    }
    if ((value as usize).wrapping_shl(shift as u32) as isize).wrapping_shr(shift as u32) != value {
        return false;
    }
    true
}

pub unsafe fn can_truncate(value: isize) -> bool { value >= i32::MIN as isize && value <= i32::MAX as isize }

impl MachineOperatorReducer {
    pub unsafe fn reduce_word32_comparisons(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Int32LessThan)
                || matches!(node.opcode(), IrOpcodeValue::Int32LessThanOrEqual)
                || matches!(node.opcode(), IrOpcodeValue::Uint32LessThan)
                || matches!(node.opcode(), IrOpcodeValue::Uint32LessThanOrEqual)
        );
        rt::local!(m = Int32BinopMatcher::construct(node));
        // (x >> K) < (y >> K) => x < y   if only zeros shifted out
        if m.left().base.base.op() == self.machine().word32_sar_shift_out_zeros()
            && m.right().base.base.op() == self.machine().word32_sar_shift_out_zeros()
        {
            rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
            rt::local!(mright = Int32BinopMatcher::construct(m.right().base.base.node()));
            if mleft.right().base.has_resolved_value_2()
                && mright
                    .right()
                    .is(ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mleft.right()))
            {
                node.replace_input(0, mleft.left().base.base.node());
                node.replace_input(1, mright.left().base.base.node());
                return Reducer::changed(node);
            }
        }
        // Simplifying (x >> n) <= k into x <= (k << n), with "k << n" being
        // computed here at compile time.
        if m.right().base.has_resolved_value_2()
            && m.left().base.base.op() == self.machine().word32_sar_shift_out_zeros()
            && m.left().base.base.node().use_count() == 1
        {
            let right =
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()) as u32;
            rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
            if mleft.right().base.has_resolved_value_2() {
                let shift =
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mleft.right());
                if can_revert_left_shift_with_right_shift_i32(right as i32, shift) {
                    node.replace_input(0, mleft.left().base.base.node());
                    node.replace_input(1, self.int32_constant(right.wrapping_shl(shift as u32) as i32));
                    return Reducer::changed(node);
                }
            }
        }
        // Simplifying k <= (x >> n) into (k << n) <= x, with "k << n" being
        // computed here at compile time.
        if m.left().base.has_resolved_value_2()
            && m.right().base.base.op() == self.machine().word32_sar_shift_out_zeros()
            && m.right().base.base.node().use_count() == 1
        {
            let left =
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()) as u32;
            rt::local!(mright = Int32BinopMatcher::construct(m.right().base.base.node()));
            if mright.right().base.has_resolved_value_2() {
                let shift =
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mright.right());
                if can_revert_left_shift_with_right_shift_i32(left as i32, shift) {
                    node.replace_input(0, self.int32_constant(left.wrapping_shl(shift as u32) as i32));
                    node.replace_input(1, mright.left().base.base.node());
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn map64_to32_comparison(&self, op: Ptr<Operator>, sign_extended: bool) -> Ptr<Operator> {
        match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
            Some(IrOpcodeValue::Int64LessThan) => {
                if sign_extended {
                    self.machine().int32_less_than()
                } else {
                    self.machine().uint32_less_than()
                }
            }
            Some(IrOpcodeValue::Int64LessThanOrEqual) => {
                if sign_extended {
                    self.machine().int32_less_than_or_equal()
                } else {
                    self.machine().uint32_less_than_or_equal()
                }
            }
            Some(IrOpcodeValue::Uint64LessThan) => self.machine().uint32_less_than(),
            Some(IrOpcodeValue::Uint64LessThanOrEqual) => self.machine().uint32_less_than_or_equal(),
            _ => unreachable!(),
        }
    }

    pub unsafe fn reduce_word64_comparisons(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Int64LessThan)
                || matches!(node.opcode(), IrOpcodeValue::Int64LessThanOrEqual)
                || matches!(node.opcode(), IrOpcodeValue::Uint64LessThan)
                || matches!(node.opcode(), IrOpcodeValue::Uint64LessThanOrEqual)
        );
        rt::local!(m = Int64BinopMatcher::construct(node));
        let mut sign_extended =
            m.left().base.base.is_change_int32_to_int64() && m.right().base.base.is_change_int32_to_int64();
        if sign_extended
            || (m.left().base.base.is_change_uint32_to_uint64() && m.right().base.base.is_change_uint32_to_uint64())
        {
            node.replace_input(0, NodeProperties::get_value_input(m.left().base.base.node(), 0));
            node.replace_input(1, NodeProperties::get_value_input(m.right().base.base.node(), 0));
            NodeProperties::change_op(node, self.map64_to32_comparison(node.op(), sign_extended));
            return Reducer::changed(node).followed_by(self.reduce(node));
        }
        // (x >> K) < (y >> K) => x < y   if only zeros shifted out
        // This is useful for Smi untagging, which results in such a shift.
        if m.left().base.base.op() == self.machine().word64_sar_shift_out_zeros()
            && m.right().base.base.op() == self.machine().word64_sar_shift_out_zeros()
        {
            rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
            rt::local!(mright = Int64BinopMatcher::construct(m.right().base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mleft.right())
                && mright
                    .right()
                    .is(ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mleft.right()))
            {
                node.replace_input(0, mleft.left().base.base.node());
                node.replace_input(1, mright.left().base.base.node());
                return Reducer::changed(node);
            }
        }
        // Simplifying (x >> n) <= k into x <= (k << n), with "k << n" being
        // computed here at compile time.
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right())
            && m.left().base.base.op() == self.machine().word64_sar_shift_out_zeros()
            && m.left().base.base.node().use_count() == 1
        {
            rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
            let right =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()) as usize;
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mleft.right()) {
                let shift =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mleft.right());
                if can_revert_left_shift_with_right_shift_isize(right as isize, shift) {
                    sign_extended = mleft.left().base.base.is_change_int32_to_int64();
                    let value = right.wrapping_shl(shift as u32);
                    // Reducing to 32-bit comparison when possible.
                    if (sign_extended || mleft.left().base.base.is_change_uint32_to_uint64())
                        && can_truncate(value as isize)
                    {
                        NodeProperties::change_op(node, self.map64_to32_comparison(node.op(), sign_extended));
                        node.replace_input(0, mleft.left().base.base.node().input_at(0));
                        node.replace_input(1, self.int32_constant(value as i32));
                        return Reducer::changed(node).followed_by(self.reduce(node));
                    }
                    node.replace_input(0, mleft.left().base.base.node());
                    node.replace_input(1, self.int64_constant(value as isize));
                    return Reducer::changed(node);
                }
            }
        }
        // Simplifying k <= (x >> n) into (k << n) <= x, with "k << n" being
        // computed here at compile time.
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.left())
            && m.right().base.base.op() == self.machine().word64_sar_shift_out_zeros()
            && m.right().base.base.node().use_count() == 1
        {
            let left =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()) as usize;
            rt::local!(mright = Int64BinopMatcher::construct(m.right().base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mright.right()) {
                let shift =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mright.right());
                if can_revert_left_shift_with_right_shift_isize(left as isize, shift) {
                    sign_extended = mright.left().base.base.is_change_int32_to_int64();
                    let value = left.wrapping_shl(shift as u32);
                    // Reducing to 32-bit comparison when possible.
                    if (sign_extended || mright.left().base.base.is_change_uint32_to_uint64())
                        && can_truncate(value as isize)
                    {
                        NodeProperties::change_op(node, self.map64_to32_comparison(node.op(), sign_extended));
                        node.replace_input(0, self.int32_constant(value as i32));
                        node.replace_input(1, mright.left().base.base.node().input_at(0));
                        return Reducer::changed(node).followed_by(self.reduce(node));
                    }
                    node.replace_input(0, self.int64_constant(value as isize));
                    node.replace_input(1, mright.left().base.base.node());
                    return Reducer::changed(node);
                }
            }
        }
        // If int64_constant(c) can be casted from an int32_constant:
        // -------------------------------------------------
        // int64_less_than(Int32ToInt64(a), int64_constant(c))
        // ====>
        // Int32LessThan(a,int32_constant(c))
        // -------------------------------------------------
        if matches!(node.opcode(), IrOpcodeValue::Int64LessThan)
            || matches!(node.opcode(), IrOpcodeValue::Int64LessThanOrEqual)
        {
            // int64_less_than(Int32ToInt64(a), int64_constant(c))
            if m.left().base.base.is_change_int32_to_int64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right())
            {
                let right_value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
                // int64_constant can be casted from an int32_constant
                if right_value == right_value as i32 as isize {
                    let new_op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::Int64LessThan) {
                        self.machine().int32_less_than()
                    } else {
                        self.machine().int32_less_than_or_equal()
                    };
                    NodeProperties::change_op(node, new_op);
                    node.replace_input(0, m.left().base.base.input_at(0));
                    node.replace_input(1, self.int32_constant(right_value as i32));
                    return Reducer::changed(node);
                } else if right_value < i32::MIN as isize {
                    // left > right always
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(0));
                    return Reducer::changed(node);
                } else if right_value > i32::MAX as isize {
                    // left < right always
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(1));
                    return Reducer::changed(node);
                }
            }
            // int64_less_than(int64_constant(c), Int32ToInt64(a))
            if m.right().base.base.is_change_int32_to_int64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.left())
            {
                let left_value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left());
                // int64_constant can be casted from an int32_constant
                if left_value == left_value as i32 as isize {
                    let new_op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::Int64LessThan) {
                        self.machine().int32_less_than()
                    } else {
                        self.machine().int32_less_than_or_equal()
                    };
                    NodeProperties::change_op(node, new_op);
                    node.replace_input(1, m.right().base.base.input_at(0));
                    node.replace_input(0, self.int32_constant(left_value as i32));
                    return Reducer::changed(node);
                } else if left_value < i32::MIN as isize {
                    // left < right always
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(1));
                    return Reducer::changed(node);
                } else if left_value > i32::MAX as isize {
                    // left > right always
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(0));
                    return Reducer::changed(node);
                }
            }
        }
        // If uint64_constant(c) can be casted from an uint32_constant:
        // -------------------------------------------------
        // uint64_less_than(Uint32ToInt64(a), uint64_constant(c))
        // ====>
        // Uint32LessThan(a,uint32_constant(c))
        // -------------------------------------------------
        if matches!(node.opcode(), IrOpcodeValue::Uint64LessThan)
            || matches!(node.opcode(), IrOpcodeValue::Uint64LessThanOrEqual)
        {
            // uint64_less_than(Uint32ToInt64(a), uint32_constant(c))
            if m.left().base.base.is_change_uint32_to_uint64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right())
            {
                let right_value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right())
                        as usize;
                // uint64_constant can be casted from an uint32_constant
                if right_value == right_value as u32 as usize {
                    let new_op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::Uint64LessThan) {
                        self.machine().uint32_less_than()
                    } else {
                        self.machine().uint32_less_than_or_equal()
                    };
                    NodeProperties::change_op(node, new_op);
                    node.replace_input(0, m.left().base.base.input_at(0));
                    node.replace_input(1, self.uint32_constant(right_value as u32));
                    return Reducer::changed(node);
                } else {
                    // left < right always
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(1));
                    return Reducer::changed(node);
                }
            }
            // uint64_less_than(uint64_constant(c), Uint32ToInt64(a))
            if m.right().base.base.is_change_uint32_to_uint64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.left())
            {
                let left_value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                        as usize;
                // uint64_constant can be casted from an uint32_constant
                if left_value == left_value as u32 as usize {
                    let new_op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::Uint64LessThan) {
                        self.machine().uint32_less_than()
                    } else {
                        self.machine().uint32_less_than_or_equal()
                    };
                    NodeProperties::change_op(node, new_op);
                    node.replace_input(1, m.right().base.base.input_at(0));
                    node.replace_input(0, self.uint32_constant(left_value as u32));
                    return Reducer::changed(node);
                } else {
                    // left > right always
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(0));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_shifts(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Word32Shl)
                || matches!(node.opcode(), IrOpcodeValue::Word32Shr)
                || matches!(node.opcode(), IrOpcodeValue::Word32Sar)
        );
        if self.machine().word32_shift_is_safe() {
            // Remove the explicit 'and' with 0x1F if the shift provided by the machine
            // instruction matches that required by JavaScript.
            rt::local!(m = Int32BinopMatcher::construct(node));
            if m.right().base.base.is_word32_and() {
                rt::local!(mright = Int32BinopMatcher::construct(m.right().base.base.node()));
                if mright.right().is(Ptr::to(&mut 0x1F)) {
                    node.replace_input(1, mright.left().base.base.node());
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_shl(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Word32Shl));
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x << 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K << K => K  (K stands for arbitrary constants)
            return self.replace_int32(shl_with_wraparound_i32(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left()),
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            ));
        }
        if m.right().is_in_range(Ptr::to(&mut 1), Ptr::to(&mut 31)) {
            if m.left().base.base.is_word32_sar() || m.left().base.base.is_word32_shr() {
                rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
                // If x >> K only shifted out zeros:
                // (x >> K) << L => x           if K == L
                // (x >> K) << L => x >> (K-L) if K > L
                // (x >> K) << L => x << (L-K)  if K < L
                // Since this is used for Smi untagging, we currently only need it for
                // signed shifts.
                if mleft.base.op() == self.machine().word32_sar_shift_out_zeros()
                    && mleft.right().is_in_range(Ptr::to(&mut 1), Ptr::to(&mut 31))
                {
                    let x = mleft.left().base.base.node();
                    let k = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        &*mleft.right(),
                    );
                    let l =
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
                    if k == l {
                        return AdvancedReducer::replace(x);
                    } else if k > l {
                        node.replace_input(0, x);
                        node.replace_input(1, self.uint32_constant(k.wrapping_sub(l) as u32));
                        NodeProperties::change_op(node, self.machine().word32_sar());
                        return Reducer::changed(node).followed_by(self.reduce_word32_sar(node));
                    } else {
                        rt::dcheck!(k < l);
                        node.replace_input(0, x);
                        node.replace_input(1, self.uint32_constant(l.wrapping_sub(k) as u32));
                        return Reducer::changed(node);
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if mleft
                    .right()
                    .is(ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()))
                {
                    node.replace_input(0, mleft.left().base.base.node());
                    node.replace_input(
                        1,
                        self.uint32_constant(u32::MAX.wrapping_shl(*ValueMatcher::<
                            i32,
                            { IrOpcodeValue::Int32Constant as u32 },
                        >::resolved_value_2(
                            &*m.right()
                        ) as u32)),
                    );
                    NodeProperties::change_op(node, self.machine().word32_and());
                    return Reducer::changed(node).followed_by(self.reduce_word32_and(node));
                }
            }
        }
        self.reduce_word32_shifts(node)
    }

    pub unsafe fn reduce_word64_shl(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Word64Shl));
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x << 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K << K => K  (K stands for arbitrary constants)
            return self.replace_int64(shl_with_wraparound_isize(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left()),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            ));
        }
        if m.right().is_in_range(Ptr::to(&mut 1), Ptr::to(&mut 63))
            && (m.left().base.base.is_word64_sar() || m.left().base.base.is_word64_shr())
        {
            rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
            // If x >> K only shifted out zeros:
            // (x >> K) << L => x           if K == L
            // (x >> K) << L => x >> (K-L) if K > L
            // (x >> K) << L => x << (L-K)  if K < L
            // Since this is used for Smi untagging, we currently only need it for
            // signed shifts.
            if mleft.base.op() == self.machine().word64_sar_shift_out_zeros()
                && mleft.right().is_in_range(Ptr::to(&mut 1), Ptr::to(&mut 63))
            {
                let x = mleft.left().base.base.node();
                let k =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mleft.right());
                let l = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
                if k == l {
                    return AdvancedReducer::replace(x);
                } else if k > l {
                    node.replace_input(0, x);
                    node.replace_input(1, self.uint64_constant(k.wrapping_sub(l) as usize));
                    NodeProperties::change_op(node, self.machine().word64_sar());
                    return Reducer::changed(node).followed_by(self.reduce_word64_sar(node));
                } else {
                    rt::dcheck!(k < l);
                    node.replace_input(0, x);
                    node.replace_input(1, self.uint64_constant(l.wrapping_sub(k) as usize));
                    return Reducer::changed(node);
                }
            }
            // (x >>> K) << K => x & ~(2^K - 1)
            // (x >> K) << K => x & ~(2^K - 1)
            if mleft
                .right()
                .is(ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()))
            {
                node.replace_input(0, mleft.left().base.base.node());
                node.replace_input(
                    1,
                    self.uint64_constant(usize::MAX.wrapping_shl(*ValueMatcher::<
                        isize,
                        { IrOpcodeValue::Int64Constant as u32 },
                    >::resolved_value(&*m.right())
                        as u32)),
                );
                NodeProperties::change_op(node, self.machine().word64_and());
                return Reducer::changed(node).followed_by(self.reduce_word64_and(node));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_shr(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x >>> 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K >>> K => K  (K stands for arbitrary constants)
            return self.replace_int32(
                (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    >> (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right())
                        & 31)) as i32,
            );
        }
        if m.left().base.base.is_word32_and() && m.right().base.has_resolved_value_2() {
            rt::local!(mleft = Uint32BinopMatcher::construct(m.left().base.base.node()));
            if mleft.right().base.has_resolved_value_2() {
                let shift =
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()) & 31;
                let mask =
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mleft.right());
                if mask >> shift == 0 {
                    // (m >>> s) == 0 implies ((x & m) >>> s) == 0
                    return self.replace_int32(0);
                }
            }
        }
        self.reduce_word32_shifts(node)
    }

    pub unsafe fn reduce_word64_shr(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Word64Shr));
        rt::local!(m = Uint64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x >>> 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_uint64_matcher() {
            // K >> K => K  (K stands for arbitrary constants)
            return self.replace_int64(
                (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    >> (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right())
                        & 63)) as isize,
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_sar(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x >> 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K >> K => K  (K stands for arbitrary constants)
            return self.replace_int32(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    >> (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right())
                        & 31),
            );
        }
        if m.left().base.base.is_word32_shl() {
            rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
            if NodeMatcher::is_comparison(&*mleft.left()) {
                if m.right().is(Ptr::to(&mut 31)) && mleft.right().is(Ptr::to(&mut 31)) {
                    // Comparison << 31 >> 31 => 0 - Comparison
                    node.replace_input(0, self.int32_constant(0));
                    node.replace_input(1, mleft.left().base.base.node());
                    NodeProperties::change_op(node, self.machine().int32_sub());
                    return Reducer::changed(node).followed_by(self.reduce_int32_sub(node));
                }
            } else if mleft.left().base.base.is_load() {
                let rep = load_representation_of(mleft.left().base.base.node().op());
                if m.right().is(Ptr::to(&mut 24)) && mleft.right().is(Ptr::to(&mut 24)) && rep.eq(MachineType::Int8()) {
                    // Load[kMachInt8] << 24 >> 24 => Load[kMachInt8]
                    return AdvancedReducer::replace(mleft.left().base.base.node());
                }
                if m.right().is(Ptr::to(&mut 16)) && mleft.right().is(Ptr::to(&mut 16)) && rep.eq(MachineType::Int16())
                {
                    // Load[kMachInt16] << 16 >> 16 => Load[kMachInt8]
                    return AdvancedReducer::replace(mleft.left().base.base.node());
                }
            }
        }
        self.reduce_word32_shifts(node)
    }

    pub unsafe fn reduce_word64_sar(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x >> 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            return self.replace_int64(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    >> (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right())
                        & 63),
            );
        }
        Reducer::no_change()
    }

    /// These reductions can be applied to operations of different word sizes.
    /// Use Word32Adapter or Word64Adapter to specialize for a particular one.
    pub unsafe fn reduce_word_n_and_word32_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word32Adapter::new(self.p());
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x & 0  => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x & -1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // (x + x) & 1 => 0
            let mut left = m.left().base.base.node();
            while matches!(left.opcode(), IrOpcodeValue::TruncateInt64ToInt32)
                || matches!(left.opcode(), IrOpcodeValue::ChangeInt32ToInt64)
                || matches!(left.opcode(), IrOpcodeValue::ChangeUint32ToUint64)
            {
                left = left.input_at(0);
            }
            if (matches!(left.opcode(), IrOpcodeValue::Int32Add) || matches!(left.opcode(), IrOpcodeValue::Int64Add))
                && left.input_at(0) == left.input_at(1)
            {
                return a.replace_int_n(0);
            }
        }
        if NodeMatcher::is_comparison(&*m.left()) && m.right().is(Ptr::to(&mut 1)) {
            // CMP & 1 => CMP
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K & K  => K  (K stands for arbitrary constants)
            return a.replace_int_n(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    & *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x & x => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if Word32Adapter::is_word_n_and_int32_matcher(*m.left()) && m.right().base.has_resolved_value_2() {
            rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
            if mleft.right().base.has_resolved_value_2() {
                // (x & K) & K => x & K
                node.replace_input(0, mleft.left().base.base.node());
                node.replace_input(
                    1,
                    a.int_n_constant(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right())
                            & *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*mleft.right(),
                            ),
                    ),
                );
                return Reducer::changed(node).followed_by(a.reduce_word_n_and(node));
            }
        }
        if m.right().is_negative_power_of2() {
            let mask = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
            let neg_mask = negate_with_wraparound(mask);
            if Word32Adapter::is_word_n_shl(*m.left()) {
                rt::local!(mleft = Uint32BinopMatcher::construct(m.left().base.base.node()));
                if mleft.right().base.has_resolved_value_2()
                    && (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mleft.right())
                        as usize
                        & (Word32Adapter::WORD_SIZE - 1))
                        >= count_trailing_zeros_i32(mask) as usize
                {
                    // (x << L) & (-1 << K) => x << L iff L >= K
                    return AdvancedReducer::replace(mleft.base.node());
                }
            } else if Word32Adapter::is_int_n_add(*m.left()) {
                rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
                if mleft.right().base.has_resolved_value_2()
                    && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        &*mleft.right(),
                    ) & mask)
                        == *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &*mleft.right(),
                        )
                {
                    // (x + (K << L)) & (-1 << L) => (x & (-1 << L)) + (K << L)
                    node.replace_input(0, a.word_n_and(mleft.left().base.base.node(), m.right().base.base.node()));
                    node.replace_input(1, mleft.right().base.base.node());
                    NodeProperties::change_op(node, a.int_n_add(self.machine()));
                    return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                }
                if Word32Adapter::is_int_n_mul(*mleft.left()) {
                    rt::local!(mleftleft = Int32BinopMatcher::construct(mleft.left().base.base.node()));
                    if mleftleft.right().is_multiple_of(neg_mask) {
                        // (y * (K << L) + x) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        node.replace_input(0, a.word_n_and(mleft.right().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftleft.base.node());
                        NodeProperties::change_op(node, a.int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
                if Word32Adapter::is_int_n_mul(*mleft.right()) {
                    rt::local!(mleftright = Int32BinopMatcher::construct(mleft.right().base.base.node()));
                    if mleftright.right().is_multiple_of(neg_mask) {
                        // (x + y * (K << L)) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        node.replace_input(0, a.word_n_and(mleft.left().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftright.base.node());
                        NodeProperties::change_op(node, a.int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
                if Word32Adapter::is_word_n_shl(*mleft.left()) {
                    rt::local!(mleftleft = Int32BinopMatcher::construct(mleft.left().base.base.node()));
                    if mleftleft.right().is(Ptr::to(&mut (count_trailing_zeros_i32(mask) as i32))) {
                        // (y << L + x) & (-1 << L) => (x & (-1 << L)) + y << L
                        node.replace_input(0, a.word_n_and(mleft.right().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftleft.base.node());
                        NodeProperties::change_op(node, a.int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
                if Word32Adapter::is_word_n_shl(*mleft.right()) {
                    rt::local!(mleftright = Int32BinopMatcher::construct(mleft.right().base.base.node()));
                    if mleftright.right().is(Ptr::to(&mut (count_trailing_zeros_i32(mask) as i32))) {
                        // (x + y << L) & (-1 << L) => (x & (-1 << L)) + y << L
                        node.replace_input(0, a.word_n_and(mleft.left().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftright.base.node());
                        NodeProperties::change_op(node, a.int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
            } else if Word32Adapter::is_int_n_mul(*m.left()) {
                rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
                if mleft.right().is_multiple_of(neg_mask) {
                    // (x * (K << L)) & (-1 << L) => x * (K << L)
                    return AdvancedReducer::replace(mleft.base.node());
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word_n_and_word64_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word64Adapter::new(self.p());
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x & 0  => 0
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x & -1 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut 1)) {
            // (x + x) & 1 => 0
            let mut left = m.left().base.base.node();
            while matches!(left.opcode(), IrOpcodeValue::TruncateInt64ToInt32)
                || matches!(left.opcode(), IrOpcodeValue::ChangeInt32ToInt64)
                || matches!(left.opcode(), IrOpcodeValue::ChangeUint32ToUint64)
            {
                left = left.input_at(0);
            }
            if (matches!(left.opcode(), IrOpcodeValue::Int32Add) || matches!(left.opcode(), IrOpcodeValue::Int64Add))
                && left.input_at(0) == left.input_at(1)
            {
                return a.replace_int_n(0);
            }
        }
        if NodeMatcher::is_comparison(&*m.left()) && m.right().is(Ptr::to(&mut 1)) {
            // CMP & 1 => CMP
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K & K  => K  (K stands for arbitrary constants)
            return a.replace_int_n(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    & *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x & x => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if Word64Adapter::is_word_n_and_int64_matcher(m.left())
            && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right())
        {
            rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mleft.right()) {
                // (x & K) & K => x & K
                node.replace_input(0, mleft.left().base.base.node());
                node.replace_input(
                    1,
                    a.int_n_constant(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right())
                            & *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                &*mleft.right(),
                            ),
                    ),
                );
                return Reducer::changed(node).followed_by(a.reduce_word_n_and(node));
            }
        }
        if m.right().is_negative_power_of2() {
            let mask = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
            let neg_mask = overflowing_math::negate_with_wraparound(mask);
            if Word64Adapter::is_word_n_shl(m.left()) {
                rt::local!(mleft = Uint64BinopMatcher::construct(m.left().base.base.node()));
                if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mleft.right())
                    && (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &*mleft.right(),
                    ) & (Word64Adapter::WORD_SIZE - 1))
                        >= count_trailing_zeros_isize(mask) as usize
                {
                    // (x << L) & (-1 << K) => x << L iff L >= K
                    return AdvancedReducer::replace(mleft.base.node());
                }
            } else if Word64Adapter::is_int_n_add(m.left()) {
                rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mleft.right())
                    && (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &*mleft.right(),
                    ) & mask)
                        == *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            &*mleft.right(),
                        )
                {
                    // (x + (K << L)) & (-1 << L) => (x & (-1 << L)) + (K << L)
                    node.replace_input(0, a.word_n_and(mleft.left().base.base.node(), m.right().base.base.node()));
                    node.replace_input(1, mleft.right().base.base.node());
                    NodeProperties::change_op(node, Word64Adapter::int_n_add(self.machine()));
                    return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                }
                if Word64Adapter::is_int_n_mul(mleft.left()) {
                    rt::local!(mleftleft = Int64BinopMatcher::construct(mleft.left().base.base.node()));
                    if mleftleft.right().is_multiple_of(neg_mask) {
                        // (y * (K << L) + x) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        node.replace_input(0, a.word_n_and(mleft.right().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftleft.base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
                if Word64Adapter::is_int_n_mul(mleft.right()) {
                    rt::local!(mleftright = Int64BinopMatcher::construct(mleft.right().base.base.node()));
                    if mleftright.right().is_multiple_of(neg_mask) {
                        // (x + y * (K << L)) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        node.replace_input(0, a.word_n_and(mleft.left().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftright.base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
                if Word64Adapter::is_word_n_shl(mleft.left()) {
                    rt::local!(mleftleft = Int64BinopMatcher::construct(mleft.left().base.base.node()));
                    if mleftleft.right().is(Ptr::to(&mut (count_trailing_zeros_isize(mask) as isize))) {
                        // (y << L + x) & (-1 << L) => (x & (-1 << L)) + y << L
                        node.replace_input(0, a.word_n_and(mleft.right().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftleft.base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
                if Word64Adapter::is_word_n_shl(mleft.right()) {
                    rt::local!(mleftright = Int64BinopMatcher::construct(mleft.right().base.base.node()));
                    if mleftright.right().is(Ptr::to(&mut (count_trailing_zeros_isize(mask) as isize))) {
                        // (x + y << L) & (-1 << L) => (x & (-1 << L)) + y << L
                        node.replace_input(0, a.word_n_and(mleft.left().base.base.node(), m.right().base.base.node()));
                        node.replace_input(1, mleftright.base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(self.machine()));
                        return Reducer::changed(node).followed_by(a.reduce_int_n_add(node));
                    }
                }
            } else if Word64Adapter::is_int_n_mul(m.left()) {
                rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
                if mleft.right().is_multiple_of(neg_mask) {
                    // (x * (K << L)) & (-1 << L) => x * (K << L)
                    return AdvancedReducer::replace(mleft.base.node());
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint_n_less_than_or_equal_word32_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word32Adapter::new(self.p());
        rt::local!(m = Uint32BinopMatcher::construct(node));
        let max_uint_n: u32 = u32::MAX;
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 <= x  =>  true
            return self.replace_bool(true);
        }
        if m.right().is(max_uint_n.p()) {
            // x <= M  =>  true
            return self.replace_bool(true);
        }
        if m.is_foldable() {
            // K <= K  =>  K  (K stands for arbitrary constants)
            return self.replace_bool(
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    <= *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x <= x  =>  true
            return self.replace_bool(true);
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x <= 0  =>  x == 0
            NodeProperties::change_op(node, Word32Adapter::word_n_equal(self.machine()));
            return Reducer::changed(node);
        }
        a.reduce_word_n_comparisons(node)
    }

    pub unsafe fn reduce_uint_n_less_than_or_equal_word64_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word64Adapter::new(self.p());
        rt::local!(m = Uint64BinopMatcher::construct(node));
        let max_uint_n: usize = usize::MAX;
        if m.left().is(Ptr::to(&mut 0)) {
            // 0 <= x  =>  true
            return self.replace_bool(true);
        }
        if m.right().is(max_uint_n.p()) {
            // x <= M  =>  true
            return self.replace_bool(true);
        }
        if m.is_foldable_uint64_matcher() {
            // K <= K  =>  K  (K stands for arbitrary constants)
            return self.replace_bool(
                *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    <= *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x <= x  =>  true
            return self.replace_bool(true);
        }
        if m.right().is(Ptr::to(&mut 0)) {
            // x <= 0  =>  x == 0
            NodeProperties::change_op(node, Word64Adapter::word_n_equal(self.machine()));
            return Reducer::changed(node);
        }
        a.reduce_word_n_comparisons(node)
    }
}

/// Represents an operation of the form `(source & mask) == masked_value`.
/// where each bit set in masked_value also has to be set in mask.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitfieldCheck {
    pub source: Ptr<Node>,
    pub mask: u32,
    pub masked_value: u32,
    pub truncate_from_64_bit: bool,
}

impl BitfieldCheck {
    #[inline]
    pub unsafe fn new(source: Ptr<Node>, mask: u32, masked_value: u32, truncate_from_64_bit: bool) -> Self {
        let this = Self { source, mask, masked_value, truncate_from_64_bit };
        check_eq_3!(masked_value & !mask, 0, c"masked_value & ~mask == 0");
        this
    }

    #[inline]
    pub unsafe fn detect(node: Ptr<Node>) -> OptionalBitfieldCheck {
        // There are two patterns to check for here:
        // 1. Single-bit checks: `(val >> shift) & 1`, where:
        //    - the shift may be omitted, and/or
        //    - the result may be truncated from 64 to 32
        // 2. Equality checks: `(val & mask) == expected`, where:
        //    - val may be truncated from 64 to 32 before masking (see
        //      ReduceWordEqualForConstantRhs)
        if matches!(node.opcode(), IrOpcodeValue::Word32Equal) {
            rt::local!(eq = Uint32BinopMatcher::construct(node));
            if eq.left().base.base.is_word32_and() {
                rt::local!(mand = Uint32BinopMatcher::construct(eq.left().base.base.node()));
                if mand.right().base.has_resolved_value_2() && eq.right().base.has_resolved_value_2() {
                    let mask =
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mand.right());
                    let masked_value =
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*eq.right());
                    if (masked_value & !mask) != 0 {
                        return OptionalBitfieldCheck::new();
                    }
                    if mand.left().base.base.is_truncate_int64_to_int32() {
                        return OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
                            NodeProperties::get_value_input(mand.left().base.base.node(), 0),
                            mask,
                            masked_value,
                            true,
                        )));
                    } else {
                        return OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
                            mand.left().base.base.node(),
                            mask,
                            masked_value,
                            false,
                        )));
                    }
                }
            }
        } else if matches!(node.opcode(), IrOpcodeValue::TruncateInt64ToInt32) {
            return Self::try_detect_shift_and_mask_one_bit_word64_adapter(NodeProperties::get_value_input(node, 0));
        } else {
            return Self::try_detect_shift_and_mask_one_bit_word32_adapter(node);
        }
        OptionalBitfieldCheck::new()
    }

    #[inline]
    pub unsafe fn try_combine(&self, other: Ptr<Self>) -> OptionalBitfieldCheck {
        if self.source != other.source || self.truncate_from_64_bit != other.truncate_from_64_bit {
            return OptionalBitfieldCheck::new();
        }
        let overlapping_bits = self.mask & other.mask;
        // It would be kind of strange to have any overlapping bits, but they can be
        // allowed as long as they don't require opposite values in the same
        // positions.
        if (self.masked_value & overlapping_bits) != (other.masked_value & overlapping_bits) {
            return OptionalBitfieldCheck::new();
        }
        OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
            self.source,
            self.mask | other.mask,
            self.masked_value | other.masked_value,
            self.truncate_from_64_bit,
        )))
    }

    #[inline]
    pub unsafe fn try_detect_shift_and_mask_one_bit_word32_adapter(node: Ptr<Node>) -> OptionalBitfieldCheck {
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        if Word32Adapter::is_word_n_and_node_matcher(NodeMatcher::new(node)) {
            rt::local!(mand = Int32BinopMatcher::construct(node));
            if mand.right().base.has_resolved_value_2()
                && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mand.right()) == 1
            {
                if Word32Adapter::is_word_n_shr::<i32>(*mand.left())
                    || Word32Adapter::is_word_n_sar::<i32>(*mand.left())
                {
                    rt::local!(shift = Uint32BinopMatcher::construct(mand.left().base.base.node()));
                    if shift.right().base.has_resolved_value_2()
                        && *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &*shift.right(),
                        ) < 32
                    {
                        let mask = 1i32.wrapping_shl(
                            *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                &*shift.right(),
                            ),
                        ) as u32;
                        return OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
                            shift.left().base.base.node(),
                            mask,
                            mask,
                            Word32Adapter::WORD_SIZE == 64,
                        )));
                    }
                }
                return OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
                    mand.left().base.base.node(),
                    1,
                    1,
                    Word32Adapter::WORD_SIZE == 64,
                )));
            }
        }
        OptionalBitfieldCheck::new()
    }

    #[inline]
    pub unsafe fn try_detect_shift_and_mask_one_bit_word64_adapter(node: Ptr<Node>) -> OptionalBitfieldCheck {
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        if Word64Adapter::is_word_n_and_node_matcher(NodeMatcher::new(node)) {
            rt::local!(mand = Int64BinopMatcher::construct(node));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mand.right())
                && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mand.right()) == 1
            {
                if Word64Adapter::is_word_n_shr::<isize>(mand.left())
                    || Word64Adapter::is_word_n_sar::<isize>(mand.left())
                {
                    rt::local!(shift = Uint64BinopMatcher::construct(mand.left().base.base.node()));
                    if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        &*shift.right(),
                    ) && *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &*shift.right(),
                    ) < 32
                    {
                        let mask = 1i32.wrapping_shl(
                            *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                &*shift.right(),
                            ) as u32,
                        ) as u32;
                        return OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
                            shift.left().base.base.node(),
                            mask,
                            mask,
                            Word64Adapter::WORD_SIZE == 64,
                        )));
                    }
                }
                return OptionalBitfieldCheck::from_value_2(Ptr::to(&mut Self::new(
                    mand.left().base.base.node(),
                    1,
                    1,
                    Word64Adapter::WORD_SIZE == 64,
                )));
            }
        }
        OptionalBitfieldCheck::new()
    }
}

impl MachineOperatorReducer {
    pub unsafe fn reduce_word32_and(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Word32And));
        let reduction = self.reduce_word_n_and_word32_adapter(node);
        if reduction.changed() {
            return reduction;
        }
        // Attempt to detect multiple bitfield checks from the same bitfield struct
        // and fold them into a single check.
        rt::local!(m = Int32BinopMatcher::construct(node));
        let right_bitfield = BitfieldCheck::detect(m.right().base.base.node());
        if right_bitfield.to_bool() {
            let left_bitfield = BitfieldCheck::detect(m.left().base.base.node());
            if left_bitfield.to_bool() {
                let combined_bitfield = left_bitfield.arrow_mut().try_combine(right_bitfield.deref_mut_2());
                if combined_bitfield.to_bool() {
                    let mut source = combined_bitfield.arrow_mut().source;
                    if combined_bitfield.arrow_mut().truncate_from_64_bit {
                        source = self.truncate_int64_to_int32(source);
                    }
                    node.replace_input(0, self.word32_and(source, combined_bitfield.arrow_mut().mask));
                    node.replace_input(1, self.int32_constant(combined_bitfield.arrow_mut().masked_value as i32));
                    NodeProperties::change_op(node, self.machine().word32_equal());
                    return Reducer::changed(node).followed_by(self.reduce_word32_equal(node));
                }
            }
        }
        Reducer::no_change()
    }

    // DCHECK_EQ(IrOpcode::Word64And, node->opcode());
    pub unsafe fn reduce_word64_and(&self, node: Ptr<Node>) -> Reduction { self.reduce_word_n_and_word64_adapter(node) }

    pub unsafe fn try_match_word32_ror(&self, node: Ptr<Node>) -> Reduction {
        // Recognize rotation, we are matching and transforming as follows:
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if y & 31 != 0
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if y & 31 != 0
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // multiples of 32.

        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Word32Or) || matches!(node.opcode(), IrOpcodeValue::Word32Xor)
        );
        rt::local!(m = Int32BinopMatcher::construct(node));
        let shl: Ptr<Node>;
        let shr: Ptr<Node>;
        if m.left().base.base.is_word32_shl() && m.right().base.base.is_word32_shr() {
            shl = m.left().base.base.node();
            shr = m.right().base.base.node();
        } else if m.left().base.base.is_word32_shr() && m.right().base.base.is_word32_shl() {
            shl = m.right().base.base.node();
            shr = m.left().base.base.node();
        } else {
            return Reducer::no_change();
        }
        rt::local!(mshl = Int32BinopMatcher::construct(shl));
        rt::local!(mshr = Int32BinopMatcher::construct(shr));
        if mshl.left().base.base.node() != mshr.left().base.base.node() {
            return Reducer::no_change();
        }
        if mshl.right().base.has_resolved_value_2() && mshr.right().base.has_resolved_value_2() {
            // Case where y is a constant.
            if (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mshl.right()))
                .wrapping_add(*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    &*mshr.right(),
                ))
                != 32
            {
                return Reducer::no_change();
            }
            if matches!(node.opcode(), IrOpcodeValue::Word32Xor)
                && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mshl.right())
                    & 31)
                    == 0
            {
                return Reducer::no_change();
            }
        } else {
            let sub: Ptr<Node>;
            let y: Ptr<Node>;
            if mshl.right().base.base.is_int32_sub() {
                sub = mshl.right().base.base.node();
                y = mshr.right().base.base.node();
            } else if mshr.right().base.base.is_int32_sub() {
                sub = mshr.right().base.base.node();
                y = mshl.right().base.base.node();
            } else {
                return Reducer::no_change();
            }
            rt::local!(msub = Int32BinopMatcher::construct(sub));
            if !msub.left().is(Ptr::to(&mut 32)) || msub.right().base.base.node() != y {
                return Reducer::no_change();
            }
            if matches!(node.opcode(), IrOpcodeValue::Word32Xor) {
                // Can't guarantee y & 31 != 0.
                return Reducer::no_change();
            }
        }
        node.replace_input(0, mshl.left().base.base.node());
        node.replace_input(1, mshr.right().base.base.node());
        NodeProperties::change_op(node, self.machine().word32_ror());
        Reducer::changed(node)
    }

    pub unsafe fn reduce_word_n_or_word32_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word32Adapter::new(self.p());
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x | 0  => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x | -1 => -1
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.is_foldable() {
            // K | K  => K  (K stands for arbitrary constants)
            return a.replace_int_n(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    | *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x | x => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
        // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
        if m.right().base.has_resolved_value_2() {
            if Word32Adapter::is_word_n_and_int32_matcher(*m.left()) {
                rt::local!(mand = Int32BinopMatcher::construct(m.left().base.base.node()));
                if mand.right().base.has_resolved_value_2() {
                    if (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right())
                        | *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &*mand.right(),
                        ))
                        == -1
                    {
                        node.replace_input(0, mand.left().base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
        }
        a.try_match_word_n_ror(node)
    }

    pub unsafe fn reduce_word_n_or_word64_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word64Adapter::new(self.p());
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x | 0  => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.right().is(Ptr::to(&mut -1)) {
            // x | -1 => -1
            return AdvancedReducer::replace(m.right().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K | K  => K  (K stands for arbitrary constants)
            return a.replace_int_n(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    | *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x | x => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
        // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            if Word64Adapter::is_word_n_and_int64_matcher(m.left()) {
                rt::local!(mand = Int64BinopMatcher::construct(m.left().base.base.node()));
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mand.right()) {
                    if (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right())
                        | *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            &*mand.right(),
                        ))
                        == -1
                    {
                        node.replace_input(0, mand.left().base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
        }
        a.try_match_word_n_ror(node)
    }

    // DCHECK_EQ(IrOpcode::Word32Or, node->opcode());
    pub unsafe fn reduce_word32_or(&self, node: Ptr<Node>) -> Reduction { self.reduce_word_n_or_word32_adapter(node) }

    // DCHECK_EQ(IrOpcode::Word64Or, node->opcode());
    pub unsafe fn reduce_word64_or(&self, node: Ptr<Node>) -> Reduction { self.reduce_word_n_or_word64_adapter(node) }

    pub unsafe fn reduce_word_n_xor_word32_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word32Adapter::new(self.p());
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x ^ 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable() {
            // K ^ K => K  (K stands for arbitrary constants)
            return a.replace_int_n(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    ^ *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x ^ x => 0
            return AdvancedReducer::replace(a.int_n_constant(0));
        }
        if Word32Adapter::is_word_n_xor(*m.left()) && m.right().is(Ptr::to(&mut -1)) {
            rt::local!(mleft = Int32BinopMatcher::construct(m.left().base.base.node()));
            if mleft.right().is(Ptr::to(&mut -1)) {
                // (x ^ -1) ^ -1 => x
                return AdvancedReducer::replace(mleft.left().base.base.node());
            }
        }
        a.try_match_word_n_ror(node)
    }

    pub unsafe fn reduce_word_n_xor_word64_adapter(&self, node: Ptr<Node>) -> Reduction {
        let a = Word64Adapter::new(self.p());
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.right().is(Ptr::to(&mut 0)) {
            // x ^ 0 => x
            return AdvancedReducer::replace(m.left().base.base.node());
        }
        if m.is_foldable_int64_matcher() {
            // K ^ K => K  (K stands for arbitrary constants)
            return a.replace_int_n(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    ^ *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            );
        }
        if m.left_equals_right() {
            // x ^ x => 0
            return AdvancedReducer::replace(a.int_n_constant(0));
        }
        if Word64Adapter::is_word_n_xor(m.left()) && m.right().is(Ptr::to(&mut -1)) {
            rt::local!(mleft = Int64BinopMatcher::construct(m.left().base.base.node()));
            if mleft.right().is(Ptr::to(&mut -1)) {
                // (x ^ -1) ^ -1 => x
                return AdvancedReducer::replace(mleft.left().base.base.node());
            }
        }
        a.try_match_word_n_ror(node)
    }

    pub unsafe fn reduce_word32_xor(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Word32Xor));
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.right().base.base.is_word32_equal() && m.left().is(Ptr::to(&mut 1)) {
            return AdvancedReducer::replace(self.word32_equal(m.right().base.base.node(), self.int32_constant(0)));
        }
        self.reduce_word_n_xor_word32_adapter(node)
    }

    // DCHECK_EQ(IrOpcode::Word64Xor, node->opcode());
    pub unsafe fn reduce_word64_xor(&self, node: Ptr<Node>) -> Reduction { self.reduce_word_n_xor_word64_adapter(node) }

    pub unsafe fn reduce_word32_equal(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int32BinopMatcher::construct(node));
        if m.is_foldable() {
            // K == K => K  (K stands for arbitrary constants)
            return self.replace_bool(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.left())
                    == *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()),
            );
        }
        if m.left().base.base.is_int32_sub() && m.right().is(Ptr::to(&mut 0)) {
            // x - y == 0 => x == y
            rt::local!(msub = Int32BinopMatcher::construct(m.left().base.base.node()));
            node.replace_input(0, msub.left().base.base.node());
            node.replace_input(1, msub.right().base.base.node());
            return Reducer::changed(node);
        }
        // TODO(turbofan): fold HeapConstant, ExternalReference, pointer compares
        if m.left_equals_right() {
            // x == x => true
            return self.replace_bool(true);
        }
        if m.right().base.has_resolved_value_2() {
            let replacements = optional::<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>::new();
            if m.left().base.base.is_truncate_int64_to_int32() {
                replacements.assign_move(Ptr::to(&mut self.reduce_word_equal_for_constant_rhs_word64_adapter_u32(
                    NodeProperties::get_value_input(m.left().base.base.node(), 0),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()) as u32,
                )));
            } else {
                replacements.assign_move(Ptr::to(&mut self.reduce_word_equal_for_constant_rhs_word32_adapter(
                    m.left().base.base.node(),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right()) as u32,
                )));
            }
            if replacements.to_bool() {
                node.replace_input(0, replacements.arrow_mut().first);
                node.replace_input(1, self.uint32_constant(replacements.arrow_mut().second));
                return Reducer::changed(node);
            }
            // Simplifying (x+k1)==k2 into x==k2-k1.
            if m.left().base.base.is_int32_add() && m.right().base.base.is_int32_constant() {
                rt::local!(
                    Int32AddMatcher,
                    m_add = Int32AddMatcher::construct::<
                        { Int32AddMatcher::SUB_OPCODE as u32 },
                        { Int32AddMatcher::ADD_OPCODE as u32 },
                    >(m.left().base.base.node())
                );
                if Int32BinopMatcher::right(&*m_add).base.base.is_int32_constant() {
                    let lte_right =
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
                    let add_right = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        &*Int32BinopMatcher::right(&*m_add),
                    );
                    // No need to consider overflow in this condition (==).
                    node.replace_input(0, Int32BinopMatcher::left(&*m_add).base.base.node());
                    node.replace_input(1, self.int32_constant(lte_right.wrapping_sub(add_right)));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word64_equal(&self, node: Ptr<Node>) -> Reduction {
        rt::local!(m = Int64BinopMatcher::construct(node));
        if m.is_foldable_int64_matcher() {
            // K == K => K  (K stands for arbitrary constants)
            return self.replace_bool(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.left())
                    == *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()),
            );
        }
        if m.left().base.base.is_int64_sub() && m.right().is(Ptr::to(&mut 0)) {
            // x - y == 0 => x == y
            rt::local!(msub = Int64BinopMatcher::construct(m.left().base.base.node()));
            node.replace_input(0, msub.left().base.base.node());
            node.replace_input(1, msub.right().base.base.node());
            return Reducer::changed(node);
        }
        // TODO(turbofan): fold HeapConstant, ExternalReference, pointer compares
        if m.left_equals_right() {
            // x == x => true
            return self.replace_bool(true);
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
            let replacements = self.reduce_word_equal_for_constant_rhs_word64_adapter_usize(
                m.left().base.base.node(),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right()) as usize,
            );
            if replacements.to_bool() {
                node.replace_input(0, replacements.arrow_mut().first);
                node.replace_input(1, self.uint64_constant(replacements.arrow_mut().second));
                return Reducer::changed(node);
            }
            // Simplifying (x+k1)==k2 into x==k2-k1.
            if m.left().base.base.is_int64_add() && m.right().base.base.is_int64_constant() {
                rt::local!(
                    Int64AddMatcher,
                    m_add = Int64AddMatcher::construct::<
                        { Int64AddMatcher::SUB_OPCODE as u32 },
                        { Int64AddMatcher::ADD_OPCODE as u32 },
                    >(m.left().base.base.node())
                );
                if Int64BinopMatcher::right(&*m_add).base.base.is_int64_constant() {
                    let lte_right =
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
                    let add_right = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &*Int64BinopMatcher::right(&*m_add),
                    );
                    // No need to consider overflow in this condition (==).
                    node.replace_input(0, Int64BinopMatcher::left(&*m_add).base.base.node());
                    node.replace_input(1, self.int64_constant(lte_right.wrapping_sub(add_right)));
                    return Reducer::changed(node);
                }
            }
            // If int64_constant(c) can be casted from an int32_constant:
            // -------------------------------------------------
            // word64_equal(Int32ToInt64(a), int64_constant(c))
            // ====>
            // word32_equal(a,int32_constant(c))
            // -------------------------------------------------
            if m.left().base.base.is_change_int32_to_int64() {
                let right_value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
                // int64_constant can be casted from an int32_constant
                if right_value == right_value as i32 as isize {
                    NodeProperties::change_op(node, self.machine().word32_equal());
                    node.replace_input(0, m.left().base.base.input_at(0));
                    node.replace_input(1, self.int32_constant(right_value as i32));
                    return Reducer::changed(node);
                } else {
                    // Always false, change node op to zero(false).
                    node.trim_input_count(0);
                    NodeProperties::change_op(node, self.common().int32_constant(0));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_float64_insert_low_word32(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Float64InsertLowWord32));
        let mlhs = Float64Matcher::new(node.input_at(0));
        let mrhs = Uint32Matcher::new(node.input_at(1));
        if mlhs.has_resolved_value() && mrhs.base.has_resolved_value_2() {
            return self.replace_float64(bit_cast::<f64, _>(Ptr::to(
                &mut ((bit_cast::<usize, _>(mlhs.resolved_value()) & 0xFFFFFFFF00000000)
                    | *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&mrhs) as usize),
            )));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_float64_insert_high_word32(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Float64InsertHighWord32));
        let mlhs = Float64Matcher::new(node.input_at(0));
        let mrhs = Uint32Matcher::new(node.input_at(1));
        if mlhs.has_resolved_value() && mrhs.base.has_resolved_value_2() {
            return self.replace_float64(bit_cast::<f64, _>(Ptr::to(
                &mut ((bit_cast::<usize, _>(mlhs.resolved_value()) & 0xFFFFFFFF)
                    | ((*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&mrhs)
                        as usize)
                        << 32)),
            )));
        }
        Reducer::no_change()
    }
}

pub unsafe fn is_float64_representable_as_float32(m: Ptr<Float64Matcher>) -> bool {
    if m.has_resolved_value() {
        let v = m.scalar_value();
        return double_to_float32(v) as f64 == v;
    }
    false
}

impl MachineOperatorReducer {
    pub unsafe fn reduce_float64_compare(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Float64Equal)
                || matches!(node.opcode(), IrOpcodeValue::Float64LessThan)
                || matches!(node.opcode(), IrOpcodeValue::Float64LessThanOrEqual)
        );
        rt::local!(m = Float64BinopMatcher::construct(node));
        if m.is_foldable() {
            match node.opcode() {
                IrOpcodeValue::Float64Equal => {
                    return self.replace_bool(m.left().scalar_value() == m.right().scalar_value());
                }
                IrOpcodeValue::Float64LessThan => {
                    return self.replace_bool(m.left().scalar_value() < m.right().scalar_value());
                }
                IrOpcodeValue::Float64LessThanOrEqual => {
                    return self.replace_bool(m.left().scalar_value() <= m.right().scalar_value());
                }
                _ => {
                    unreachable!();
                }
            }
        } else if (m.left().is_change_float32_to_float64() && m.right().is_change_float32_to_float64())
            || (m.left().is_change_float32_to_float64() && is_float64_representable_as_float32(m.right()))
            || (is_float64_representable_as_float32(m.left()) && m.right().is_change_float32_to_float64())
        {
            // As all Float32 values have an exact representation in Float64, comparing
            // two Float64 values both converted from Float32 is equivalent to comparing
            // the original Float32s, so we can ignore the conversions. We can also
            // reduce comparisons of converted Float64 values against constants that
            // can be represented exactly as Float32.
            match node.opcode() {
                IrOpcodeValue::Float64Equal => {
                    NodeProperties::change_op(node, self.machine().float32_equal());
                }
                IrOpcodeValue::Float64LessThan => {
                    NodeProperties::change_op(node, self.machine().float32_less_than());
                }
                IrOpcodeValue::Float64LessThanOrEqual => {
                    NodeProperties::change_op(node, self.machine().float32_less_than_or_equal());
                }
                _ => {
                    unreachable!();
                }
            }
            node.replace_input(
                0,
                if m.left().has_resolved_value() {
                    self.float32_constant(m.left().scalar_value() as f32)
                } else {
                    m.left().input_at(0)
                },
            );
            node.replace_input(
                1,
                if m.right().has_resolved_value() {
                    self.float32_constant(m.right().scalar_value() as f32)
                } else {
                    m.right().input_at(0)
                },
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_float64_round_down(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Float64RoundDown));
        let m = Float64Matcher::new(node.input_at(0));
        if m.has_resolved_value() {
            return self.replace_float64(rt::math::floor(m.scalar_value()));
        }
        Reducer::no_change()
    }
}

/// Returns true if |node| is a constant whose value is 0.
pub unsafe fn is_zero(node: Ptr<Node>) -> bool {
    match node.opcode() {
        IrOpcodeValue::Int32Constant => {
            let m = Int32Matcher::new(node);
            return m.is(Ptr::to(&mut 0));
        }
        IrOpcodeValue::Int64Constant => {
            let m = Int64Matcher::new(node);
            return m.is(Ptr::to(&mut 0));
        }
        _ => {}
    }
    false
}

/// If |node| is of the form "x == 0", then return "x" (in order to remove the
/// "== 0" part).
pub unsafe fn try_get_inverted_condition(cond: Ptr<Node>) -> optional_2<Ptr<Node>> {
    if matches!(cond.opcode(), IrOpcodeValue::Word32Equal) {
        rt::local!(m = Int32BinopMatcher::construct(cond));
        if is_zero(m.right().base.base.node()) {
            return optional_2::from_value(m.left().base.base.node());
        }
    }
    optional_2::from_nullopt_t(NULLOPT)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedCondition {
    pub condition: Ptr<Node>,
    pub is_inverted: bool,
}

/// Tries to simplifies |cond| by removing all top-level "== 0". Everytime such a
/// construction is removed, the meaning of the comparison is inverted. This is
/// recorded by the variable |is_inverted| throughout this function, and returned
/// at the end. If |is_inverted| is true at the end, the caller should invert the
/// if/else branches following the comparison.
pub unsafe fn try_simplify_compare_zero(mut cond: Ptr<Node>) -> optional_3<SimplifiedCondition> {
    let mut is_inverted = false;
    let mut changed = false;
    let mut new_cond = optional_2::<Ptr<Node>>::new();
    while ({
        new_cond = try_get_inverted_condition(cond);
        new_cond.p()
    })
    .has_value()
    {
        cond = *new_cond.deref_mut();
        is_inverted = !is_inverted;
        changed = true;
    }
    if changed {
        optional_3::from_value(SimplifiedCondition { condition: cond, is_inverted })
    } else {
        optional_3::<SimplifiedCondition>::new()
    }
}

/// Remove word_equal after WordAnd if it aims to test a bit.
/// For Example:
/// ------------------------
/// 691:  Int32Constant[8]
/// 1857: Word32And(1838,691)
/// 1858: Word32Equal(1857,691)
/// 1859: Branch(1858,2141)
/// ======>
/// 691:  Int32Constant[8]
/// 1857: Word32And(1838,691)
/// 1859: Branch(1857,2141)
/// ------------------------
///
/// Assembly code:
/// ------------------------
/// andl r9,0x8
/// cmpb r9l,0x8
/// jz 0x7f242017bf3c
/// ======>
/// testb r9,0x8
/// jnz 0x7f56c017be2e
/// ------------------------
pub unsafe fn try_simplify_compare_for_test_bit(cond: Ptr<Node>) -> Ptr<Node> {
    if !matches!(cond.opcode(), IrOpcodeValue::Word32Equal) {
        return Ptr::null();
    }
    let word_equal_left = cond.input_at(0);
    let word_equal_right = cond.input_at(1);
    if !matches!(word_equal_left.opcode(), IrOpcodeValue::Word32And)
        || !matches!(word_equal_right.opcode(), IrOpcodeValue::Int32Constant)
    {
        return Ptr::null();
    }
    let word_and_right = word_equal_left.input_at(1);
    if !matches!(word_and_right.opcode(), IrOpcodeValue::Int32Constant) {
        return Ptr::null();
    }
    let a = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(word_and_right.op());
    let b = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(word_equal_right.op());
    if a != b || !is_power_of_two_i32(a) {
        return Ptr::null();
    }
    rt::dcheck!(matches!(word_equal_left.opcode(), IrOpcodeValue::Word32And));
    word_equal_left
}

impl MachineOperatorReducer {
    /// Helper for simplify_branch; swaps the if/else of a branch.
    pub unsafe fn swap_branches(&self, node: Ptr<Node>) {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::Branch));
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            match use_.opcode() {
                IrOpcodeValue::IfTrue => {
                    NodeProperties::change_op(use_, self.common().if_false());
                }
                IrOpcodeValue::IfFalse => {
                    NodeProperties::change_op(use_, self.common().if_true());
                }
                _ => {
                    unreachable!();
                }
            }
            begin.inc();
        }
        NodeProperties::change_op(
            node,
            self.common().branch(negate_branch_hint(branch_hint_of(node.op())), BranchSemantics::Unspecified),
        );
    }

    /// Tries to simplify "if(x == 0)" by removing the "== 0" and inverting
    /// branches.
    /// If |node| is a branch, removes all top-level 32-bit "== 0" from |node|.
    pub unsafe fn simplify_branch(&self, node: Ptr<Node>) -> Reduction {
        let cond = node.input_at(0);
        let simplified = try_simplify_compare_zero(cond);
        if simplified.to_bool_2() {
            node.replace_input(0, simplified.arrow_mut_2().condition);
            if simplified.arrow_mut_2().is_inverted {
                match node.opcode() {
                    IrOpcodeValue::Branch => {
                        self.swap_branches(node);
                    }
                    IrOpcodeValue::TrapIf => {
                        let has_frame_state = node.op().value_input_count() > 1;
                        NodeProperties::change_op(
                            node,
                            self.common().trap_unless(trap_id_of(node.op()), has_frame_state),
                        );
                    }
                    IrOpcodeValue::TrapUnless => {
                        let has_frame_state = node.op().value_input_count() > 1;
                        NodeProperties::change_op(node, self.common().trap_if(trap_id_of(node.op()), has_frame_state));
                    }
                    IrOpcodeValue::DeoptimizeIf => {
                        let p = *deoptimize_parameters_of(node.op());
                        NodeProperties::change_op(node, self.common().deoptimize_unless(p.reason(), p.feedback()));
                    }
                    IrOpcodeValue::DeoptimizeUnless => {
                        let p = *deoptimize_parameters_of(node.op());
                        NodeProperties::change_op(node, self.common().deoptimize_if(p.reason(), p.feedback()));
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            return Reducer::changed(node);
        } else {
            let new_cond = try_simplify_compare_for_test_bit(cond);
            if !new_cond.is_null() {
                node.replace_input(0, new_cond);
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_conditional(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::Branch)
                || matches!(node.opcode(), IrOpcodeValue::DeoptimizeIf)
                || matches!(node.opcode(), IrOpcodeValue::DeoptimizeUnless)
                || matches!(node.opcode(), IrOpcodeValue::TrapIf)
                || matches!(node.opcode(), IrOpcodeValue::TrapUnless)
        );
        // This reducer only applies operator reductions to the branch condition.
        // Reductions involving control flow happen elsewhere. Non-zero inputs are
        // considered true in all conditional ops.
        let condition = NodeMatcher::new(NodeProperties::get_value_input(node, 0));
        let mut reduction = Reducer::no_change();
        if condition.is_truncate_int64_to_int32() {
            let replacement = self.reduce_conditional_n::<Word64Adapter>(condition.node());
            if replacement.to_bool() {
                NodeProperties::replace_value_input(node, *replacement.deref_mut(), 0);
                reduction = Reducer::changed(node);
            }
        } else {
            let replacement = self.reduce_conditional_n::<Word32Adapter>(node);
            if replacement.to_bool() {
                NodeProperties::replace_value_input(node, *replacement.deref_mut(), 0);
                reduction = Reducer::changed(node);
            }
        }
        reduction.followed_by(self.simplify_branch(node))
    }

    /// Helper for reduce_conditional. Does not perform the actual reduction; just
    /// returns a new Node that could be used as the input to the condition.
    pub unsafe fn reduce_conditional_n<WordNAdapter: Copy>(&self, node: Ptr<Node>) -> optional_2<Ptr<Node>>
    where
        Self: ReduceWordEqualForConstantRhs<WordNAdapter>,
    {
        let condition = NodeMatcher::new(NodeProperties::get_value_input(node, 0));
        // Branch conditions are 32-bit comparisons against zero, so they are the
        // opposite of a 32-bit `x == 0` node. To avoid repetition, we can reuse logic
        // for word32_equal: if `x == 0` can reduce to `y == 0`, then branch(x) can
        // reduce to branch(y).
        let replacements = <Self as ReduceWordEqualForConstantRhs<WordNAdapter>>::reduce_word_equal_for_constant_rhs(
            self,
            condition.node(),
            0,
        );
        if replacements.to_bool() && replacements.arrow_mut().second == 0 {
            return optional_2::from_value_2(replacements.arrow_mut().first);
        }
        optional_2::new()
    }
}

pub trait ReduceWordEqualForConstantRhs<WordNAdapter>: Sized {
    unsafe fn reduce_word_equal_for_constant_rhs(
        &self,
        lhs: Ptr<Node>,
        rhs: u32,
    ) -> optional<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>;
}

impl MachineOperatorReducer {
    /// Helper for finding a reduced equality condition. Does not perform the
    /// actual reduction; just returns a new pair that could be compared for the
    /// same outcome. uintN_t corresponds to the size of the Equal operator, and
    /// thus the size of rhs. While the size of the WordNAdaptor corresponds to the
    /// size of lhs, with the sizes being different for
    /// word32_equal(truncate_int64_to_int32(lhs), rhs).
    pub unsafe fn reduce_word_equal_for_constant_rhs_word32_adapter(
        &self,
        lhs: Ptr<Node>,
        rhs: u32,
    ) -> optional<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32> {
        if Word32Adapter::is_word_n_and_node_matcher(NodeMatcher::new(lhs)) {
            rt::local!(mand = Uint32BinopMatcher::construct(lhs));
            if (Word32Adapter::is_word_n_shr::<u32>(*mand.left()) || Word32Adapter::is_word_n_sar::<u32>(*mand.left()))
                && mand.right().base.has_resolved_value_2()
            {
                rt::local!(mshift = Uint32BinopMatcher::construct(mand.left().base.base.node()));
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if mshift.right().base.has_resolved_value_2() {
                    let shift_bits = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        &*mshift.right(),
                    );
                    let mask =
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mand.right());
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= count_leading_zeros_u32(mask)
                        && shift_bits <= count_leading_zeros_u32(rhs)
                        && mask.wrapping_shl(shift_bits) <= u32::MAX
                    {
                        let mut new_input = mshift.left().base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits);
                        let new_rhs = rhs.wrapping_shl(shift_bits);
                        if Word32Adapter::WORD_SIZE == 64 {
                            // We can truncate before performing the And.
                            new_input = self.truncate_int64_to_int32(new_input);
                            return optional::<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>::from_value(make_pair::<
                                Ptr<Node>,
                                Ptr<u32>,
                                _,
                                _,
                                Ptr<Node>,
                                u32,
                            >(
                                self.word32_and(new_input, new_mask),
                                new_rhs,
                            ));
                        } else {
                            let a = Word32Adapter::new(self.p());
                            return optional::<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>::from_value(make_pair::<
                                Ptr<Node>,
                                Ptr<u32>,
                                _,
                                _,
                                Ptr<Node>,
                                u32,
                            >(
                                a.word_n_and(new_input, a.uint_n_constant(new_mask)),
                                new_rhs,
                            ));
                        }
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        if Word32Adapter::is_word_n_sar_shift_out_zeros(lhs.op()) && lhs.use_count() == 1 {
            rt::local!(mshift = Uint32BinopMatcher::construct(lhs));
            if mshift.right().base.has_resolved_value_2() {
                let shift =
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*mshift.right())
                        as i32;
                if can_revert_left_shift_with_right_shift_i32(rhs as i32, shift) {
                    return optional::<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>::from_value(make_pair::<
                        Ptr<Node>,
                        u32,
                        _,
                        _,
                        Ptr<Node>,
                        u32,
                    >(
                        mshift.left().base.base.node(),
                        rhs.wrapping_shl(shift as u32),
                    ));
                }
            }
        }
        optional::new()
    }

    pub unsafe fn reduce_word_equal_for_constant_rhs_word64_adapter_u32(
        &self,
        lhs: Ptr<Node>,
        rhs: u32,
    ) -> optional<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32> {
        if Word64Adapter::is_word_n_and_node_matcher(NodeMatcher::new(lhs)) {
            rt::local!(mand = Uint64BinopMatcher::construct(lhs));
            if (Word64Adapter::is_word_n_shr::<usize>(mand.left())
                || Word64Adapter::is_word_n_sar::<usize>(mand.left()))
                && ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mand.right())
            {
                rt::local!(mshift = Uint64BinopMatcher::construct(mand.left().base.base.node()));
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mshift.right())
                {
                    let shift_bits = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &*mshift.right(),
                    );
                    let mask =
                        *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mand.right());
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= count_leading_zeros_usize(mask) as usize
                        && shift_bits <= count_leading_zeros_u32(rhs) as usize
                        && mask.wrapping_shl(shift_bits as u32) <= u32::MAX as usize
                    {
                        let mut new_input = mshift.left().base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits as u32) as u32;
                        let new_rhs = rhs.wrapping_shl(shift_bits as u32);
                        if Word64Adapter::WORD_SIZE == 64 {
                            // We can truncate before performing the And.
                            new_input = self.truncate_int64_to_int32(new_input);
                            return optional::<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>::from_value(make_pair::<
                                Ptr<Node>,
                                Ptr<u32>,
                                _,
                                _,
                                Ptr<Node>,
                                u32,
                            >(
                                self.word32_and(new_input, new_mask),
                                new_rhs,
                            ));
                        } else {
                            let a = Word64Adapter::new(self.p());
                            return optional::<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32>::from_value(make_pair::<
                                Ptr<Node>,
                                Ptr<u32>,
                                _,
                                _,
                                Ptr<Node>,
                                u32,
                            >(
                                a.word_n_and(new_input, a.uint_n_constant(new_mask as usize)),
                                new_rhs,
                            ));
                        }
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        optional::new()
    }

    pub unsafe fn reduce_word_equal_for_constant_rhs_word64_adapter_usize(
        &self,
        lhs: Ptr<Node>,
        rhs: usize,
    ) -> optional<pair<Ptr<Node>, usize>, OptionalMoveBaseNodeUsize> {
        if Word64Adapter::is_word_n_and_node_matcher(NodeMatcher::new(lhs)) {
            rt::local!(mand = Uint64BinopMatcher::construct(lhs));
            if (Word64Adapter::is_word_n_shr::<usize>(mand.left())
                || Word64Adapter::is_word_n_sar::<usize>(mand.left()))
                && ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mand.right())
            {
                rt::local!(mshift = Uint64BinopMatcher::construct(mand.left().base.base.node()));
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mshift.right())
                {
                    let shift_bits = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        &*mshift.right(),
                    );
                    let mask =
                        *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mand.right());
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= count_leading_zeros_usize(mask) as usize
                        && shift_bits <= count_leading_zeros_usize(rhs) as usize
                    {
                        let new_input = mshift.left().base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits as u32);
                        let new_rhs = rhs.wrapping_shl(shift_bits as u32);
                        let a = Word64Adapter::new(self.p());
                        return optional::<pair<Ptr<Node>, usize>, OptionalMoveBaseNodeUsize>::from_value(make_pair::<
                            Ptr<Node>,
                            Ptr<usize>,
                            _,
                            _,
                            Ptr<Node>,
                            usize,
                        >(
                            a.word_n_and(new_input, a.uint_n_constant(new_mask)),
                            new_rhs,
                        ));
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        if Word64Adapter::is_word_n_sar_shift_out_zeros(lhs.op()) && lhs.use_count() == 1 {
            rt::local!(mshift = Uint64BinopMatcher::construct(lhs));
            if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*mshift.right()) {
                let shift =
                    *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*mshift.right())
                        as isize;
                if can_revert_left_shift_with_right_shift_isize(rhs as isize, shift) {
                    return optional::<pair<Ptr<Node>, usize>, OptionalMoveBaseNodeUsize>::from_value(make_pair::<
                        Ptr<Node>,
                        usize,
                        _,
                        _,
                        Ptr<Node>,
                        usize,
                    >(
                        mshift.left().base.base.node(),
                        rhs.wrapping_shl(shift as u32),
                    ));
                }
            }
        }
        optional::new()
    }
}

rt::forward!(MachineOperatorReducer as ReduceWordEqualForConstantRhs<Word32Adapter>: reduce_word_equal_for_constant_rhs(&self, lhs: Ptr<Node>, rhs: u32) -> optional<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32> = Self::reduce_word_equal_for_constant_rhs_word32_adapter);
rt::forward!(MachineOperatorReducer as ReduceWordEqualForConstantRhs<Word64Adapter>: reduce_word_equal_for_constant_rhs(&self, lhs: Ptr<Node>, rhs: u32) -> optional<pair<Ptr<Node>, u32>, OptionalMoveBaseNodeU32> = Self::reduce_word_equal_for_constant_rhs_word64_adapter_u32);

impl MachineOperatorReducer {
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.mcgraph().common() }

    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.mcgraph().machine() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.mcgraph().graph() }
}
