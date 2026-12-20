// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-operator-reducer.cc, src/compiler/machine-operator-reducer.h

use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::lib::math::{isnan, isnormal_f64};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseBitfieldCheck, OptionalNodeU32, OptionalNodeUsize, optional, optional_2,
};
use crate::lib::utility::make_pair;
use crate::src::base::overflowing_math;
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
use crate::src::base::logging::{cmp_eq_impl_13, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::overflowing_math::{
    add_with_wraparound, add_with_wraparound_isize, divide_f64, mul_with_wraparound_i32, mul_with_wraparound_isize,
    shl_with_wraparound_i32, shl_with_wraparound_isize, sub_with_wraparound_i32, sub_with_wraparound_isize,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, element_size_log2_of};
use crate::src::common::globals::{BranchHint, MAX_INT, MAX_UINT32_STATIC};
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, DeoptimizeParameters, branch_hint_of, deoptimize_parameters_of,
    negate_branch_hint, projection_index_of, trap_id_of,
};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    MachineOperatorBuilder, ShiftKind, load_representation_of, store_representation_of,
    unaligned_store_representation_of,
};
use crate::src::compiler::node::{Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::{
    AddMatcherInt32BinopMatcher, AddMatcherInt64BinopMatcher, BinopMatcher, BinopMatcherFloat32Matcher,
    BinopMatcherInt32Matcher, BinopMatcherInt64Matcher, BinopMatcherUint32Matcher, BinopMatcherUint64Matcher,
    BoxedFloatMatcher, FloatMatcher, IntMatcher, NodeMatcher, ValueMatcher,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, op_parameter};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::bits::{
    count_leading_zeros_u32, count_leading_zeros_usize, count_trailing_zeros_i32, count_trailing_zeros_isize,
    count_trailing_zeros_u32, is_power_of_two_u32, which_power_of_two_i32, which_power_of_two_isize,
    which_power_of_two_u32,
};
use crate::src::copies::lib::math::copysign;
use crate::src::numbers::conversions::{
    double_to_float32, double_to_int32, fast_d2_i_checked, fast_d2_ui, fast_i2_d, fast_ui2_d,
};
use crate::src::numbers::ieee754::pow;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{abs_i32, abs_isize, modulo};

/// Performs constant folding and strength reduction on nodes that have
/// machine operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorReducer {
    pub base: AdvancedReducer,
    pub mcgraph: *mut MachineGraph,
    pub signalling_nan_propagation: SignallingNanPropagation,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignallingNanPropagation {
    SilenceSignallingNan,
    PropagateSignallingNan,
}

impl MachineOperatorReducer {
    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"MachineOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn uint32_constant(this: *mut Self, value: u32) -> *mut Node {
        Self::int32_constant(this, bit_cast::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn uint64_constant(this: *mut Self, value: usize) -> *mut Node {
        Self::int64_constant(this, bit_cast::<usize, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn word32_and(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        Self::word32_and_node(this, lhs, Self::uint32_constant(this, rhs))
    }

    #[inline]
    pub unsafe fn word64_and(this: *mut Self, lhs: *mut Node, rhs: usize) -> *mut Node {
        Self::word64_and_node(this, lhs, Self::uint64_constant(this, rhs))
    }

    #[inline]
    pub unsafe fn replace_bool(this: *mut Self, value: bool) -> Reduction {
        Self::replace_int32(this, if value { 1 } else { 0 })
    }

    #[inline]
    pub unsafe fn replace_float32(this: *mut Self, value: f32) -> Reduction {
        AdvancedReducer::replace(Self::float32_constant(this, value))
    }

    #[inline]
    pub unsafe fn replace_float64(this: *mut Self, value: f64) -> Reduction {
        AdvancedReducer::replace(Self::float64_constant(this, value))
    }

    #[inline]
    pub unsafe fn replace_int32(this: *mut Self, value: i32) -> Reduction {
        AdvancedReducer::replace(Self::int32_constant(this, value))
    }

    #[inline]
    pub unsafe fn replace_uint32(this: *mut Self, value: u32) -> Reduction {
        AdvancedReducer::replace(Self::uint32_constant(this, value))
    }

    #[inline]
    pub unsafe fn replace_int64(this: *mut Self, value: isize) -> Reduction {
        AdvancedReducer::replace(Self::int64_constant(this, value))
    }

    #[inline]
    pub unsafe fn replace_uint64(this: *mut Self, value: usize) -> Reduction {
        AdvancedReducer::replace(Self::uint64_constant(this, value))
    }

    #[inline]
    pub unsafe fn mcgraph(this: *const Self) -> *mut MachineGraph { (*this).mcgraph }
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
    unsafe fn destroy(this: *mut MachineOperatorReducer) { MachineOperatorReducer::destroy(this) }
}

pub static MACHINE_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<MachineOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOperatorReducerVtable {
            destroy: MachineOperatorReducer::destroy,
            delete: |p0| unsafe {
                MachineOperatorReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: MachineOperatorReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: MachineOperatorReducer::reduce,
        },
    },));

/// Some optimizations performed by the MachineOperatorReducer can be applied
/// to both Word32 and Word64 operations. Those are implemented in a generic
/// way to be reused for different word sizes.
/// This class adapts a generic algorithm to Word32 operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word32Adapter {
    pub r: *mut MachineOperatorReducer,
}

impl Word32Adapter {
    /// WORD_SIZE refers to the N for which this adapter specializes.
    pub const WORD_SIZE: usize = 32;

    #[inline]
    pub unsafe fn new(reducer: *mut MachineOperatorReducer) -> Self { Self { r: reducer } }

    #[inline]
    pub unsafe fn is_word_n_and_int32_matcher(x: IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_word32_and()
    }

    #[inline]
    pub unsafe fn is_word_n_and_node_matcher(x: NodeMatcher) -> bool { x.is_word32_and() }

    #[inline]
    pub unsafe fn is_word_n_shl(x: IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_word32_shl()
    }

    #[inline]
    pub unsafe fn is_word_n_shr<T: Copy>(x: IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_word32_shr()
    }

    #[inline]
    pub unsafe fn is_word_n_sar<T: Copy>(x: IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_word32_sar()
    }

    #[inline]
    pub unsafe fn is_word_n_sar_shift_out_zeros(op: *const Operator) -> bool {
        Operator::opcode(op) as i32 == IrOpcodeValue::Word32Sar as i32
            && matches!(
                *op_parameter::<ShiftKind, OpEqualTo<ShiftKind>, OpHash<ShiftKind>>(op),
                ShiftKind::ShiftOutZeros
            )
    }

    #[inline]
    pub unsafe fn is_word_n_xor(x: IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_word32_xor()
    }

    #[inline]
    pub unsafe fn is_int_n_add(x: IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_int32_add()
    }

    #[inline]
    pub unsafe fn is_int_n_mul(x: IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>) -> bool {
        x.base.base.is_int32_mul()
    }

    #[inline]
    pub unsafe fn int_n_add(this: *mut Self, machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::int32_add(machine)
    }

    #[inline]
    pub unsafe fn word_n_equal(machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::word32_equal(machine)
    }

    #[inline]
    pub unsafe fn replace_int_n(this: *mut Self, value: i32) -> Reduction {
        MachineOperatorReducer::replace_int32((*this).r, value)
    }

    #[inline]
    pub unsafe fn reduce_word_n_and(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::reduce_word32_and((*this).r, node)
    }

    #[inline]
    pub unsafe fn reduce_int_n_add(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::reduce_int32_add((*this).r, node)
    }

    #[inline]
    pub unsafe fn try_match_word_n_ror(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::try_match_word32_ror((*this).r, node)
    }

    #[inline]
    pub unsafe fn int_n_constant(this: *mut Self, value: i32) -> *mut Node {
        MachineOperatorReducer::int32_constant((*this).r, value)
    }

    #[inline]
    pub unsafe fn uint_n_constant(this: *mut Self, value: u32) -> *mut Node {
        MachineOperatorReducer::uint32_constant((*this).r, value)
    }

    #[inline]
    pub unsafe fn word_n_and(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        MachineOperatorReducer::word32_and_node((*this).r, lhs, rhs)
    }

    #[inline]
    pub unsafe fn reduce_word_n_comparisons(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::reduce_word32_comparisons((*this).r, node)
    }
}

/// Some optimizations performed by the MachineOperatorReducer can be applied
/// to both Word32 and Word64 operations. Those are implemented in a generic
/// way to be reused for different word sizes.
/// This class adapts a generic algorithm to Word64 operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word64Adapter {
    pub r: *mut MachineOperatorReducer,
}

impl Word64Adapter {
    /// WORD_SIZE refers to the N for which this adapter specializes.
    pub const WORD_SIZE: usize = 64;

    #[inline]
    pub unsafe fn new(reducer: *mut MachineOperatorReducer) -> Self { Self { r: reducer } }

    #[inline]
    pub unsafe fn is_word_n_and_int64_matcher(
        x: *const IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
    ) -> bool {
        (*x).base.base.is_word64_and()
    }

    #[inline]
    pub unsafe fn is_word_n_and_node_matcher(x: NodeMatcher) -> bool { x.is_word64_and() }

    #[inline]
    pub unsafe fn is_word_n_shl(x: *const IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>) -> bool {
        (*x).base.base.is_word64_shl()
    }

    #[inline]
    pub unsafe fn is_word_n_shr<T: Copy>(x: *const IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>) -> bool {
        (*x).base.base.is_word64_shr()
    }

    #[inline]
    pub unsafe fn is_word_n_sar<T: Copy>(x: *const IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>) -> bool {
        (*x).base.base.is_word64_sar()
    }

    #[inline]
    pub unsafe fn is_word_n_sar_shift_out_zeros(op: *const Operator) -> bool {
        Operator::opcode(op) as i32 == IrOpcodeValue::Word64Sar as i32
            && matches!(
                *op_parameter::<ShiftKind, OpEqualTo<ShiftKind>, OpHash<ShiftKind>>(op),
                ShiftKind::ShiftOutZeros
            )
    }

    #[inline]
    pub unsafe fn is_word_n_xor(x: *const IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>) -> bool {
        (*x).base.base.is_word64_xor()
    }

    #[inline]
    pub unsafe fn is_int_n_add(x: *const IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>) -> bool {
        (*x).base.base.is_int64_add()
    }

    #[inline]
    pub unsafe fn is_int_n_mul(x: *const IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>) -> bool {
        (*x).base.base.is_int64_mul()
    }

    #[inline]
    pub unsafe fn int_n_add(machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::int64_add(machine)
    }

    #[inline]
    pub unsafe fn word_n_equal(machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::word64_equal(machine)
    }

    #[inline]
    pub unsafe fn replace_int_n(this: *mut Self, value: isize) -> Reduction {
        MachineOperatorReducer::replace_int64((*this).r, value)
    }

    #[inline]
    pub unsafe fn reduce_word_n_and(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::reduce_word64_and((*this).r, node)
    }

    #[inline]
    pub unsafe fn reduce_int_n_add(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::reduce_int64_add((*this).r, node)
    }

    #[inline]
    pub unsafe fn try_match_word_n_ror(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(nicohartmann@): Add a MachineOperatorReducer::TryMatchWord64Ror.
        Reducer::no_change()
    }

    #[inline]
    pub unsafe fn int_n_constant(this: *mut Self, value: isize) -> *mut Node {
        MachineOperatorReducer::int64_constant((*this).r, value)
    }

    #[inline]
    pub unsafe fn uint_n_constant(this: *mut Self, value: usize) -> *mut Node {
        MachineOperatorReducer::uint64_constant((*this).r, value)
    }

    #[inline]
    pub unsafe fn word_n_and(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        MachineOperatorReducer::word64_and_node((*this).r, lhs, rhs)
    }

    #[inline]
    pub unsafe fn reduce_word_n_comparisons(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::reduce_word64_comparisons((*this).r, node)
    }
}

/// TODO(jgruber): Consider replacing all uses of this function by
/// std::numeric_limits<T>::quiet_NaN().
pub unsafe fn silence_nan(x: FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>) -> f32 { f32::NAN }

pub unsafe fn silence_nan_float64_matcher(x: BoxedFloatMatcher) -> f64 { f64::NAN }

impl MachineOperatorReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        mcgraph: *mut MachineGraph,
        signalling_nan_propagation: SignallingNanPropagation,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const MACHINE_OPERATOR_REDUCER_VTABLE.0.0.slots as *const rt::Table;
        (*this).mcgraph = mcgraph;
        (*this).signalling_nan_propagation = signalling_nan_propagation;
    }

    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    pub unsafe fn float32_constant(this: *mut Self, value: f32) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::float32_constant(Self::common(this), value))
    }

    pub unsafe fn float64_constant(this: *mut Self, value: f64) -> *mut Node {
        MachineGraph::float64_constant(Self::mcgraph(this), value)
    }

    pub unsafe fn int32_constant(this: *mut Self, value: i32) -> *mut Node {
        MachineGraph::int32_constant(Self::mcgraph(this), value)
    }

    pub unsafe fn int64_constant(this: *mut Self, value: isize) -> *mut Node {
        TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::int64_constant(Self::common(this), value))
    }

    pub unsafe fn float64_mul(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::float64_mul(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn float64_pow_half(this: *mut Self, mut value: *mut Node) -> *mut Node {
        value = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::float64_add(Self::machine(this)),
            Self::float64_constant(this, 0.0),
            value,
        );
        let mut d = Diamond::new(
            Self::graph(this),
            Self::common(this),
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_less_than_or_equal(Self::machine(this)),
                value,
                Self::float64_constant(this, -f64::INFINITY),
            ),
            BranchHint::False,
            BranchSemantics::Unspecified,
        );
        Diamond::phi(
            &raw mut d,
            MachineRepresentation::Float64,
            Self::float64_constant(this, f64::INFINITY),
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_sqrt(Self::machine(this)),
                value,
            ),
        )
    }

    pub unsafe fn word32_and_node(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word32_and(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::reduce_word32_and(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn word32_sar(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word32_sar(Self::machine(this)),
            lhs,
            Self::uint32_constant(this, rhs),
        )
    }

    pub unsafe fn word64_sar(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word64_sar(Self::machine(this)),
            lhs,
            Self::uint64_constant(this, rhs as usize),
        )
    }

    pub unsafe fn word32_shr(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word32_shr(Self::machine(this)),
            lhs,
            Self::uint32_constant(this, rhs),
        )
    }

    pub unsafe fn word64_shr(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word64_shr(Self::machine(this)),
            lhs,
            Self::uint64_constant(this, rhs as usize),
        )
    }

    pub unsafe fn word32_equal(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word32_equal(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn word64_equal(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word64_equal(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn word64_and_node(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::word64_and(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::reduce_word64_and(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int32_add(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int32_add(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::reduce_int32_add(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int64_add(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int64_add(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::reduce_int64_add(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int32_sub(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int32_sub(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::reduce_int32_sub(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int64_sub(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int64_sub(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::reduce_int64_sub(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn int32_mul(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int32_mul(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn int64_mul(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int64_mul(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn int32_div(this: *mut Self, dividend: *mut Node, divisor: i32) -> *mut Node {
        let mag = signed_division_by_constant_u32(bit_cast::<i32, u32>(&raw const divisor));
        let mut quotient = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int32_mul_high(Self::machine(this)),
            dividend,
            Self::uint32_constant(this, mag.multiplier),
        );
        if divisor > 0 && bit_cast::<u32, i32>(&raw const mag.multiplier) < 0 {
            quotient = Self::int32_add(this, quotient, dividend);
        } else if divisor < 0 && bit_cast::<u32, i32>(&raw const mag.multiplier) > 0 {
            quotient = Self::int32_sub(this, quotient, dividend);
        }
        Self::int32_add(this, Self::word32_sar(this, quotient, mag.shift), Self::word32_shr(this, dividend, 31))
    }

    pub unsafe fn int64_div(this: *mut Self, dividend: *mut Node, divisor: isize) -> *mut Node {
        let mag = signed_division_by_constant_usize(bit_cast::<isize, usize>(&raw const divisor));
        let mut quotient = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::int64_mul_high(Self::machine(this)),
            dividend,
            Self::uint64_constant(this, mag.multiplier),
        );
        if divisor > 0 && bit_cast::<usize, isize>(&raw const mag.multiplier) < 0 {
            quotient = Self::int64_add(this, quotient, dividend);
        } else if divisor < 0 && bit_cast::<usize, isize>(&raw const mag.multiplier) > 0 {
            quotient = Self::int64_sub(this, quotient, dividend);
        }
        Self::int64_add(this, Self::word64_sar(this, quotient, mag.shift), Self::word64_shr(this, dividend, 63))
    }

    pub unsafe fn uint32_div(this: *mut Self, mut dividend: *mut Node, mut divisor: u32) -> *mut Node {
        // If the divisor is even, we can avoid using the expensive fixup by shifting
        // the dividend upfront.
        let shift = count_trailing_zeros_u32(divisor);
        dividend = Self::word32_shr(this, dividend, shift);
        divisor = divisor.wrapping_shr(shift);
        // Compute the magic number for the (shifted) divisor.
        let mag = unsigned_division_by_constant_u32(divisor, shift);
        let mut quotient = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::uint32_mul_high(Self::machine(this)),
            dividend,
            Self::uint32_constant(this, mag.multiplier),
        );
        if mag.add {
            quotient = Self::word32_shr(
                this,
                Self::int32_add(this, Self::word32_shr(this, Self::int32_sub(this, dividend, quotient), 1), quotient),
                mag.shift.wrapping_sub(1),
            );
        } else {
            quotient = Self::word32_shr(this, quotient, mag.shift);
        }
        quotient
    }

    pub unsafe fn uint64_div(this: *mut Self, mut dividend: *mut Node, mut divisor: usize) -> *mut Node {
        // If the divisor is even, we can avoid using the expensive fixup by shifting
        // the dividend upfront.
        let shift = count_trailing_zeros(divisor);
        dividend = Self::word64_shr(this, dividend, shift);
        divisor = divisor.wrapping_shr(shift);
        // Compute the magic number for the (shifted) divisor.
        let mag = unsigned_division_by_constant_usize(divisor, shift);
        let mut quotient = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::uint64_mul_high(Self::machine(this)),
            dividend,
            Self::uint64_constant(this, mag.multiplier),
        );
        if mag.add {
            quotient = Self::word64_shr(
                this,
                Self::int64_add(this, Self::word64_shr(this, Self::int64_sub(this, dividend, quotient), 1), quotient),
                mag.shift.wrapping_sub(1),
            );
        } else {
            quotient = Self::word64_shr(this, quotient, mag.shift);
        }
        quotient
    }

    pub unsafe fn truncate_int64_to_int32(this: *mut Self, value: *mut Node) -> *mut Node {
        let node = TFGraph::new_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)),
            value,
        );
        let reduction = Self::reduce_truncate_int64_to_int32(this, node);
        if reduction.changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn change_int32_to_int64(this: *mut Self, value: *mut Node) -> *mut Node {
        TFGraph::new_node_operator_node(
            Self::graph(this),
            MachineOperatorBuilder::change_int32_to_int64(Self::machine(this)),
            value,
        )
    }

    /// Perform constant folding and strength reduction on machine operators.
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::Projection => {
                return Self::reduce_projection(this, projection_index_of(Node::op(node)), Node::input_at(node, 0));
            }
            IrOpcodeValue::Word32And => return Self::reduce_word32_and(this, node),
            IrOpcodeValue::Word64And => return Self::reduce_word64_and(this, node),
            IrOpcodeValue::Word32Or => return Self::reduce_word32_or(this, node),
            IrOpcodeValue::Word64Or => return Self::reduce_word64_or(this, node),
            IrOpcodeValue::Word32Xor => return Self::reduce_word32_xor(this, node),
            IrOpcodeValue::Word64Xor => return Self::reduce_word64_xor(this, node),
            IrOpcodeValue::Word32Shl => return Self::reduce_word32_shl(this, node),
            IrOpcodeValue::Word64Shl => return Self::reduce_word64_shl(this, node),
            IrOpcodeValue::Word32Shr => return Self::reduce_word32_shr(this, node),
            IrOpcodeValue::Word64Shr => return Self::reduce_word64_shr(this, node),
            IrOpcodeValue::Word32Sar => return Self::reduce_word32_sar(this, node),
            IrOpcodeValue::Word64Sar => return Self::reduce_word64_sar(this, node),
            IrOpcodeValue::Word32Ror => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &0,
                ) {
                    // x ror 0 => x
                    return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
                }
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    // K ror K => K  (K stands for arbitrary constants)
                    return Self::replace_int32(
                        this,
                        rotate_right32(
                            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::left(m)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ) as u32,
                            (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::right(m)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ) & 31) as u32,
                        ) as i32,
                    );
                }
            }
            IrOpcodeValue::Word32Equal => return Self::reduce_word32_equal(this, node),
            IrOpcodeValue::Word64Equal => return Self::reduce_word64_equal(this, node),
            IrOpcodeValue::Int32Add => return Self::reduce_int32_add(this, node),
            IrOpcodeValue::Int64Add => return Self::reduce_int64_add(this, node),
            IrOpcodeValue::Int32Sub => return Self::reduce_int32_sub(this, node),
            IrOpcodeValue::Int64Sub => return Self::reduce_int64_sub(this, node),
            IrOpcodeValue::Int32Mul => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &0,
                ) {
                    // x * 0 => 0
                    return AdvancedReducer::replace((*BinopMatcherInt32Matcher::right(m)).base.base.node());
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &1,
                ) {
                    // x * 1 => x
                    return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
                }
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    // K * K => K  (K stands for arbitrary constants)
                    return Self::replace_int32(
                        this,
                        mul_with_wraparound_i32(
                            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::left(m)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ),
                            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::right(m)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ),
                        ),
                    );
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &-1,
                ) {
                    // x * -1 => 0 - x
                    Node::replace_input(node, 0, Self::int32_constant(this, 0));
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(m)).base.base.node());
                    NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
                    return Reducer::changed(node);
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_power_of2(
                    BinopMatcherInt32Matcher::right(m),
                ) {
                    // x * 2^n => x << n
                    Node::replace_input(
                        node,
                        1,
                        Self::int32_constant(
                            this,
                            which_power_of_two_i32(
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    BinopMatcherInt32Matcher::right(m)
                                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                ),
                            ),
                        ),
                    );
                    NodeProperties::change_op(node, MachineOperatorBuilder::word32_shl(Self::machine(this)));
                    return Reducer::changed(node).followed_by(Self::reduce_word32_shl(this, node));
                }
                // (x * int32_constant(a)) * int32_constant(b)) => x * int32_constant(a * b)
                if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2()
                    && (*BinopMatcherInt32Matcher::left(m)).base.base.is_int32_mul()
                {
                    rt::local!(
                        n = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                    );
                    if (*BinopMatcherInt32Matcher::right(n)).base.has_resolved_value_2()
                        && BinopMatcherInt32Matcher::owns_input(
                            m,
                            (*BinopMatcherInt32Matcher::left(m)).base.base.node(),
                        )
                    {
                        Node::replace_input(
                            node,
                            1,
                            Self::int32_constant(
                                this,
                                mul_with_wraparound_i32(
                                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                        BinopMatcherInt32Matcher::right(m)
                                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                    ),
                                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                        BinopMatcherInt32Matcher::right(n)
                                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                    ),
                                ),
                            ),
                        );
                        Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(n)).base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
            IrOpcodeValue::Int32MulWithOverflow => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &2,
                ) {
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(m)).base.base.node());
                    NodeProperties::change_op(
                        node,
                        MachineOperatorBuilder::int32_add_with_overflow(Self::machine(this)),
                    );
                    return Reducer::changed(node);
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &-1,
                ) {
                    Node::replace_input(node, 0, Self::int32_constant(this, 0));
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(m)).base.base.node());
                    NodeProperties::change_op(
                        node,
                        MachineOperatorBuilder::int32_sub_with_overflow(Self::machine(this)),
                    );
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Int64Mul => return Self::reduce_int64_mul(this, node),
            IrOpcodeValue::Int32Div => return Self::reduce_int32_div(this, node),
            IrOpcodeValue::Int64Div => return Self::reduce_int64_div(this, node),
            IrOpcodeValue::Uint32Div => return Self::reduce_uint32_div(this, node),
            IrOpcodeValue::Uint64Div => return Self::reduce_uint64_div(this, node),
            IrOpcodeValue::Int32Mod => return Self::reduce_int32_mod(this, node),
            IrOpcodeValue::Int64Mod => return Self::reduce_int64_mod(this, node),
            IrOpcodeValue::Uint32Mod => return Self::reduce_uint32_mod(this, node),
            IrOpcodeValue::Uint64Mod => return Self::reduce_uint64_mod(this, node),
            IrOpcodeValue::Int32LessThan => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::replace_bool(
                        this,
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::left(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) < *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                    );
                }
                if BinopMatcherInt32Matcher::left_equals_right(m) {
                    // x < x => false
                    return Self::replace_bool(this, false);
                }
                if (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_or()
                    && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                        BinopMatcherInt32Matcher::right(m),
                        &0,
                    )
                {
                    // (x | K) < 0 => true or (K | x) < 0 => true iff K < 0
                    rt::local!(
                        mleftmatcher =
                            BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                    );
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_negative(
                        BinopMatcherInt32Matcher::left(mleftmatcher),
                    ) || IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_negative(
                        BinopMatcherInt32Matcher::right(mleftmatcher),
                    ) {
                        return Self::replace_bool(this, true);
                    }
                }
                return Self::reduce_word32_comparisons(this, node);
            }
            IrOpcodeValue::Int32LessThanOrEqual => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    // K <= K => K  (K stands for arbitrary constants)
                    return Self::replace_bool(
                        this,
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::left(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) <= *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                    );
                }
                if BinopMatcherInt32Matcher::left_equals_right(m) {
                    // x <= x => true
                    return Self::replace_bool(this, true);
                }
                return Self::reduce_word32_comparisons(this, node);
            }
            IrOpcodeValue::Uint32LessThan => {
                rt::local!(m = BinopMatcherUint32Matcher::construct(node));
                if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherUint32Matcher::left(m),
                    MAX_UINT32_STATIC.p(),
                ) {
                    // M < x => false
                    return Self::replace_bool(this, false);
                }
                if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherUint32Matcher::right(m),
                    &0,
                ) {
                    // x < 0 => false
                    return Self::replace_bool(this, false);
                }
                if BinopMatcherUint32Matcher::is_foldable(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::replace_bool(
                        this,
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherUint32Matcher::left(m)
                                as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) < *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherUint32Matcher::right(m)
                                as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                    );
                }
                if BinopMatcherUint32Matcher::left_equals_right(m) {
                    // x < x => false
                    return Self::replace_bool(this, false);
                }
                if (*BinopMatcherUint32Matcher::left(m)).base.base.is_word32_sar()
                    && (*BinopMatcherUint32Matcher::right(m)).base.has_resolved_value_2()
                {
                    rt::local!(
                        mleft =
                            BinopMatcherInt32Matcher::construct((*BinopMatcherUint32Matcher::left(m)).base.base.node())
                    );
                    if (*BinopMatcherInt32Matcher::right(mleft)).base.has_resolved_value_2() {
                        // (x >> K) < C => x < (C << K)
                        // when C < (M >> K)
                        let c = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherUint32Matcher::right(m)
                                as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                        );
                        let k = (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(mleft)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) & 0x1F) as u32;
                        if c < (MAX_INT >> k) as u32 {
                            Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                            Node::replace_input(node, 1, Self::uint32_constant(this, c << k));
                            return Reducer::changed(node);
                        }
                        // TODO(turbofan): else the comparison is always true.
                    }
                }
                return Self::reduce_word32_comparisons(this, node);
            }
            IrOpcodeValue::Uint32LessThanOrEqual => {
                return Self::reduce_uint_n_less_than_or_equal_word32_adapter(this, node);
            }
            IrOpcodeValue::Float32Sub => {
                rt::local!(m = BinopMatcherFloat32Matcher::construct(node));
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is(
                        BinopMatcherFloat32Matcher::right(m),
                        &0.0,
                    )
                    && copysign(
                        1.0,
                        *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                            BinopMatcherFloat32Matcher::right(m)
                                as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
                        ),
                    ) > 0.0
                {
                    // x - 0 => x
                    return AdvancedReducer::replace((*BinopMatcherFloat32Matcher::left(m)).base.base.node());
                }
                if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is_nan(
                    BinopMatcherFloat32Matcher::right(m),
                ) {
                    // x - NaN => NaN
                    return Self::replace_float32(this, silence_nan(*BinopMatcherFloat32Matcher::right(m)));
                }
                if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is_nan(
                    BinopMatcherFloat32Matcher::left(m),
                ) {
                    // NaN - x => NaN
                    return Self::replace_float32(this, silence_nan(*BinopMatcherFloat32Matcher::left(m)));
                }
                if BinopMatcherFloat32Matcher::is_foldable_float32_matcher(m) {
                    // L - R => (L - R)
                    return Self::replace_float32(
                        this,
                        *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                            BinopMatcherFloat32Matcher::left(m)
                                as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
                        ) - *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                            BinopMatcherFloat32Matcher::right(m)
                                as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
                        ),
                    );
                }
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is_minus_zero(
                        BinopMatcherFloat32Matcher::left(m),
                    )
                {
                    // -0.0 - round_down(-0.0 - R) => round_up(R)
                    if MachineOperatorBuilder::float32_round_up(Self::machine(this)).is_supported()
                        && (*BinopMatcherFloat32Matcher::right(m)).base.base.is_float32_round_down()
                    {
                        if matches!(
                            Node::opcode((*BinopMatcherFloat32Matcher::right(m)).base.base.input_at(0)),
                            IrOpcodeValue::Float32Sub
                        ) {
                            rt::local!(
                                mright0 = BinopMatcherFloat32Matcher::construct(
                                    (*BinopMatcherFloat32Matcher::right(m)).base.base.input_at(0)
                                )
                            );
                            if FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::is_minus_zero(
                                BinopMatcherFloat32Matcher::left(mright0),
                            ) {
                                return AdvancedReducer::replace(TFGraph::new_node_operator_node(
                                    Self::graph(this),
                                    MachineOperatorBuilder::float32_round_up(Self::machine(this)).op(),
                                    (*BinopMatcherFloat32Matcher::right(mright0)).base.base.node(),
                                ));
                            }
                        }
                    }
                    // -0.0 - R => -R
                    Node::remove_input(node, 0);
                    NodeProperties::change_op(node, MachineOperatorBuilder::float32_neg(Self::machine(this)));
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Float64Add => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                ) {
                    // x + NaN => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)),
                    );
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m),
                ) {
                    // NaN + x => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m)),
                    );
                }
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    // K + K => K  (K stands for arbitrary constants)
                    return Self::replace_float64(this, BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)) + BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m)));
                }
            }
            IrOpcodeValue::Float64Sub => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && BoxedFloatMatcher::is_zero(BinopMatcher::<
                        BoxedFloatMatcher,
                        { MachineRepresentation::Float64 as u8 },
                    >::right(m))
                {
                    // x - 0 => x
                    return AdvancedReducer::replace(
                        (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                            .base
                            .base
                            .node(),
                    );
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                ) {
                    // x - NaN => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)),
                    );
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m),
                ) {
                    // NaN - x => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m)),
                    );
                }
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    // L - R => (L - R)
                    return Self::replace_float64(this, BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)) - BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m)));
                }
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && BoxedFloatMatcher::is_minus_zero(BinopMatcher::<
                        BoxedFloatMatcher,
                        { MachineRepresentation::Float64 as u8 },
                    >::left(m))
                {
                    // -0.0 - round_down(-0.0 - R) => round_up(R)
                    if MachineOperatorBuilder::float64_round_up(Self::machine(this)).is_supported()
                        && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))
                            .base
                            .base
                            .is_float64_round_down()
                    {
                        if matches!(
                            Node::opcode(
                                (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(
                                    m
                                ))
                                .base
                                .base
                                .input_at(0)
                            ),
                            IrOpcodeValue::Float64Sub
                        ) {
                            rt::local!(mright0 = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct((*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m)).base.base.input_at(0)));
                            if BoxedFloatMatcher::is_minus_zero(BinopMatcher::<
                                BoxedFloatMatcher,
                                { MachineRepresentation::Float64 as u8 },
                            >::left(mright0))
                            {
                                return AdvancedReducer::replace(TFGraph::new_node_operator_node(Self::graph(this), MachineOperatorBuilder::float64_round_up(Self::machine(this)).op(), (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(mright0)).base.base.node()));
                            }
                        }
                    }
                    // -0.0 - R => -R
                    Node::remove_input(node, 0);
                    NodeProperties::change_op(node, MachineOperatorBuilder::float64_neg(Self::machine(this)));
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Float64Mul => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && BoxedFloatMatcher::is(
                        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                        &1.0,
                    )
                {
                    // x * 1.0 => x
                    return AdvancedReducer::replace(
                        (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                            .base
                            .base
                            .node(),
                    );
                }
                if BoxedFloatMatcher::is(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                    &-1.0,
                ) {
                    // x * -1.0 => -0.0 - x
                    Node::replace_input(node, 0, Self::float64_constant(this, -0.0));
                    Node::replace_input(
                        node,
                        1,
                        (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                            .base
                            .base
                            .node(),
                    );
                    NodeProperties::change_op(node, MachineOperatorBuilder::float64_sub(Self::machine(this)));
                    return Reducer::changed(node);
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                ) {
                    // x * NaN => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)),
                    );
                }
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    // K * K => K  (K stands for arbitrary constants)
                    return Self::replace_float64(this, BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)) * BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m)));
                }
                if BoxedFloatMatcher::is(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                    &2.0,
                ) {
                    // x * 2.0 => x + x
                    Node::replace_input(
                        node,
                        1,
                        (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                            .base
                            .base
                            .node(),
                    );
                    NodeProperties::change_op(node, MachineOperatorBuilder::float64_add(Self::machine(this)));
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Float64Div => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && BoxedFloatMatcher::is(
                        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                        &1.0,
                    )
                {
                    // x / 1.0 => x
                    return AdvancedReducer::replace(
                        (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                            .base
                            .base
                            .node(),
                    );
                }
                // TODO(ahaas): We could do x / 1.0 = x if we knew that x is not an sNaN.
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                ) {
                    // x / NaN => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)),
                    );
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m),
                ) {
                    // NaN / x => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m)),
                    );
                }
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    // K / K => K  (K stands for arbitrary constants)
                    return Self::replace_float64(this, divide_f64(BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)), BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))));
                }
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && BoxedFloatMatcher::is(
                        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                        &-1.0,
                    )
                {
                    // x / -1.0 => -x
                    Node::remove_input(node, 1);
                    NodeProperties::change_op(node, MachineOperatorBuilder::float64_neg(Self::machine(this)));
                    return Reducer::changed(node);
                }
                if BoxedFloatMatcher::is_normal(BinopMatcher::<
                    BoxedFloatMatcher,
                    { MachineRepresentation::Float64 as u8 },
                >::right(m))
                    && BoxedFloatMatcher::is_positive_or_negative_power_of2(BinopMatcher::<
                        BoxedFloatMatcher,
                        { MachineRepresentation::Float64 as u8 },
                    >::right(m))
                {
                    // All reciprocals of non-denormal powers of two can be represented
                    // exactly, so division by power of two can be reduced to
                    // multiplication by reciprocal, with the same result.
                    let recip: f64 = 1.0
                        / BoxedFloatMatcher::scalar_value(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m));
                    if isnormal_f64(recip) {
                        Node::replace_input(node, 1, Self::float64_constant(this, recip));
                        NodeProperties::change_op(node, MachineOperatorBuilder::float64_mul(Self::machine(this)));
                        return Reducer::changed(node);
                    }
                }
            }
            IrOpcodeValue::Float64Mod => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if BoxedFloatMatcher::is(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                    &0.0,
                ) {
                    // x % 0 => NaN
                    return Self::replace_float64(this, f64::NAN);
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                ) {
                    // x % NaN => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)),
                    );
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m),
                ) {
                    // NaN % x => NaN
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m)),
                    );
                }
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    // K % K => K  (K stands for arbitrary constants)
                    return Self::replace_float64(this, modulo(BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)), BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))));
                }
            }
            IrOpcodeValue::Float64Acos => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, acos(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Acosh => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, acosh(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Asin => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, asin(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Asinh => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, asinh(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Atan => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, atan(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Atanh => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, atanh(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Atan2 => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m),
                ) {
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)),
                    );
                }
                if BoxedFloatMatcher::is_nan(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m),
                ) {
                    return Self::replace_float64(
                        this,
                        silence_nan_float64_matcher(*BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m)),
                    );
                }
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    return Self::replace_float64(this, atan2(BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)), BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))));
                }
            }
            IrOpcodeValue::Float64Cbrt => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, cbrt(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Cos => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, cos(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Cosh => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, cosh(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Exp => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, exp(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Expm1 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, expm1(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Log => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, log(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Log1p => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, log1p(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Log10 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, log10(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Log2 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, log2(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Pow => {
                rt::local!(
                    m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node)
                );
                if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
                    return Self::replace_float64(this, pow(BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)), BoxedFloatMatcher::scalar_value(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))));
                } else if BoxedFloatMatcher::is(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m), &0.0) {
                    // x ** +-0.0 => 1.0
                    return Self::replace_float64(this, 1.0);
                } else if BoxedFloatMatcher::is(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m), &2.0) {
                    // x ** 2.0 => x * x
                    Node::replace_input(node, 1, (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)).base.base.node());
                    NodeProperties::change_op(node, MachineOperatorBuilder::float64_mul(Self::machine(this)));
                    return Reducer::changed(node);
                } else if BoxedFloatMatcher::is(BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m), &0.5) {
                    // x ** 0.5 => if x <= -Infinity then Infinity else sqrt(0.0 + x)
                    return AdvancedReducer::replace(Self::float64_pow_half(this, (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)).base.base.node()));
                }
            }
            IrOpcodeValue::Float64Sin => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, sin(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Sinh => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, sinh(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Tan => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, tan(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::Float64Tanh => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_float64(this, tanh(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
            }
            IrOpcodeValue::ChangeFloat32ToFloat64 => {
                let m = FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::SilenceSignallingNan)
                        && isnan(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        ))
                    {
                        return Self::replace_float64(this, silence_nan(m) as f64);
                    }
                    return Self::replace_float64(
                        this,
                        *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        ) as f64,
                    );
                }
            }
            IrOpcodeValue::ChangeFloat64ToInt32 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_int32(this, fast_d2_i_checked(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
                if m.base.base.is_change_int32_to_float64() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
            }
            IrOpcodeValue::ChangeFloat64ToInt64 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_int64(this, rt::f64_to_isize(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
                if m.base.base.is_change_int64_to_float64() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
            }
            IrOpcodeValue::ChangeFloat64ToUint32 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_int32(this, fast_d2_ui(BoxedFloatMatcher::scalar_value(&raw const m)) as i32);
                }
                if m.base.base.is_change_uint32_to_float64() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
            }
            IrOpcodeValue::ChangeInt32ToFloat64 => {
                let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    return Self::replace_float64(
                        this,
                        fast_i2_d(*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        )),
                    );
                }
            }
            IrOpcodeValue::ChangeInt32ToInt64 => {
                let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    return Self::replace_int64(
                        this,
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        ) as isize,
                    );
                }
            }
            IrOpcodeValue::ChangeInt64ToFloat64 => {
                let m = IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::new(Node::input_at(node, 0));
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base)
                {
                    return Self::replace_float64(
                        this,
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            &raw const m.base,
                        ) as f64,
                    );
                }
                if m.base.base.is_change_float64_to_int64() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
            }
            IrOpcodeValue::ChangeUint32ToFloat64 => {
                let m = IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    return Self::replace_float64(
                        this,
                        fast_ui2_d(*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        )),
                    );
                }
            }
            IrOpcodeValue::ChangeUint32ToUint64 => {
                let m = IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if m.base.has_resolved_value_2() {
                    return Self::replace_int64(
                        this,
                        *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const m.base,
                        ) as isize,
                    );
                }
            }
            IrOpcodeValue::TruncateFloat64ToWord32 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_int32(this, double_to_int32(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
                if m.base.base.is_change_int32_to_float64() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
                return Reducer::no_change();
            }
            IrOpcodeValue::TruncateInt64ToInt32 => return Self::reduce_truncate_int64_to_int32(this, node),
            IrOpcodeValue::TruncateFloat64ToFloat32 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::SilenceSignallingNan)
                        && BoxedFloatMatcher::is_nan(&raw const m)
                    {
                        return Self::replace_float32(this, double_to_float32(silence_nan_float64_matcher(m)));
                    }
                    return Self::replace_float32(
                        this,
                        double_to_float32(BoxedFloatMatcher::scalar_value(&raw const m)),
                    );
                }
                if matches!((*this).signalling_nan_propagation, SignallingNanPropagation::PropagateSignallingNan)
                    && m.base.base.is_change_float32_to_float64()
                {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
            }
            IrOpcodeValue::RoundFloat64ToInt32 => {
                let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    &raw const m.base,
                ) {
                    return Self::replace_int32(this, double_to_int32(BoxedFloatMatcher::scalar_value(&raw const m)));
                }
                if m.base.base.is_change_int32_to_float64() {
                    return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
                }
            }
            IrOpcodeValue::Float64InsertLowWord32 => return Self::reduce_float64_insert_low_word32(this, node),
            IrOpcodeValue::Float64InsertHighWord32 => return Self::reduce_float64_insert_high_word32(this, node),
            IrOpcodeValue::Store | IrOpcodeValue::UnalignedStore => return Self::reduce_store(this, node),
            IrOpcodeValue::Float64Equal | IrOpcodeValue::Float64LessThan | IrOpcodeValue::Float64LessThanOrEqual => {
                return Self::reduce_float64_compare(this, node);
            }
            IrOpcodeValue::Float64RoundDown => return Self::reduce_float64_round_down(this, node),
            IrOpcodeValue::BitcastTaggedToWord | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits => {
                let m = NodeMatcher::new(Node::input_at(node, 0));
                if m.is_bitcast_word_to_tagged_signed() {
                    AdvancedReducer::relax_effects_and_controls(this as *mut AdvancedReducer, node);
                    return AdvancedReducer::replace(m.input_at(0));
                }
            }
            IrOpcodeValue::Branch
            | IrOpcodeValue::DeoptimizeIf
            | IrOpcodeValue::DeoptimizeUnless
            | IrOpcodeValue::TrapIf
            | IrOpcodeValue::TrapUnless => return Self::reduce_conditional(this, node),
            IrOpcodeValue::Int64LessThan => {
                rt::local!(m = BinopMatcherInt64Matcher::construct(node));
                if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::replace_bool(
                        this,
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::left(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ) < *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::right(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ),
                    );
                }
                return Self::reduce_word64_comparisons(this, node);
            }
            IrOpcodeValue::Int64LessThanOrEqual => {
                rt::local!(m = BinopMatcherInt64Matcher::construct(node));
                if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
                    // K <= K => K  (K stands for arbitrary constants)
                    return Self::replace_bool(
                        this,
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::left(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ) <= *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::right(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ),
                    );
                }
                return Self::reduce_word64_comparisons(this, node);
            }
            IrOpcodeValue::Uint64LessThan => {
                rt::local!(m = BinopMatcherUint64Matcher::construct(node));
                if BinopMatcherUint64Matcher::is_foldable_uint64_matcher(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::replace_bool(
                        this,
                        *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherUint64Matcher::left(m)
                                as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ) < *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherUint64Matcher::right(m)
                                as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ),
                    );
                }
                return Self::reduce_word64_comparisons(this, node);
            }
            IrOpcodeValue::Uint64LessThanOrEqual => {
                return Self::reduce_uint_n_less_than_or_equal_word64_adapter(this, node);
            }
            IrOpcodeValue::Float32Select
            | IrOpcodeValue::Float64Select
            | IrOpcodeValue::Word32Select
            | IrOpcodeValue::Word64Select => {
                let match_ = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 0));
                if match_.base.has_resolved_value_2() {
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const match_, &0) {
                        return AdvancedReducer::replace(Node::input_at(node, 2));
                    } else {
                        return AdvancedReducer::replace(Node::input_at(node, 1));
                    }
                }
            }
            IrOpcodeValue::Load | IrOpcodeValue::TrappingLoad | IrOpcodeValue::LoadTrapOnNull => {
                let input0 = Node::input_at(node, 0);
                let input1 = Node::input_at(node, 1);
                if matches!(Node::opcode(input0), IrOpcodeValue::Int64Add) {
                    rt::local!(m = BinopMatcherInt64Matcher::construct(input0));
                    if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) {
                        let value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::right(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        );
                        Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(m)).base.base.node());
                        let new_node = Self::int64_add(this, input1, Self::int64_constant(this, value));
                        Node::replace_input(node, 1, new_node);
                        return Reducer::changed(node);
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_truncate_int64_to_int32(this: *mut Self, node: *mut Node) -> Reduction {
        let m = IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::new(Node::input_at(node, 0));
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            return Self::replace_int32(
                this,
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base)
                    as i32,
            );
        }
        if m.base.base.is_change_int32_to_int64() || m.base.base.is_change_uint32_to_uint64() {
            return AdvancedReducer::replace(Node::input_at(m.base.base.node(), 0));
        }
        // truncate_int64_to_int32(bitcast_tagged_to_word_for_tag_and_smi_bits(load(x))) =>
        // load(x)
        // where the new Load uses Int32 rather than the tagged representation.
        if m.base.base.is_bitcast_tagged_to_word_for_tag_and_smi_bits() && Node::use_count(m.base.base.node()) == 1 {
            let input = Node::input_at(m.base.base.node(), 0);
            if matches!(Node::opcode(input), IrOpcodeValue::Load)
                || matches!(Node::opcode(input), IrOpcodeValue::LoadImmutable)
            {
                let load_rep = load_representation_of(Node::op(input));
                if element_size_log2_of(load_rep.representation()) == 2 {
                    // Ensure that the value output of the load is only ever used by the
                    // bitcast_tagged_to_word_for_tag_and_smi_bits.
                    let mut value_edges: i32 = 0;
                    let range = Node::use_edges(input);
                    let mut begin = range.begin();
                    let end = range.end();
                    while begin.ne(end) {
                        let edge = begin.deref();
                        if NodeProperties::is_value_edge(edge) {
                            value_edges = value_edges.wrapping_add(1);
                        }
                        UseEdgesIterator::inc(&raw mut begin);
                    }
                    if value_edges == 1 {
                        // Removing the input is required as node is replaced by the Load, but
                        // is still used by the bitcast_tagged_to_word_for_tag_and_smi_bits, so
                        // will prevent future can_cover calls being true.
                        Node::remove_input(m.base.base.node(), 0);
                        NodeProperties::change_op(
                            input,
                            if matches!(Node::opcode(input), IrOpcodeValue::Load) {
                                MachineOperatorBuilder::load(Self::machine(this), MachineType::Int32())
                            } else {
                                MachineOperatorBuilder::load_immutable(Self::machine(this), MachineType::Int32())
                            },
                        );
                        return AdvancedReducer::replace(input);
                    }
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_add(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x + 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K + K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                add_with_wraparound(
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::left(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if (*BinopMatcherInt32Matcher::left(m)).base.base.is_int32_sub() {
            rt::local!(
                mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::left(mleft), &0)
            {
                // (0 - x) + y => y - x
                Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::right(m)).base.base.node());
                Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::right(mleft)).base.base.node());
                NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
                return Reducer::changed(node).followed_by(Self::reduce_int32_sub(this, node));
            }
        }
        if (*BinopMatcherInt32Matcher::right(m)).base.base.is_int32_sub() {
            rt::local!(
                mright = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::right(m)).base.base.node())
            );
            if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                BinopMatcherInt32Matcher::left(mright),
                &0,
            ) {
                // y + (0 - x) => y - x
                Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::right(mright)).base.base.node());
                NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
                return Reducer::changed(node).followed_by(Self::reduce_int32_sub(this, node));
            }
        }
        // (x + int32_constant(a)) + int32_constant(b)) => x + int32_constant(a + b)
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2()
            && (*BinopMatcherInt32Matcher::left(m)).base.base.is_int32_add()
        {
            rt::local!(n = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node()));
            if (*BinopMatcherInt32Matcher::right(n)).base.has_resolved_value_2()
                && BinopMatcherInt32Matcher::owns_input(m, (*BinopMatcherInt32Matcher::left(m)).base.base.node())
            {
                Node::replace_input(
                    node,
                    1,
                    Self::int32_constant(
                        this,
                        add_with_wraparound(
                            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::right(m)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ),
                            *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherInt32Matcher::right(n)
                                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ),
                        ),
                    ),
                );
                Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(n)).base.base.node());
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_add(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x + 0 => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            return Self::replace_int64(
                this,
                add_with_wraparound_isize(
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::left(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        // (x + int64_constant(a)) + int64_constant(b) => x + int64_constant(a + b)
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && (*BinopMatcherInt64Matcher::left(m)).base.base.is_int64_add()
        {
            rt::local!(n = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(n)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) && BinopMatcherInt64Matcher::owns_input(m, (*BinopMatcherInt64Matcher::left(m)).base.base.node())
            {
                Node::replace_input(
                    node,
                    1,
                    Self::int64_constant(
                        this,
                        add_with_wraparound_isize(
                            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherInt64Matcher::right(m)
                                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ),
                            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherInt64Matcher::right(n)
                                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ),
                        ),
                    ),
                );
                Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(n)).base.base.node());
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_sub(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x - 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K - K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                sub_with_wraparound_i32(
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::left(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x - x => 0
            return Self::replace_int32(this, 0);
        }
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
            // x - K => x + -K
            Node::replace_input(
                node,
                1,
                Self::int32_constant(
                    this,
                    negate_with_wraparound(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                    ),
                ),
            );
            NodeProperties::change_op(node, MachineOperatorBuilder::int32_add(Self::machine(this)));
            return Reducer::changed(node).followed_by(Self::reduce_int32_add(this, node));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_sub(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x - 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K - K => K  (K stands for arbitrary constants)
            return Self::replace_int64(
                this,
                sub_with_wraparound_isize(
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::left(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x - x => 0
            return AdvancedReducer::replace(Self::int64_constant(this, 0));
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            // x - K => x + -K
            Node::replace_input(
                node,
                1,
                Self::int64_constant(
                    this,
                    overflowing_math::negate_with_wraparound(*ValueMatcher::<
                        isize,
                        { IrOpcodeValue::Int64Constant as u32 },
                    >::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    )),
                ),
            );
            NodeProperties::change_op(node, MachineOperatorBuilder::int64_add(Self::machine(this)));
            return Reducer::changed(node).followed_by(Self::reduce_int64_add(this, node));
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_mul(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x * 0 => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &1) {
            // x * 1 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K * K => K  (K stands for arbitrary constants)
            return Self::replace_int64(
                this,
                mul_with_wraparound_isize(
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::left(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &-1) {
            // x * -1 => 0 - x
            Node::replace_input(node, 0, Self::int64_constant(this, 0));
            Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::left(m)).base.base.node());
            NodeProperties::change_op(node, MachineOperatorBuilder::int64_sub(Self::machine(this)));
            return Reducer::changed(node);
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_power_of2(BinopMatcherInt64Matcher::right(
            m,
        )) {
            // x * 2^n => x << n
            Node::replace_input(
                node,
                1,
                Self::int64_constant(
                    this,
                    which_power_of_two_isize(
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::right(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ),
                    ) as isize,
                ),
            );
            NodeProperties::change_op(node, MachineOperatorBuilder::word64_shl(Self::machine(this)));
            return Reducer::changed(node).followed_by(Self::reduce_word64_shl(this, node));
        }
        // (x * int64_constant(a)) * int64_constant(b)) => x * int64_constant(a * b)
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && (*BinopMatcherInt64Matcher::left(m)).base.base.is_int64_mul()
        {
            rt::local!(n = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node()));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(n)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) && BinopMatcherInt64Matcher::owns_input(m, (*BinopMatcherInt64Matcher::left(m)).base.base.node())
            {
                Node::replace_input(
                    node,
                    1,
                    Self::int64_constant(
                        this,
                        mul_with_wraparound_isize(
                            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherInt64Matcher::right(m)
                                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ),
                            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherInt64Matcher::right(n)
                                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ),
                        ),
                    ),
                );
                Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(n)).base.base.node());
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                signed_div32(
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::left(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x / x => x != 0
            let zero = Self::int32_constant(this, 0);
            return AdvancedReducer::replace(Self::word32_equal(
                this,
                Self::word32_equal(this, (*BinopMatcherInt32Matcher::left(m)).base.base.node(), zero),
                zero,
            ));
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &-1) {
            // x / -1 => 0 - x
            Node::replace_input(node, 0, Self::int32_constant(this, 0));
            Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(m)).base.base.node());
            Node::trim_input_count(node, 2);
            NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
            return Reducer::changed(node);
        }
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
            let divisor = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherInt32Matcher::right(m) as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            );
            let dividend = (*BinopMatcherInt32Matcher::left(m)).base.base.node();
            let mut quotient = dividend;
            if is_power_of_two_u32(abs_i32(divisor)) {
                let shift = which_power_of_two_u32(abs_i32(divisor)) as u32;
                if shift > 1 {
                    quotient = Self::word32_sar(this, quotient, 31);
                }
                quotient = Self::int32_add(this, Self::word32_shr(this, quotient, 32u32.wrapping_sub(shift)), dividend);
                quotient = Self::word32_sar(this, quotient, shift);
            } else {
                quotient = Self::int32_div(this, quotient, abs_i32(divisor) as i32);
            }
            if divisor < 0 {
                Node::replace_input(node, 0, Self::int32_constant(this, 0));
                Node::replace_input(node, 1, quotient);
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
                return Reducer::changed(node);
            }
            return AdvancedReducer::replace(quotient);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::replace_int64(
                this,
                signed_div64(
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::left(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x / x => x != 0
            let zero = Self::int64_constant(this, 0);
            // {word64_equal} can get reduced to a bool/int32, but we need this
            // operation to produce an int64.
            return AdvancedReducer::replace(Self::change_int32_to_int64(
                this,
                Self::word64_equal(
                    this,
                    Self::word64_equal(this, (*BinopMatcherInt64Matcher::left(m)).base.base.node(), zero),
                    zero,
                ),
            ));
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &-1) {
            // x / -1 => 0 - x
            Node::replace_input(node, 0, Self::int64_constant(this, 0));
            Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::left(m)).base.base.node());
            Node::trim_input_count(node, 2);
            NodeProperties::change_op(node, MachineOperatorBuilder::int64_sub(Self::machine(this)));
            return Reducer::changed(node);
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            let divisor = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            );
            let dividend = (*BinopMatcherInt64Matcher::left(m)).base.base.node();
            let mut quotient = dividend;
            if is_power_of_two_usize(abs_isize(divisor)) {
                let shift = which_power_of_two(abs_isize(divisor)) as u32;
                if shift > 1 {
                    quotient = Self::word64_sar(this, quotient, 63);
                }
                quotient = Self::int64_add(this, Self::word64_shr(this, quotient, 64u32.wrapping_sub(shift)), dividend);
                quotient = Self::word64_sar(this, quotient, shift);
            } else {
                quotient = Self::int64_div(this, quotient, abs_isize(divisor) as isize);
            }
            if divisor < 0 {
                Node::replace_input(node, 0, Self::int64_constant(this, 0));
                Node::replace_input(node, 1, quotient);
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::int64_sub(Self::machine(this)));
                return Reducer::changed(node);
            }
            return AdvancedReducer::replace(quotient);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint32_div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherUint32Matcher::construct(node));
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::replace((*BinopMatcherUint32Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::replace((*BinopMatcherUint32Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::replace((*BinopMatcherUint32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherUint32Matcher::is_foldable(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::replace_uint32(
                this,
                unsigned_div32(
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::left(m)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(m)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if BinopMatcherUint32Matcher::left_equals_right(m) {
            // x / x => x != 0
            let zero = Self::int32_constant(this, 0);
            return AdvancedReducer::replace(Self::word32_equal(
                this,
                Self::word32_equal(this, (*BinopMatcherUint32Matcher::left(m)).base.base.node(), zero),
                zero,
            ));
        }
        if (*BinopMatcherUint32Matcher::right(m)).base.has_resolved_value_2() {
            let dividend = (*BinopMatcherUint32Matcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherUint32Matcher::right(m)
                    as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
            );
            if is_power_of_two_u32(divisor) {
                // x / 2^n => x >> n
                Node::replace_input(
                    node,
                    1,
                    Self::uint32_constant(
                        this,
                        which_power_of_two_u32(
                            *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherUint32Matcher::right(m)
                                    as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ),
                        ) as u32,
                    ),
                );
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::word32_shr(Self::machine(this)));
                return Reducer::changed(node);
            } else {
                return AdvancedReducer::replace(Self::uint32_div(this, dividend, divisor));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint64_div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherUint64Matcher::construct(node));
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::replace((*BinopMatcherUint64Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::replace((*BinopMatcherUint64Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::replace((*BinopMatcherUint64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherUint64Matcher::is_foldable_uint64_matcher(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::replace_uint64(
                this,
                unsigned_div64(
                    *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::left(m)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(m)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if BinopMatcherUint64Matcher::left_equals_right(m) {
            // x / x => x != 0
            let zero = Self::int64_constant(this, 0);
            // {word64_equal} can get reduced to a bool/int32, but we need this
            // operation to produce an int64.
            return AdvancedReducer::replace(Self::change_int32_to_int64(
                this,
                Self::word64_equal(
                    this,
                    Self::word64_equal(this, (*BinopMatcherUint64Matcher::left(m)).base.base.node(), zero),
                    zero,
                ),
            ));
        }
        if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherUint64Matcher::right(m) as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            let dividend = (*BinopMatcherUint64Matcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherUint64Matcher::right(m)
                    as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
            );
            if is_power_of_two_usize(divisor) {
                // x / 2^n => x >> n
                Node::replace_input(
                    node,
                    1,
                    Self::uint64_constant(
                        this,
                        which_power_of_two(
                            *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherUint64Matcher::right(m)
                                    as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ),
                        ) as usize,
                    ),
                );
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::word64_shr(Self::machine(this)));
                return Reducer::changed(node);
            } else {
                return AdvancedReducer::replace(Self::uint64_div(this, dividend, divisor));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int32_mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::left(m), &0) {
            // 0 % x  => 0
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x % 0  => 0
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &1) {
            // x % 1  => 0
            return Self::replace_int32(this, 0);
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &-1) {
            // x % -1 => 0
            return Self::replace_int32(this, 0);
        }
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x % x  => 0
            return Self::replace_int32(this, 0);
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                signed_mod32(
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::left(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
            let dividend = (*BinopMatcherInt32Matcher::left(m)).base.base.node();
            let divisor = abs_i32(*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherInt32Matcher::right(m) as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ));
            if is_power_of_two_u32(divisor) {
                let mask = divisor.wrapping_sub(1);
                let zero = Self::int32_constant(this, 0);
                let mut d = Diamond::new(
                    Self::graph(this),
                    Self::common(this),
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        MachineOperatorBuilder::int32_less_than(Self::machine(this)),
                        dividend,
                        zero,
                    ),
                    BranchHint::False,
                    BranchSemantics::Unspecified,
                );
                return AdvancedReducer::replace(Diamond::phi(
                    &raw mut d,
                    MachineRepresentation::Word32,
                    Self::int32_sub(this, zero, Self::word32_and(this, Self::int32_sub(this, zero, dividend), mask)),
                    Self::word32_and(this, dividend, mask),
                ));
            } else {
                let quotient = Self::int32_div(this, dividend, divisor as i32);
                Node::replace_input(
                    node,
                    1,
                    Self::int32_mul(this, quotient, Self::int32_constant(this, divisor as i32)),
                );
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_int64_mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::left(m), &0) {
            // 0 % x  => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x % 0  => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &1) {
            // x % 1  => 0
            return Self::replace_int64(this, 0);
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &-1) {
            // x % -1 => 0
            return Self::replace_int64(this, 0);
        }
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x % x  => 0
            return Self::replace_int64(this, 0);
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::replace_int64(
                this,
                signed_mod64(
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::left(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            let dividend = (*BinopMatcherInt64Matcher::left(m)).base.base.node();
            let divisor = abs_isize(*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ));
            if is_power_of_two_usize(divisor) {
                let mask = divisor.wrapping_sub(1);
                let zero = Self::int64_constant(this, 0);
                let mut d = Diamond::new(
                    Self::graph(this),
                    Self::common(this),
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        MachineOperatorBuilder::int64_less_than(Self::machine(this)),
                        dividend,
                        zero,
                    ),
                    BranchHint::False,
                    BranchSemantics::Unspecified,
                );
                return AdvancedReducer::replace(Diamond::phi(
                    &raw mut d,
                    MachineRepresentation::Word64,
                    Self::int64_sub(this, zero, Self::word64_and(this, Self::int64_sub(this, zero, dividend), mask)),
                    Self::word64_and(this, dividend, mask),
                ));
            } else {
                let quotient = Self::int64_div(this, dividend, divisor as isize);
                Node::replace_input(
                    node,
                    1,
                    Self::int64_mul(this, quotient, Self::int64_constant(this, divisor as isize)),
                );
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::int64_sub(Self::machine(this)));
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint32_mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherUint32Matcher::construct(node));
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::left(m), &0) {
            // 0 % x => 0
            return AdvancedReducer::replace((*BinopMatcherUint32Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::right(m), &0) {
            // x % 0 => 0
            return AdvancedReducer::replace((*BinopMatcherUint32Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::right(m), &1) {
            // x % 1 => 0
            return Self::replace_uint32(this, 0);
        }
        if BinopMatcherUint32Matcher::left_equals_right(m) {
            // x % x  => 0
            return Self::replace_uint32(this, 0);
        }
        if BinopMatcherUint32Matcher::is_foldable(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::replace_uint32(
                this,
                unsigned_mod32(
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::left(m)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(m)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if (*BinopMatcherUint32Matcher::right(m)).base.has_resolved_value_2() {
            let dividend = (*BinopMatcherUint32Matcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherUint32Matcher::right(m)
                    as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
            );
            if is_power_of_two_u32(divisor) {
                // x % 2^n => x & 2^n-1
                Node::replace_input(
                    node,
                    1,
                    Self::uint32_constant(
                        this,
                        (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherUint32Matcher::right(m)
                                as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ))
                        .wrapping_sub(1),
                    ),
                );
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::word32_and(Self::machine(this)));
            } else {
                let quotient = Self::uint32_div(this, dividend, divisor);
                Node::replace_input(node, 1, Self::int32_mul(this, quotient, Self::uint32_constant(this, divisor)));
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint64_mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherUint64Matcher::construct(node));
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::left(m), &0) {
            // 0 % x => 0
            return AdvancedReducer::replace((*BinopMatcherUint64Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::right(m), &0) {
            // x % 0 => 0
            return AdvancedReducer::replace((*BinopMatcherUint64Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::right(m), &1) {
            // x % 1 => 0
            return Self::replace_uint64(this, 0);
        }
        if BinopMatcherUint64Matcher::left_equals_right(m) {
            // x % x  => 0
            return Self::replace_uint64(this, 0);
        }
        if BinopMatcherUint64Matcher::is_foldable_uint64_matcher(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::replace_uint64(
                this,
                unsigned_mod64(
                    *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::left(m)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(m)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherUint64Matcher::right(m) as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            let dividend = (*BinopMatcherUint64Matcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherUint64Matcher::right(m)
                    as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
            );
            if is_power_of_two_usize(divisor) {
                // x % 2^n => x & 2^n-1
                Node::replace_input(
                    node,
                    1,
                    Self::uint64_constant(
                        this,
                        (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherUint64Matcher::right(m)
                                as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ))
                        .wrapping_sub(1),
                    ),
                );
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::word64_and(Self::machine(this)));
            } else {
                let quotient = Self::uint64_div(this, dividend, divisor);
                Node::replace_input(node, 1, Self::int64_mul(this, quotient, Self::uint64_constant(this, divisor)));
                Node::trim_input_count(node, 2);
                NodeProperties::change_op(node, MachineOperatorBuilder::int64_sub(Self::machine(this)));
            }
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_store(this: *mut Self, node: *mut Node) -> Reduction {
        let nm = NodeMatcher::new(node);
        let rep: MachineRepresentation = if nm.is_store() {
            (*store_representation_of(Node::op(node))).representation()
        } else {
            *unaligned_store_representation_of(Node::op(node))
        };
        let value_input: i32 = 2;
        let value = Node::input_at(node, value_input);
        match Node::opcode(value) {
            IrOpcodeValue::Word32And => {
                rt::local!(m = BinopMatcherUint32Matcher::construct(value));
                if (*BinopMatcherUint32Matcher::right(m)).base.has_resolved_value_2()
                    && ((matches!(rep, MachineRepresentation::Word8)
                        && (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherUint32Matcher::right(m)
                                as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) & 0xFF)
                            == 0xFF)
                        || (matches!(rep, MachineRepresentation::Word16)
                            && (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherUint32Matcher::right(m)
                                    as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ) & 0xFFFF)
                                == 0xFFFF))
                {
                    Node::replace_input(node, value_input, (*BinopMatcherUint32Matcher::left(m)).base.base.node());
                    return Reducer::changed(node);
                }
            }
            IrOpcodeValue::Word32Sar => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(value));
                if (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_shl()
                    && ((matches!(rep, MachineRepresentation::Word8)
                        && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_in_range(
                            BinopMatcherInt32Matcher::right(m),
                            &1,
                            &24,
                        ))
                        || (matches!(rep, MachineRepresentation::Word16)
                            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_in_range(
                                BinopMatcherInt32Matcher::right(m),
                                &1,
                                &16,
                            )))
                {
                    rt::local!(
                        mleft =
                            BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                    );
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                        BinopMatcherInt32Matcher::right(mleft),
                        ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                    ) {
                        Node::replace_input(
                            node,
                            value_input,
                            (*BinopMatcherInt32Matcher::left(mleft)).base.base.node(),
                        );
                        return Reducer::changed(node);
                    }
                }
            }
            _ => {}
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_projection(this: *mut Self, index: usize, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::Int32AddWithOverflow => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    let mut val: i32 = 0;
                    let ovf = signed_add_overflow32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::left(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                        &raw mut val,
                    );
                    return Self::replace_int32(this, if index == 0 { val } else { ovf as i32 });
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &0,
                ) {
                    return AdvancedReducer::replace(if index == 0 {
                        (*BinopMatcherInt32Matcher::left(m)).base.base.node()
                    } else {
                        (*BinopMatcherInt32Matcher::right(m)).base.base.node()
                    });
                }
            }
            IrOpcodeValue::Int32SubWithOverflow => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    let mut val: i32 = 0;
                    let ovf = signed_sub_overflow32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::left(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                        &raw mut val,
                    );
                    return Self::replace_int32(this, if index == 0 { val } else { ovf as i32 });
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &0,
                ) {
                    return AdvancedReducer::replace(if index == 0 {
                        (*BinopMatcherInt32Matcher::left(m)).base.base.node()
                    } else {
                        (*BinopMatcherInt32Matcher::right(m)).base.base.node()
                    });
                }
            }
            IrOpcodeValue::Int32MulWithOverflow => {
                rt::local!(m = BinopMatcherInt32Matcher::construct(node));
                if BinopMatcherInt32Matcher::is_foldable(m) {
                    let mut val: i32 = 0;
                    let ovf = signed_mul_overflow32(
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::left(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                        &raw mut val,
                    );
                    return Self::replace_int32(this, if index == 0 { val } else { ovf as i32 });
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &0,
                ) {
                    return AdvancedReducer::replace((*BinopMatcherInt32Matcher::right(m)).base.base.node());
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &1,
                ) {
                    return if index == 0 {
                        AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                    } else {
                        Self::replace_int32(this, 0)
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
    if ((value as u32) << shift) as i32 >> shift != value {
        return false;
    }
    true
}

pub unsafe fn can_revert_left_shift_with_right_shift_isize(value: isize, shift: isize) -> bool {
    if shift < 0 || shift >= (63i32 + 1) as isize {
        // This shift would be UB in C++
        return false;
    }
    if ((value as usize) << shift) as isize >> shift != value {
        return false;
    }
    true
}

pub unsafe fn can_truncate(value: isize) -> bool { value >= i32::MIN as isize && value <= i32::MAX as isize }

impl MachineOperatorReducer {
    pub unsafe fn reduce_word32_comparisons(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        // (x >> K) < (y >> K) => x < y   if only zeros shifted out
        if (*BinopMatcherInt32Matcher::left(m)).base.base.op()
            == MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this))
            && (*BinopMatcherInt32Matcher::right(m)).base.base.op()
                == MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this))
        {
            rt::local!(
                mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            rt::local!(
                mright = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::right(m)).base.base.node())
            );
            if (*BinopMatcherInt32Matcher::right(mleft)).base.has_resolved_value_2()
                && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(mright),
                    ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(mleft)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                )
            {
                Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(mright)).base.base.node());
                return Reducer::changed(node);
            }
        }
        // Simplifying (x >> n) <= k into x <= (k << n), with "k << n" being
        // computed here at compile time.
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2()
            && (*BinopMatcherInt32Matcher::left(m)).base.base.op()
                == MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this))
            && Node::use_count((*BinopMatcherInt32Matcher::left(m)).base.base.node()) == 1
        {
            let right = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherInt32Matcher::right(m) as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) as u32;
            rt::local!(
                mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            if (*BinopMatcherInt32Matcher::right(mleft)).base.has_resolved_value_2() {
                let shift = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(mleft)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                );
                if can_revert_left_shift_with_right_shift_i32(right as i32, shift) {
                    Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                    Node::replace_input(node, 1, Self::int32_constant(this, right.wrapping_shl(shift as u32) as i32));
                    return Reducer::changed(node);
                }
            }
        }
        // Simplifying k <= (x >> n) into (k << n) <= x, with "k << n" being
        // computed here at compile time.
        if (*BinopMatcherInt32Matcher::left(m)).base.has_resolved_value_2()
            && (*BinopMatcherInt32Matcher::right(m)).base.base.op()
                == MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this))
            && Node::use_count((*BinopMatcherInt32Matcher::right(m)).base.base.node()) == 1
        {
            let left = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherInt32Matcher::left(m) as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) as u32;
            rt::local!(
                mright = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::right(m)).base.base.node())
            );
            if (*BinopMatcherInt32Matcher::right(mright)).base.has_resolved_value_2() {
                let shift = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(mright)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                );
                if can_revert_left_shift_with_right_shift_i32(left as i32, shift) {
                    Node::replace_input(node, 0, Self::int32_constant(this, left.wrapping_shl(shift as u32) as i32));
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(mright)).base.base.node());
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn map64_to32_comparison(this: *mut Self, op: *const Operator, sign_extended: bool) -> *const Operator {
        match Operator::opcode(op) {
            446 /* kInt64LessThan */ => if sign_extended { MachineOperatorBuilder::int32_less_than(Self::machine(this)) } else { MachineOperatorBuilder::uint32_less_than(Self::machine(this)) }
            447 /* kInt64LessThanOrEqual */ => if sign_extended { MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this)) } else { MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this)) }
            448 /* kUint64LessThan */ => MachineOperatorBuilder::uint32_less_than(Self::machine(this)),
            449 /* kUint64LessThanOrEqual */ => MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this)),
            _ => unreachable!(),
        }
    }

    pub unsafe fn reduce_word64_comparisons(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        let mut sign_extended = (*BinopMatcherInt64Matcher::left(m)).base.base.is_change_int32_to_int64()
            && (*BinopMatcherInt64Matcher::right(m)).base.base.is_change_int32_to_int64();
        if sign_extended
            || ((*BinopMatcherInt64Matcher::left(m)).base.base.is_change_uint32_to_uint64()
                && (*BinopMatcherInt64Matcher::right(m)).base.base.is_change_uint32_to_uint64())
        {
            Node::replace_input(
                node,
                0,
                NodeProperties::get_value_input((*BinopMatcherInt64Matcher::left(m)).base.base.node(), 0),
            );
            Node::replace_input(
                node,
                1,
                NodeProperties::get_value_input((*BinopMatcherInt64Matcher::right(m)).base.base.node(), 0),
            );
            NodeProperties::change_op(node, Self::map64_to32_comparison(this, Node::op(node), sign_extended));
            return Reducer::changed(node).followed_by(Self::reduce(this, node));
        }
        // (x >> K) < (y >> K) => x < y   if only zeros shifted out
        // This is useful for Smi untagging, which results in such a shift.
        if (*BinopMatcherInt64Matcher::left(m)).base.base.op()
            == MachineOperatorBuilder::word64_sar_shift_out_zeros(Self::machine(this))
            && (*BinopMatcherInt64Matcher::right(m)).base.base.op()
                == MachineOperatorBuilder::word64_sar_shift_out_zeros(Self::machine(this))
        {
            rt::local!(
                mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
            );
            rt::local!(
                mright = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::right(m)).base.base.node())
            );
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(mleft)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) && IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(
                BinopMatcherInt64Matcher::right(mright),
                ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(mleft)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            ) {
                Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(mleft)).base.base.node());
                Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::left(mright)).base.base.node());
                return Reducer::changed(node);
            }
        }
        // Simplifying (x >> n) <= k into x <= (k << n), with "k << n" being
        // computed here at compile time.
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && (*BinopMatcherInt64Matcher::left(m)).base.base.op()
            == MachineOperatorBuilder::word64_sar_shift_out_zeros(Self::machine(this))
            && Node::use_count((*BinopMatcherInt64Matcher::left(m)).base.base.node()) == 1
        {
            rt::local!(
                mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
            );
            let right = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) as usize;
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(mleft)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) {
                let shift = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(mleft)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                if can_revert_left_shift_with_right_shift_isize(right as isize, shift) {
                    sign_extended = (*BinopMatcherInt64Matcher::left(mleft)).base.base.is_change_int32_to_int64();
                    let value = right.wrapping_shl(shift as u32);
                    // Reducing to 32-bit comparison when possible.
                    if (sign_extended
                        || (*BinopMatcherInt64Matcher::left(mleft)).base.base.is_change_uint32_to_uint64())
                        && can_truncate(value as isize)
                    {
                        NodeProperties::change_op(
                            node,
                            Self::map64_to32_comparison(this, Node::op(node), sign_extended),
                        );
                        Node::replace_input(
                            node,
                            0,
                            Node::input_at((*BinopMatcherInt64Matcher::left(mleft)).base.base.node(), 0),
                        );
                        Node::replace_input(node, 1, Self::int32_constant(this, value as i32));
                        return Reducer::changed(node).followed_by(Self::reduce(this, node));
                    }
                    Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(mleft)).base.base.node());
                    Node::replace_input(node, 1, Self::int64_constant(this, value as isize));
                    return Reducer::changed(node);
                }
            }
        }
        // Simplifying k <= (x >> n) into (k << n) <= x, with "k << n" being
        // computed here at compile time.
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::left(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && (*BinopMatcherInt64Matcher::right(m)).base.base.op()
            == MachineOperatorBuilder::word64_sar_shift_out_zeros(Self::machine(this))
            && Node::use_count((*BinopMatcherInt64Matcher::right(m)).base.base.node()) == 1
        {
            let left = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherInt64Matcher::left(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) as usize;
            rt::local!(
                mright = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::right(m)).base.base.node())
            );
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(mright)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) {
                let shift = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(mright)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                if can_revert_left_shift_with_right_shift_isize(left as isize, shift) {
                    sign_extended = (*BinopMatcherInt64Matcher::left(mright)).base.base.is_change_int32_to_int64();
                    let value = left.wrapping_shl(shift as u32);
                    // Reducing to 32-bit comparison when possible.
                    if (sign_extended
                        || (*BinopMatcherInt64Matcher::left(mright)).base.base.is_change_uint32_to_uint64())
                        && can_truncate(value as isize)
                    {
                        NodeProperties::change_op(
                            node,
                            Self::map64_to32_comparison(this, Node::op(node), sign_extended),
                        );
                        Node::replace_input(node, 0, Self::int32_constant(this, value as i32));
                        Node::replace_input(
                            node,
                            1,
                            Node::input_at((*BinopMatcherInt64Matcher::left(mright)).base.base.node(), 0),
                        );
                        return Reducer::changed(node).followed_by(Self::reduce(this, node));
                    }
                    Node::replace_input(node, 0, Self::int64_constant(this, value as isize));
                    Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::left(mright)).base.base.node());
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
        if matches!(Node::opcode(node), IrOpcodeValue::Int64LessThan)
            || matches!(Node::opcode(node), IrOpcodeValue::Int64LessThanOrEqual)
        {
            // int64_less_than(Int32ToInt64(a), int64_constant(c))
            if (*BinopMatcherInt64Matcher::left(m)).base.base.is_change_int32_to_int64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                )
            {
                let right_value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                // int64_constant can be casted from an int32_constant
                if right_value == right_value as i32 as isize {
                    let new_op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::Int64LessThan) {
                        MachineOperatorBuilder::int32_less_than(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this))
                    };
                    NodeProperties::change_op(node, new_op);
                    Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(m)).base.base.input_at(0));
                    Node::replace_input(node, 1, Self::int32_constant(this, right_value as i32));
                    return Reducer::changed(node);
                } else if right_value < i32::MIN as isize {
                    // left > right always
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 0));
                    return Reducer::changed(node);
                } else if right_value > i32::MAX as isize {
                    // left < right always
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 1));
                    return Reducer::changed(node);
                }
            }
            // int64_less_than(int64_constant(c), Int32ToInt64(a))
            if (*BinopMatcherInt64Matcher::right(m)).base.base.is_change_int32_to_int64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                )
            {
                let left_value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                // int64_constant can be casted from an int32_constant
                if left_value == left_value as i32 as isize {
                    let new_op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::Int64LessThan) {
                        MachineOperatorBuilder::int32_less_than(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this))
                    };
                    NodeProperties::change_op(node, new_op);
                    Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::right(m)).base.base.input_at(0));
                    Node::replace_input(node, 0, Self::int32_constant(this, left_value as i32));
                    return Reducer::changed(node);
                } else if left_value < i32::MIN as isize {
                    // left < right always
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 1));
                    return Reducer::changed(node);
                } else if left_value > i32::MAX as isize {
                    // left > right always
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 0));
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
        if matches!(Node::opcode(node), IrOpcodeValue::Uint64LessThan)
            || matches!(Node::opcode(node), IrOpcodeValue::Uint64LessThanOrEqual)
        {
            // uint64_less_than(Uint32ToInt64(a), uint32_constant(c))
            if (*BinopMatcherInt64Matcher::left(m)).base.base.is_change_uint32_to_uint64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                )
            {
                let right_value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) as usize;
                // uint64_constant can be casted from an uint32_constant
                if right_value == right_value as u32 as usize {
                    let new_op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::Uint64LessThan) {
                        MachineOperatorBuilder::uint32_less_than(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this))
                    };
                    NodeProperties::change_op(node, new_op);
                    Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(m)).base.base.input_at(0));
                    Node::replace_input(node, 1, Self::uint32_constant(this, right_value as u32));
                    return Reducer::changed(node);
                } else {
                    // left < right always
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 1));
                    return Reducer::changed(node);
                }
            }
            // uint64_less_than(uint64_constant(c), Uint32ToInt64(a))
            if (*BinopMatcherInt64Matcher::right(m)).base.base.is_change_uint32_to_uint64()
                && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                )
            {
                let left_value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) as usize;
                // uint64_constant can be casted from an uint32_constant
                if left_value == left_value as u32 as usize {
                    let new_op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::Uint64LessThan) {
                        MachineOperatorBuilder::uint32_less_than(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this))
                    };
                    NodeProperties::change_op(node, new_op);
                    Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::right(m)).base.base.input_at(0));
                    Node::replace_input(node, 0, Self::uint32_constant(this, left_value as u32));
                    return Reducer::changed(node);
                } else {
                    // left > right always
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 0));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_shifts(this: *mut Self, node: *mut Node) -> Reduction {
        if MachineOperatorBuilder::word32_shift_is_safe(Self::machine(this)) {
            // Remove the explicit 'and' with 0x1F if the shift provided by the machine
            // instruction matches that required by JavaScript.
            rt::local!(m = BinopMatcherInt32Matcher::construct(node));
            if (*BinopMatcherInt32Matcher::right(m)).base.base.is_word32_and() {
                rt::local!(
                    mright =
                        BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::right(m)).base.base.node())
                );
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(mright),
                    &0x1F,
                ) {
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(mright)).base.base.node());
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_shl(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x << 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K << K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                shl_with_wraparound_i32(
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::left(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ),
            );
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_in_range(
            BinopMatcherInt32Matcher::right(m),
            &1,
            &31,
        ) {
            if (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_sar()
                || (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_shr()
            {
                rt::local!(
                    mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                );
                // If x >> K only shifted out zeros:
                // (x >> K) << L => x           if K == L
                // (x >> K) << L => x >> (K-L) if K > L
                // (x >> K) << L => x << (L-K)  if K < L
                // Since this is used for Smi untagging, we currently only need it for
                // signed shifts.
                if (*mleft).base.op() == MachineOperatorBuilder::word32_sar_shift_out_zeros(Self::machine(this))
                    && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_in_range(
                        BinopMatcherInt32Matcher::right(mleft),
                        &1,
                        &31,
                    )
                {
                    let x = (*BinopMatcherInt32Matcher::left(mleft)).base.base.node();
                    let k = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(mleft)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    let l = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    if k == l {
                        return AdvancedReducer::replace(x);
                    } else if k > l {
                        Node::replace_input(node, 0, x);
                        Node::replace_input(node, 1, Self::uint32_constant(this, k.wrapping_sub(l) as u32));
                        NodeProperties::change_op(node, MachineOperatorBuilder::word32_sar(Self::machine(this)));
                        return Reducer::changed(node).followed_by(Self::reduce_word32_sar(this, node));
                    } else {
                        Node::replace_input(node, 0, x);
                        Node::replace_input(node, 1, Self::uint32_constant(this, l.wrapping_sub(k) as u32));
                        return Reducer::changed(node);
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(mleft),
                    ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ),
                ) {
                    Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                    Node::replace_input(
                        node,
                        1,
                        Self::uint32_constant(
                            this,
                            u32::MAX.wrapping_shl(
                                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                    BinopMatcherInt32Matcher::right(m)
                                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                                ) as u32,
                            ),
                        ),
                    );
                    NodeProperties::change_op(node, MachineOperatorBuilder::word32_and(Self::machine(this)));
                    return Reducer::changed(node).followed_by(Self::reduce_word32_and(this, node));
                }
            }
        }
        Self::reduce_word32_shifts(this, node)
    }

    pub unsafe fn reduce_word64_shl(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x << 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K << K => K  (K stands for arbitrary constants)
            return Self::replace_int64(
                this,
                shl_with_wraparound_isize(
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::left(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ),
                ),
            );
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_in_range(
            BinopMatcherInt64Matcher::right(m),
            &1,
            &63,
        ) && ((*BinopMatcherInt64Matcher::left(m)).base.base.is_word64_sar()
            || (*BinopMatcherInt64Matcher::left(m)).base.base.is_word64_shr())
        {
            rt::local!(
                mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
            );
            // If x >> K only shifted out zeros:
            // (x >> K) << L => x           if K == L
            // (x >> K) << L => x >> (K-L) if K > L
            // (x >> K) << L => x << (L-K)  if K < L
            // Since this is used for Smi untagging, we currently only need it for
            // signed shifts.
            if (*mleft).base.op() == MachineOperatorBuilder::word64_sar_shift_out_zeros(Self::machine(this))
                && IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_in_range(
                    BinopMatcherInt64Matcher::right(mleft),
                    &1,
                    &63,
                )
            {
                let x = (*BinopMatcherInt64Matcher::left(mleft)).base.base.node();
                let k = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(mleft)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                let l = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                if k == l {
                    return AdvancedReducer::replace(x);
                } else if k > l {
                    Node::replace_input(node, 0, x);
                    Node::replace_input(node, 1, Self::uint64_constant(this, k.wrapping_sub(l) as usize));
                    NodeProperties::change_op(node, MachineOperatorBuilder::word64_sar(Self::machine(this)));
                    return Reducer::changed(node).followed_by(Self::reduce_word64_sar(this, node));
                } else {
                    Node::replace_input(node, 0, x);
                    Node::replace_input(node, 1, Self::uint64_constant(this, l.wrapping_sub(k) as usize));
                    return Reducer::changed(node);
                }
            }
            // (x >>> K) << K => x & ~(2^K - 1)
            // (x >> K) << K => x & ~(2^K - 1)
            if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(
                BinopMatcherInt64Matcher::right(mleft),
                ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            ) {
                Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(mleft)).base.base.node());
                Node::replace_input(
                    node,
                    1,
                    Self::uint64_constant(
                        this,
                        usize::MAX.wrapping_shl(
                            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherInt64Matcher::right(m)
                                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ) as u32,
                        ),
                    ),
                );
                NodeProperties::change_op(node, MachineOperatorBuilder::word64_and(Self::machine(this)));
                return Reducer::changed(node).followed_by(Self::reduce_word64_and(this, node));
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_shr(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherUint32Matcher::construct(node));
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::right(m), &0) {
            // x >>> 0 => x
            return AdvancedReducer::replace((*BinopMatcherUint32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherUint32Matcher::is_foldable(m) {
            // K >>> K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::left(m)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) >> (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::right(m)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) & 31)) as i32,
            );
        }
        if (*BinopMatcherUint32Matcher::left(m)).base.base.is_word32_and()
            && (*BinopMatcherUint32Matcher::right(m)).base.has_resolved_value_2()
        {
            rt::local!(
                mleft = BinopMatcherUint32Matcher::construct((*BinopMatcherUint32Matcher::left(m)).base.base.node())
            );
            if (*BinopMatcherUint32Matcher::right(mleft)).base.has_resolved_value_2() {
                let shift = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::right(m)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) & 31;
                let mask = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::right(mleft)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                );
                if mask >> shift == 0 {
                    // (m >>> s) == 0 implies ((x & m) >>> s) == 0
                    return Self::replace_int32(this, 0);
                }
            }
        }
        Self::reduce_word32_shifts(this, node)
    }

    pub unsafe fn reduce_word64_shr(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherUint64Matcher::construct(node));
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::right(m), &0) {
            // x >>> 0 => x
            return AdvancedReducer::replace((*BinopMatcherUint64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherUint64Matcher::is_foldable_uint64_matcher(m) {
            // K >> K => K  (K stands for arbitrary constants)
            return Self::replace_int64(
                this,
                (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherUint64Matcher::left(m)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) >> (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherUint64Matcher::right(m)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) & 63)) as isize,
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word32_sar(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x >> 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K >> K => K  (K stands for arbitrary constants)
            return Self::replace_int32(
                this,
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::left(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) >> (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) & 31),
            );
        }
        if (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_shl() {
            rt::local!(
                mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            if NodeMatcher::is_comparison(BinopMatcherInt32Matcher::left(mleft) as *const NodeMatcher) {
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &31,
                ) && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(mleft),
                    &31,
                ) {
                    // Comparison << 31 >> 31 => 0 - Comparison
                    Node::replace_input(node, 0, Self::int32_constant(this, 0));
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                    NodeProperties::change_op(node, MachineOperatorBuilder::int32_sub(Self::machine(this)));
                    return Reducer::changed(node).followed_by(Self::reduce_int32_sub(this, node));
                }
            } else if (*BinopMatcherInt32Matcher::left(mleft)).base.base.is_load() {
                let rep = load_representation_of(Node::op((*BinopMatcherInt32Matcher::left(mleft)).base.base.node()));
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &24,
                ) && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(mleft),
                    &24,
                ) && rep.op_eq(MachineType::Int8())
                {
                    // Load[kMachInt8] << 24 >> 24 => Load[kMachInt8]
                    return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                }
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(m),
                    &16,
                ) && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                    BinopMatcherInt32Matcher::right(mleft),
                    &16,
                ) && rep.op_eq(MachineType::Int16())
                {
                    // Load[kMachInt16] << 16 >> 16 => Load[kMachInt8]
                    return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                }
            }
        }
        Self::reduce_word32_shifts(this, node)
    }

    pub unsafe fn reduce_word64_sar(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x >> 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            return Self::replace_int64(
                this,
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) >> (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) & 63),
            );
        }
        Reducer::no_change()
    }

    /// These reductions can be applied to operations of different word sizes.
    /// Use Word32Adapter or Word64Adapter to specialize for a particular one.
    pub unsafe fn reduce_word_n_and_word32_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x & 0  => 0
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &-1) {
            // x & -1 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &1) {
            // (x + x) & 1 => 0
            let mut left = (*BinopMatcherInt32Matcher::left(m)).base.base.node();
            while matches!(Node::opcode(left), IrOpcodeValue::TruncateInt64ToInt32)
                || matches!(Node::opcode(left), IrOpcodeValue::ChangeInt32ToInt64)
                || matches!(Node::opcode(left), IrOpcodeValue::ChangeUint32ToUint64)
            {
                left = Node::input_at(left, 0);
            }
            if (matches!(Node::opcode(left), IrOpcodeValue::Int32Add)
                || matches!(Node::opcode(left), IrOpcodeValue::Int64Add))
                && Node::input_at(left, 0) == Node::input_at(left, 1)
            {
                return Word32Adapter::replace_int_n(&raw mut a, 0);
            }
        }
        if NodeMatcher::is_comparison(BinopMatcherInt32Matcher::left(m) as *const NodeMatcher)
            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &1)
        {
            // CMP & 1 => CMP
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K & K  => K  (K stands for arbitrary constants)
            return Word32Adapter::replace_int_n(
                &raw mut a,
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::left(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) & *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x & x => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if Word32Adapter::is_word_n_and_int32_matcher(*BinopMatcherInt32Matcher::left(m))
            && (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2()
        {
            rt::local!(
                mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            if (*BinopMatcherInt32Matcher::right(mleft)).base.has_resolved_value_2() {
                // (x & K) & K => x & K
                Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
                Node::replace_input(
                    node,
                    1,
                    Word32Adapter::int_n_constant(
                        &raw mut a,
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) & *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(mleft)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ),
                    ),
                );
                return Reducer::changed(node).followed_by(Word32Adapter::reduce_word_n_and(&raw mut a, node));
            }
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_negative_power_of2(
            BinopMatcherInt32Matcher::right(m),
        ) {
            let mask = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherInt32Matcher::right(m) as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            );
            let neg_mask = negate_with_wraparound(mask);
            if Word32Adapter::is_word_n_shl(*BinopMatcherInt32Matcher::left(m)) {
                rt::local!(
                    mleft = BinopMatcherUint32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                );
                if (*BinopMatcherUint32Matcher::right(mleft)).base.has_resolved_value_2()
                    && (*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(mleft)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ) as usize
                        & (Word32Adapter::WORD_SIZE - 1))
                        >= count_trailing_zeros_i32(mask) as usize
                {
                    // (x << L) & (-1 << K) => x << L iff L >= K
                    return AdvancedReducer::replace((*mleft).base.node());
                }
            } else if Word32Adapter::is_int_n_add(*BinopMatcherInt32Matcher::left(m)) {
                rt::local!(
                    mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                );
                if (*BinopMatcherInt32Matcher::right(mleft)).base.has_resolved_value_2()
                    && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(mleft)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ) & mask)
                        == *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(mleft)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        )
                {
                    // (x + (K << L)) & (-1 << L) => (x & (-1 << L)) + (K << L)
                    Node::replace_input(
                        node,
                        0,
                        Word32Adapter::word_n_and(
                            &raw mut a,
                            (*BinopMatcherInt32Matcher::left(mleft)).base.base.node(),
                            (*BinopMatcherInt32Matcher::right(m)).base.base.node(),
                        ),
                    );
                    Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::right(mleft)).base.base.node());
                    NodeProperties::change_op(node, Word32Adapter::int_n_add(&raw mut a, Self::machine(this)));
                    return Reducer::changed(node).followed_by(Word32Adapter::reduce_int_n_add(&raw mut a, node));
                }
                if Word32Adapter::is_int_n_mul(*BinopMatcherInt32Matcher::left(mleft)) {
                    rt::local!(
                        mleftleft = BinopMatcherInt32Matcher::construct(
                            (*BinopMatcherInt32Matcher::left(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_multiple_of(
                        BinopMatcherInt32Matcher::right(mleftleft),
                        neg_mask,
                    ) {
                        // (y * (K << L) + x) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::replace_input(
                            node,
                            0,
                            Word32Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt32Matcher::right(mleft)).base.base.node(),
                                (*BinopMatcherInt32Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftleft).base.node());
                        NodeProperties::change_op(node, Word32Adapter::int_n_add(&raw mut a, Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word32Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
                if Word32Adapter::is_int_n_mul(*BinopMatcherInt32Matcher::right(mleft)) {
                    rt::local!(
                        mleftright = BinopMatcherInt32Matcher::construct(
                            (*BinopMatcherInt32Matcher::right(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_multiple_of(
                        BinopMatcherInt32Matcher::right(mleftright),
                        neg_mask,
                    ) {
                        // (x + y * (K << L)) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::replace_input(
                            node,
                            0,
                            Word32Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt32Matcher::left(mleft)).base.base.node(),
                                (*BinopMatcherInt32Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftright).base.node());
                        NodeProperties::change_op(node, Word32Adapter::int_n_add(&raw mut a, Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word32Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
                if Word32Adapter::is_word_n_shl(*BinopMatcherInt32Matcher::left(mleft)) {
                    rt::local!(
                        mleftleft = BinopMatcherInt32Matcher::construct(
                            (*BinopMatcherInt32Matcher::left(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                        BinopMatcherInt32Matcher::right(mleftleft),
                        &(count_trailing_zeros_i32(mask) as i32),
                    ) {
                        // (y << L + x) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::replace_input(
                            node,
                            0,
                            Word32Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt32Matcher::right(mleft)).base.base.node(),
                                (*BinopMatcherInt32Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftleft).base.node());
                        NodeProperties::change_op(node, Word32Adapter::int_n_add(&raw mut a, Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word32Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
                if Word32Adapter::is_word_n_shl(*BinopMatcherInt32Matcher::right(mleft)) {
                    rt::local!(
                        mleftright = BinopMatcherInt32Matcher::construct(
                            (*BinopMatcherInt32Matcher::right(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                        BinopMatcherInt32Matcher::right(mleftright),
                        &(count_trailing_zeros_i32(mask) as i32),
                    ) {
                        // (x + y << L) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::replace_input(
                            node,
                            0,
                            Word32Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt32Matcher::left(mleft)).base.base.node(),
                                (*BinopMatcherInt32Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftright).base.node());
                        NodeProperties::change_op(node, Word32Adapter::int_n_add(&raw mut a, Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word32Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
            } else if Word32Adapter::is_int_n_mul(*BinopMatcherInt32Matcher::left(m)) {
                rt::local!(
                    mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                );
                if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is_multiple_of(
                    BinopMatcherInt32Matcher::right(mleft),
                    neg_mask,
                ) {
                    // (x * (K << L)) & (-1 << L) => x * (K << L)
                    return AdvancedReducer::replace((*mleft).base.node());
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word_n_and_word64_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x & 0  => 0
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &-1) {
            // x & -1 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &1) {
            // (x + x) & 1 => 0
            let mut left = (*BinopMatcherInt64Matcher::left(m)).base.base.node();
            while matches!(Node::opcode(left), IrOpcodeValue::TruncateInt64ToInt32)
                || matches!(Node::opcode(left), IrOpcodeValue::ChangeInt32ToInt64)
                || matches!(Node::opcode(left), IrOpcodeValue::ChangeUint32ToUint64)
            {
                left = Node::input_at(left, 0);
            }
            if (matches!(Node::opcode(left), IrOpcodeValue::Int32Add)
                || matches!(Node::opcode(left), IrOpcodeValue::Int64Add))
                && Node::input_at(left, 0) == Node::input_at(left, 1)
            {
                return Word64Adapter::replace_int_n(&raw mut a, 0);
            }
        }
        if NodeMatcher::is_comparison(BinopMatcherInt64Matcher::left(m) as *const NodeMatcher)
            && IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &1)
        {
            // CMP & 1 => CMP
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K & K  => K  (K stands for arbitrary constants)
            return Word64Adapter::replace_int_n(
                &raw mut a,
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) & *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x & x => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if Word64Adapter::is_word_n_and_int64_matcher(BinopMatcherInt64Matcher::left(m))
            && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            )
        {
            rt::local!(
                mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
            );
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(mleft)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) {
                // (x & K) & K => x & K
                Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(mleft)).base.base.node());
                Node::replace_input(
                    node,
                    1,
                    Word64Adapter::int_n_constant(
                        &raw mut a,
                        *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::right(m)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ) & *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                            BinopMatcherInt64Matcher::right(mleft)
                                as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                        ),
                    ),
                );
                return Reducer::changed(node).followed_by(Word64Adapter::reduce_word_n_and(&raw mut a, node));
            }
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_negative_power_of2(
            BinopMatcherInt64Matcher::right(m),
        ) {
            let mask = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            );
            let neg_mask = overflowing_math::negate_with_wraparound(mask);
            if Word64Adapter::is_word_n_shl(BinopMatcherInt64Matcher::left(m)) {
                rt::local!(
                    mleft = BinopMatcherUint64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
                );
                if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherUint64Matcher::right(mleft)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) && (*ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherUint64Matcher::right(mleft)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) & (Word64Adapter::WORD_SIZE - 1))
                    >= count_trailing_zeros_isize(mask) as usize
                {
                    // (x << L) & (-1 << K) => x << L iff L >= K
                    return AdvancedReducer::replace((*mleft).base.node());
                }
            } else if Word64Adapter::is_int_n_add(BinopMatcherInt64Matcher::left(m)) {
                rt::local!(
                    mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
                );
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(mleft)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) && (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(mleft)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) & mask)
                    == *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(mleft)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    )
                {
                    // (x + (K << L)) & (-1 << L) => (x & (-1 << L)) + (K << L)
                    Node::replace_input(
                        node,
                        0,
                        Word64Adapter::word_n_and(
                            &raw mut a,
                            (*BinopMatcherInt64Matcher::left(mleft)).base.base.node(),
                            (*BinopMatcherInt64Matcher::right(m)).base.base.node(),
                        ),
                    );
                    Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::right(mleft)).base.base.node());
                    NodeProperties::change_op(node, Word64Adapter::int_n_add(Self::machine(this)));
                    return Reducer::changed(node).followed_by(Word64Adapter::reduce_int_n_add(&raw mut a, node));
                }
                if Word64Adapter::is_int_n_mul(BinopMatcherInt64Matcher::left(mleft)) {
                    rt::local!(
                        mleftleft = BinopMatcherInt64Matcher::construct(
                            (*BinopMatcherInt64Matcher::left(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_multiple_of(
                        BinopMatcherInt64Matcher::right(mleftleft),
                        neg_mask,
                    ) {
                        // (y * (K << L) + x) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::replace_input(
                            node,
                            0,
                            Word64Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt64Matcher::right(mleft)).base.base.node(),
                                (*BinopMatcherInt64Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftleft).base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word64Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
                if Word64Adapter::is_int_n_mul(BinopMatcherInt64Matcher::right(mleft)) {
                    rt::local!(
                        mleftright = BinopMatcherInt64Matcher::construct(
                            (*BinopMatcherInt64Matcher::right(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_multiple_of(
                        BinopMatcherInt64Matcher::right(mleftright),
                        neg_mask,
                    ) {
                        // (x + y * (K << L)) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::replace_input(
                            node,
                            0,
                            Word64Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt64Matcher::left(mleft)).base.base.node(),
                                (*BinopMatcherInt64Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftright).base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word64Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
                if Word64Adapter::is_word_n_shl(BinopMatcherInt64Matcher::left(mleft)) {
                    rt::local!(
                        mleftleft = BinopMatcherInt64Matcher::construct(
                            (*BinopMatcherInt64Matcher::left(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(
                        BinopMatcherInt64Matcher::right(mleftleft),
                        &(count_trailing_zeros_isize(mask) as isize),
                    ) {
                        // (y << L + x) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::replace_input(
                            node,
                            0,
                            Word64Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt64Matcher::right(mleft)).base.base.node(),
                                (*BinopMatcherInt64Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftleft).base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word64Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
                if Word64Adapter::is_word_n_shl(BinopMatcherInt64Matcher::right(mleft)) {
                    rt::local!(
                        mleftright = BinopMatcherInt64Matcher::construct(
                            (*BinopMatcherInt64Matcher::right(mleft)).base.base.node()
                        )
                    );
                    if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(
                        BinopMatcherInt64Matcher::right(mleftright),
                        &(count_trailing_zeros_isize(mask) as isize),
                    ) {
                        // (x + y << L) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::replace_input(
                            node,
                            0,
                            Word64Adapter::word_n_and(
                                &raw mut a,
                                (*BinopMatcherInt64Matcher::left(mleft)).base.base.node(),
                                (*BinopMatcherInt64Matcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::replace_input(node, 1, (*mleftright).base.node());
                        NodeProperties::change_op(node, Word64Adapter::int_n_add(Self::machine(this)));
                        return Reducer::changed(node).followed_by(Word64Adapter::reduce_int_n_add(&raw mut a, node));
                    }
                }
            } else if Word64Adapter::is_int_n_mul(BinopMatcherInt64Matcher::left(m)) {
                rt::local!(
                    mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
                );
                if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is_multiple_of(
                    BinopMatcherInt64Matcher::right(mleft),
                    neg_mask,
                ) {
                    // (x * (K << L)) & (-1 << L) => x * (K << L)
                    return AdvancedReducer::replace((*mleft).base.node());
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_uint_n_less_than_or_equal_word32_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m = BinopMatcherUint32Matcher::construct(node));
        let max_uint_n: u32 = u32::MAX;
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::left(m), &0) {
            // 0 <= x  =>  true
            return Self::replace_bool(this, true);
        }
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(
            BinopMatcherUint32Matcher::right(m),
            &raw const max_uint_n,
        ) {
            // x <= M  =>  true
            return Self::replace_bool(this, true);
        }
        if BinopMatcherUint32Matcher::is_foldable(m) {
            // K <= K  =>  K  (K stands for arbitrary constants)
            return Self::replace_bool(
                this,
                *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::left(m)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) <= *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::right(m)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherUint32Matcher::left_equals_right(m) {
            // x <= x  =>  true
            return Self::replace_bool(this, true);
        }
        if IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherUint32Matcher::right(m), &0) {
            // x <= 0  =>  x == 0
            NodeProperties::change_op(node, Word32Adapter::word_n_equal(Self::machine(this)));
            return Reducer::changed(node);
        }
        Word32Adapter::reduce_word_n_comparisons(&raw mut a, node)
    }

    pub unsafe fn reduce_uint_n_less_than_or_equal_word64_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m = BinopMatcherUint64Matcher::construct(node));
        let max_uint_n: usize = usize::MAX;
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::left(m), &0) {
            // 0 <= x  =>  true
            return Self::replace_bool(this, true);
        }
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(
            BinopMatcherUint64Matcher::right(m),
            &raw const max_uint_n,
        ) {
            // x <= M  =>  true
            return Self::replace_bool(this, true);
        }
        if BinopMatcherUint64Matcher::is_foldable_uint64_matcher(m) {
            // K <= K  =>  K  (K stands for arbitrary constants)
            return Self::replace_bool(
                this,
                *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherUint64Matcher::left(m)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) <= *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherUint64Matcher::right(m)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherUint64Matcher::left_equals_right(m) {
            // x <= x  =>  true
            return Self::replace_bool(this, true);
        }
        if IntMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherUint64Matcher::right(m), &0) {
            // x <= 0  =>  x == 0
            NodeProperties::change_op(node, Word64Adapter::word_n_equal(Self::machine(this)));
            return Reducer::changed(node);
        }
        Word64Adapter::reduce_word_n_comparisons(&raw mut a, node)
    }
}

/// Represents an operation of the form `(source & mask) == masked_value`.
/// where each bit set in masked_value also has to be set in mask.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitfieldCheck {
    pub source: *mut Node,
    pub mask: u32,
    pub masked_value: u32,
    pub truncate_from_64_bit: bool,
}

impl BitfieldCheck {
    #[inline]
    pub unsafe fn new(source: *mut Node, mask: u32, masked_value: u32, truncate_from_64_bit: bool) -> Self {
        let this = Self { source, mask, masked_value, truncate_from_64_bit };
        let _cmp = cmp_eq_impl_13::<u32, i32>(masked_value & !mask, 0);
        rt::check!(_cmp, v8_fatal, c"masked_value & ~mask == 0");
        this
    }

    #[inline]
    pub unsafe fn detect(node: *mut Node) -> optional_2<Self, OptionalMoveBaseBitfieldCheck> {
        // There are two patterns to check for here:
        // 1. Single-bit checks: `(val >> shift) & 1`, where:
        //    - the shift may be omitted, and/or
        //    - the result may be truncated from 64 to 32
        // 2. Equality checks: `(val & mask) == expected`, where:
        //    - val may be truncated from 64 to 32 before masking (see
        //      ReduceWordEqualForConstantRhs)
        if matches!(Node::opcode(node), IrOpcodeValue::Word32Equal) {
            rt::local!(eq = BinopMatcherUint32Matcher::construct(node));
            if (*BinopMatcherUint32Matcher::left(eq)).base.base.is_word32_and() {
                rt::local!(
                    mand =
                        BinopMatcherUint32Matcher::construct((*BinopMatcherUint32Matcher::left(eq)).base.base.node())
                );
                if (*BinopMatcherUint32Matcher::right(mand)).base.has_resolved_value_2()
                    && (*BinopMatcherUint32Matcher::right(eq)).base.has_resolved_value_2()
                {
                    let mask = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(mand)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    let masked_value = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(eq)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    if (masked_value & !mask) != 0 {
                        return optional_2::<Self, OptionalMoveBaseBitfieldCheck>::new();
                    }
                    if (*BinopMatcherUint32Matcher::left(mand)).base.base.is_truncate_int64_to_int32() {
                        return optional_2::from_v_3(&mut Self::new(
                            NodeProperties::get_value_input(
                                (*BinopMatcherUint32Matcher::left(mand)).base.base.node(),
                                0,
                            ),
                            mask,
                            masked_value,
                            true,
                        ));
                    } else {
                        return optional_2::from_v_3(&mut Self::new(
                            (*BinopMatcherUint32Matcher::left(mand)).base.base.node(),
                            mask,
                            masked_value,
                            false,
                        ));
                    }
                }
            }
        } else if matches!(Node::opcode(node), IrOpcodeValue::TruncateInt64ToInt32) {
            return Self::try_detect_shift_and_mask_one_bit_word64_adapter(NodeProperties::get_value_input(node, 0));
        } else {
            return Self::try_detect_shift_and_mask_one_bit_word32_adapter(node);
        }
        optional_2::<Self, OptionalMoveBaseBitfieldCheck>::new()
    }

    #[inline]
    pub unsafe fn try_combine(this: *mut Self, other: *const Self) -> optional_2<Self, OptionalMoveBaseBitfieldCheck> {
        if (*this).source != (*other).source || (*this).truncate_from_64_bit != (*other).truncate_from_64_bit {
            return optional_2::<Self, OptionalMoveBaseBitfieldCheck>::new();
        }
        let overlapping_bits = (*this).mask & (*other).mask;
        // It would be kind of strange to have any overlapping bits, but they can be
        // allowed as long as they don't require opposite values in the same
        // positions.
        if ((*this).masked_value & overlapping_bits) != ((*other).masked_value & overlapping_bits) {
            return optional_2::<Self, OptionalMoveBaseBitfieldCheck>::new();
        }
        optional_2::from_v_3(&mut Self::new(
            (*this).source,
            (*this).mask | (*other).mask,
            (*this).masked_value | (*other).masked_value,
            (*this).truncate_from_64_bit,
        ))
    }

    #[inline]
    pub unsafe fn try_detect_shift_and_mask_one_bit_word32_adapter(
        node: *mut Node,
    ) -> optional_2<Self, OptionalMoveBaseBitfieldCheck> {
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        if Word32Adapter::is_word_n_and_node_matcher(NodeMatcher::new(node)) {
            rt::local!(mand = BinopMatcherInt32Matcher::construct(node));
            if (*BinopMatcherInt32Matcher::right(mand)).base.has_resolved_value_2()
                && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(mand)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) == 1
            {
                if Word32Adapter::is_word_n_shr::<i32>(*BinopMatcherInt32Matcher::left(mand))
                    || Word32Adapter::is_word_n_sar::<i32>(*BinopMatcherInt32Matcher::left(mand))
                {
                    rt::local!(
                        shift = BinopMatcherUint32Matcher::construct(
                            (*BinopMatcherInt32Matcher::left(mand)).base.base.node()
                        )
                    );
                    if (*BinopMatcherUint32Matcher::right(shift)).base.has_resolved_value_2()
                        && *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherUint32Matcher::right(shift)
                                as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) < 32
                    {
                        let mask = 1i32.wrapping_shl(
                            *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                                BinopMatcherUint32Matcher::right(shift)
                                    as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                            ),
                        ) as u32;
                        return optional_2::from_v_3(&mut Self::new(
                            (*BinopMatcherUint32Matcher::left(shift)).base.base.node(),
                            mask,
                            mask,
                            Word32Adapter::WORD_SIZE == 64,
                        ));
                    }
                }
                return optional_2::from_v_3(&mut Self::new(
                    (*BinopMatcherInt32Matcher::left(mand)).base.base.node(),
                    1,
                    1,
                    Word32Adapter::WORD_SIZE == 64,
                ));
            }
        }
        optional_2::<Self, OptionalMoveBaseBitfieldCheck>::new()
    }

    #[inline]
    pub unsafe fn try_detect_shift_and_mask_one_bit_word64_adapter(
        node: *mut Node,
    ) -> optional_2<Self, OptionalMoveBaseBitfieldCheck> {
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        if Word64Adapter::is_word_n_and_node_matcher(NodeMatcher::new(node)) {
            rt::local!(mand = BinopMatcherInt64Matcher::construct(node));
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(mand)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                BinopMatcherInt64Matcher::right(mand)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) == 1
            {
                if Word64Adapter::is_word_n_shr::<isize>(BinopMatcherInt64Matcher::left(mand))
                    || Word64Adapter::is_word_n_sar::<isize>(BinopMatcherInt64Matcher::left(mand))
                {
                    rt::local!(
                        shift = BinopMatcherUint64Matcher::construct(
                            (*BinopMatcherInt64Matcher::left(mand)).base.base.node()
                        )
                    );
                    if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                        BinopMatcherUint64Matcher::right(shift)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) && *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(shift)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) < 32
                    {
                        let mask = 1i32.wrapping_shl(
                            *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                                BinopMatcherUint64Matcher::right(shift)
                                    as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                            ) as u32,
                        ) as u32;
                        return optional_2::from_v_3(&mut Self::new(
                            (*BinopMatcherUint64Matcher::left(shift)).base.base.node(),
                            mask,
                            mask,
                            Word64Adapter::WORD_SIZE == 64,
                        ));
                    }
                }
                return optional_2::from_v_3(&mut Self::new(
                    (*BinopMatcherInt64Matcher::left(mand)).base.base.node(),
                    1,
                    1,
                    Word64Adapter::WORD_SIZE == 64,
                ));
            }
        }
        optional_2::<Self, OptionalMoveBaseBitfieldCheck>::new()
    }
}

impl MachineOperatorReducer {
    pub unsafe fn reduce_word32_and(this: *mut Self, node: *mut Node) -> Reduction {
        let reduction = Self::reduce_word_n_and_word32_adapter(this, node);
        if reduction.changed() {
            return reduction;
        }
        // Attempt to detect multiple bitfield checks from the same bitfield struct
        // and fold them into a single check.
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        let mut right_bitfield = BitfieldCheck::detect((*BinopMatcherInt32Matcher::right(m)).base.base.node());
        if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::to_bool_4(&raw const right_bitfield) {
            let mut left_bitfield = BitfieldCheck::detect((*BinopMatcherInt32Matcher::left(m)).base.base.node());
            if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::to_bool_4(&raw const left_bitfield) {
                let mut combined_bitfield = BitfieldCheck::try_combine(
                    optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::arrow_mut_4(&raw mut left_bitfield),
                    optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::deref_mut_4(&raw mut right_bitfield),
                );
                if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::to_bool_4(&raw const combined_bitfield) {
                    let mut source = (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::arrow_mut_4(
                        &raw mut combined_bitfield,
                    ))
                    .source;
                    if (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::arrow_mut_4(
                        &raw mut combined_bitfield,
                    ))
                    .truncate_from_64_bit
                    {
                        source = Self::truncate_int64_to_int32(this, source);
                    }
                    Node::replace_input(
                        node,
                        0,
                        Self::word32_and(
                            this,
                            source,
                            (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::arrow_mut_4(
                                &raw mut combined_bitfield,
                            ))
                            .mask,
                        ),
                    );
                    Node::replace_input(
                        node,
                        1,
                        Self::int32_constant(
                            this,
                            (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck>::arrow_mut_4(
                                &raw mut combined_bitfield,
                            ))
                            .masked_value as i32,
                        ),
                    );
                    NodeProperties::change_op(node, MachineOperatorBuilder::word32_equal(Self::machine(this)));
                    return Reducer::changed(node).followed_by(Self::reduce_word32_equal(this, node));
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word64_and(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_word_n_and_word64_adapter(this, node)
    }

    pub unsafe fn try_match_word32_ror(this: *mut Self, node: *mut Node) -> Reduction {
        // Recognize rotation, we are matching and transforming as follows:
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if y & 31 != 0
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if y & 31 != 0
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // multiples of 32.

        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        let shl: *mut Node;
        let shr: *mut Node;
        if (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_shl()
            && (*BinopMatcherInt32Matcher::right(m)).base.base.is_word32_shr()
        {
            shl = (*BinopMatcherInt32Matcher::left(m)).base.base.node();
            shr = (*BinopMatcherInt32Matcher::right(m)).base.base.node();
        } else if (*BinopMatcherInt32Matcher::left(m)).base.base.is_word32_shr()
            && (*BinopMatcherInt32Matcher::right(m)).base.base.is_word32_shl()
        {
            shl = (*BinopMatcherInt32Matcher::right(m)).base.base.node();
            shr = (*BinopMatcherInt32Matcher::left(m)).base.base.node();
        } else {
            return Reducer::no_change();
        }
        rt::local!(mshl = BinopMatcherInt32Matcher::construct(shl));
        rt::local!(mshr = BinopMatcherInt32Matcher::construct(shr));
        if (*BinopMatcherInt32Matcher::left(mshl)).base.base.node()
            != (*BinopMatcherInt32Matcher::left(mshr)).base.base.node()
        {
            return Reducer::no_change();
        }
        if (*BinopMatcherInt32Matcher::right(mshl)).base.has_resolved_value_2()
            && (*BinopMatcherInt32Matcher::right(mshr)).base.has_resolved_value_2()
        {
            // Case where y is a constant.
            if (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                BinopMatcherInt32Matcher::right(mshl)
                    as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ))
            .wrapping_add(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(mshr)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
            ) != 32
            {
                return Reducer::no_change();
            }
            if matches!(Node::opcode(node), IrOpcodeValue::Word32Xor)
                && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(mshl)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) & 31)
                    == 0
            {
                return Reducer::no_change();
            }
        } else {
            let sub: *mut Node;
            let y: *mut Node;
            if (*BinopMatcherInt32Matcher::right(mshl)).base.base.is_int32_sub() {
                sub = (*BinopMatcherInt32Matcher::right(mshl)).base.base.node();
                y = (*BinopMatcherInt32Matcher::right(mshr)).base.base.node();
            } else if (*BinopMatcherInt32Matcher::right(mshr)).base.base.is_int32_sub() {
                sub = (*BinopMatcherInt32Matcher::right(mshr)).base.base.node();
                y = (*BinopMatcherInt32Matcher::right(mshl)).base.base.node();
            } else {
                return Reducer::no_change();
            }
            rt::local!(msub = BinopMatcherInt32Matcher::construct(sub));
            if !IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                BinopMatcherInt32Matcher::left(msub),
                &32,
            ) || (*BinopMatcherInt32Matcher::right(msub)).base.base.node() != y
            {
                return Reducer::no_change();
            }
            if matches!(Node::opcode(node), IrOpcodeValue::Word32Xor) {
                // Can't guarantee y & 31 != 0.
                return Reducer::no_change();
            }
        }
        Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mshl)).base.base.node());
        Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::right(mshr)).base.base.node());
        NodeProperties::change_op(node, MachineOperatorBuilder::word32_ror(Self::machine(this)));
        Reducer::changed(node)
    }

    pub unsafe fn reduce_word_n_or_word32_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x | 0  => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &-1) {
            // x | -1 => -1
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::right(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K | K  => K  (K stands for arbitrary constants)
            return Word32Adapter::replace_int_n(
                &raw mut a,
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::left(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) | *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x | x => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
        // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
            if Word32Adapter::is_word_n_and_int32_matcher(*BinopMatcherInt32Matcher::left(m)) {
                rt::local!(
                    mand = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                );
                if (*BinopMatcherInt32Matcher::right(mand)).base.has_resolved_value_2() {
                    if (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ) | *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(mand)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    )) == -1
                    {
                        Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(mand)).base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
        }
        Word32Adapter::try_match_word_n_ror(&raw mut a, node)
    }

    pub unsafe fn reduce_word_n_or_word64_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x | 0  => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &-1) {
            // x | -1 => -1
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::right(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K | K  => K  (K stands for arbitrary constants)
            return Word64Adapter::replace_int_n(
                &raw mut a,
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) | *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x | x => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
        // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            if Word64Adapter::is_word_n_and_int64_matcher(BinopMatcherInt64Matcher::left(m)) {
                rt::local!(
                    mand = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
                );
                if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherInt64Matcher::right(mand)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) {
                    if (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ) | *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(mand)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    )) == -1
                    {
                        Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(mand)).base.base.node());
                        return Reducer::changed(node);
                    }
                }
            }
        }
        Word64Adapter::try_match_word_n_ror(&raw mut a, node)
    }

    pub unsafe fn reduce_word32_or(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_word_n_or_word32_adapter(this, node)
    }

    pub unsafe fn reduce_word64_or(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_word_n_or_word64_adapter(this, node)
    }

    pub unsafe fn reduce_word_n_xor_word32_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0) {
            // x ^ 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K ^ K => K  (K stands for arbitrary constants)
            return Word32Adapter::replace_int_n(
                &raw mut a,
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::left(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) ^ *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x ^ x => 0
            return AdvancedReducer::replace(Word32Adapter::int_n_constant(&raw mut a, 0));
        }
        if Word32Adapter::is_word_n_xor(*BinopMatcherInt32Matcher::left(m))
            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &-1)
        {
            rt::local!(
                mleft = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            if IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(
                BinopMatcherInt32Matcher::right(mleft),
                &-1,
            ) {
                // (x ^ -1) ^ -1 => x
                return AdvancedReducer::replace((*BinopMatcherInt32Matcher::left(mleft)).base.base.node());
            }
        }
        Word32Adapter::try_match_word_n_ror(&raw mut a, node)
    }

    pub unsafe fn reduce_word_n_xor_word64_adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0) {
            // x ^ 0 => x
            return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(m)).base.base.node());
        }
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K ^ K => K  (K stands for arbitrary constants)
            return Word64Adapter::replace_int_n(
                &raw mut a,
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) ^ *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            );
        }
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x ^ x => 0
            return AdvancedReducer::replace(Word64Adapter::int_n_constant(&raw mut a, 0));
        }
        if Word64Adapter::is_word_n_xor(BinopMatcherInt64Matcher::left(m))
            && IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &-1)
        {
            rt::local!(
                mleft = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
            );
            if IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(
                BinopMatcherInt64Matcher::right(mleft),
                &-1,
            ) {
                // (x ^ -1) ^ -1 => x
                return AdvancedReducer::replace((*BinopMatcherInt64Matcher::left(mleft)).base.base.node());
            }
        }
        Word64Adapter::try_match_word_n_ror(&raw mut a, node)
    }

    pub unsafe fn reduce_word32_xor(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if (*BinopMatcherInt32Matcher::right(m)).base.base.is_word32_equal()
            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::left(m), &1)
        {
            return AdvancedReducer::replace(Self::word32_equal(
                this,
                (*BinopMatcherInt32Matcher::right(m)).base.base.node(),
                Self::int32_constant(this, 0),
            ));
        }
        Self::reduce_word_n_xor_word32_adapter(this, node)
    }

    pub unsafe fn reduce_word64_xor(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_word_n_xor_word64_adapter(this, node)
    }

    pub unsafe fn reduce_word32_equal(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if BinopMatcherInt32Matcher::is_foldable(m) {
            // K == K => K  (K stands for arbitrary constants)
            return Self::replace_bool(
                this,
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::left(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) == *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
            );
        }
        if (*BinopMatcherInt32Matcher::left(m)).base.base.is_int32_sub()
            && IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(BinopMatcherInt32Matcher::right(m), &0)
        {
            // x - y == 0 => x == y
            rt::local!(
                msub = BinopMatcherInt32Matcher::construct((*BinopMatcherInt32Matcher::left(m)).base.base.node())
            );
            Node::replace_input(node, 0, (*BinopMatcherInt32Matcher::left(msub)).base.base.node());
            Node::replace_input(node, 1, (*BinopMatcherInt32Matcher::right(msub)).base.base.node());
            return Reducer::changed(node);
        }
        // TODO(turbofan): fold HeapConstant, ExternalReference, pointer compares
        if BinopMatcherInt32Matcher::left_equals_right(m) {
            // x == x => true
            return Self::replace_bool(this, true);
        }
        if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
            let mut replacements = OptionalNodeU32::new();
            if (*BinopMatcherInt32Matcher::left(m)).base.base.is_truncate_int64_to_int32() {
                OptionalNodeU32::assign_move(
                    &raw mut replacements,
                    &mut Self::reduce_word_equal_for_constant_rhs_word64_adapter_u32(
                        this,
                        NodeProperties::get_value_input((*BinopMatcherInt32Matcher::left(m)).base.base.node(), 0),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) as u32,
                    ),
                );
            } else {
                OptionalNodeU32::assign_move(
                    &raw mut replacements,
                    &mut Self::reduce_word_equal_for_constant_rhs_word32_adapter(
                        this,
                        (*BinopMatcherInt32Matcher::left(m)).base.base.node(),
                        *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            BinopMatcherInt32Matcher::right(m)
                                as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                        ) as u32,
                    ),
                );
            }
            if OptionalNodeU32::to_bool_4(&raw const replacements) {
                Node::replace_input(node, 0, (*OptionalNodeU32::arrow_mut_4(&raw mut replacements)).first);
                Node::replace_input(
                    node,
                    1,
                    Self::uint32_constant(this, (*OptionalNodeU32::arrow_mut_4(&raw mut replacements)).second),
                );
                return Reducer::changed(node);
            }
            // Simplifying (x+k1)==k2 into x==k2-k1.
            if (*BinopMatcherInt32Matcher::left(m)).base.base.is_int32_add()
                && (*BinopMatcherInt32Matcher::right(m)).base.base.is_int32_constant()
            {
                rt::local!(
                    AddMatcherInt32BinopMatcher,
                    m_add = AddMatcherInt32BinopMatcher::construct::<
                        { AddMatcherInt32BinopMatcher::SUB_OPCODE as u32 },
                        { AddMatcherInt32BinopMatcher::ADD_OPCODE as u32 },
                    >((*BinopMatcherInt32Matcher::left(m)).base.base.node())
                );
                if (*BinopMatcherInt32Matcher::right(m_add as *const BinopMatcherInt32Matcher))
                    .base
                    .base
                    .is_int32_constant()
                {
                    let lte_right = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    let add_right = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherInt32Matcher::right(m_add as *const BinopMatcherInt32Matcher)
                            as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    // No need to consider overflow in this condition (==).
                    Node::replace_input(
                        node,
                        0,
                        (*BinopMatcherInt32Matcher::left(m_add as *const BinopMatcherInt32Matcher)).base.base.node(),
                    );
                    Node::replace_input(node, 1, Self::int32_constant(this, lte_right.wrapping_sub(add_right)));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_word64_equal(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if BinopMatcherInt64Matcher::is_foldable_int64_matcher(m) {
            // K == K => K  (K stands for arbitrary constants)
            return Self::replace_bool(
                this,
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::left(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) == *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ),
            );
        }
        if (*BinopMatcherInt64Matcher::left(m)).base.base.is_int64_sub()
            && IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(BinopMatcherInt64Matcher::right(m), &0)
        {
            // x - y == 0 => x == y
            rt::local!(
                msub = BinopMatcherInt64Matcher::construct((*BinopMatcherInt64Matcher::left(m)).base.base.node())
            );
            Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(msub)).base.base.node());
            Node::replace_input(node, 1, (*BinopMatcherInt64Matcher::right(msub)).base.base.node());
            return Reducer::changed(node);
        }
        // TODO(turbofan): fold HeapConstant, ExternalReference, pointer compares
        if BinopMatcherInt64Matcher::left_equals_right(m) {
            // x == x => true
            return Self::replace_bool(this, true);
        }
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            BinopMatcherInt64Matcher::right(m) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) {
            let mut replacements = Self::reduce_word_equal_for_constant_rhs_word64_adapter_usize(
                this,
                (*BinopMatcherInt64Matcher::left(m)).base.base.node(),
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) as usize,
            );
            if OptionalNodeUsize::to_bool_4(&raw const replacements) {
                Node::replace_input(node, 0, (*OptionalNodeUsize::arrow_mut_4(&raw mut replacements)).first);
                Node::replace_input(
                    node,
                    1,
                    Self::uint64_constant(this, (*OptionalNodeUsize::arrow_mut_4(&raw mut replacements)).second),
                );
                return Reducer::changed(node);
            }
            // Simplifying (x+k1)==k2 into x==k2-k1.
            if (*BinopMatcherInt64Matcher::left(m)).base.base.is_int64_add()
                && (*BinopMatcherInt64Matcher::right(m)).base.base.is_int64_constant()
            {
                rt::local!(
                    AddMatcherInt64BinopMatcher,
                    m_add = AddMatcherInt64BinopMatcher::construct::<
                        { AddMatcherInt64BinopMatcher::SUB_OPCODE as u32 },
                        { AddMatcherInt64BinopMatcher::ADD_OPCODE as u32 },
                    >((*BinopMatcherInt64Matcher::left(m)).base.base.node())
                );
                if (*BinopMatcherInt64Matcher::right(m_add as *const BinopMatcherInt64Matcher))
                    .base
                    .base
                    .is_int64_constant()
                {
                    let lte_right = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    );
                    let add_right = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherInt64Matcher::right(m_add as *const BinopMatcherInt64Matcher)
                            as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    );
                    // No need to consider overflow in this condition (==).
                    Node::replace_input(
                        node,
                        0,
                        (*BinopMatcherInt64Matcher::left(m_add as *const BinopMatcherInt64Matcher)).base.base.node(),
                    );
                    Node::replace_input(node, 1, Self::int64_constant(this, lte_right.wrapping_sub(add_right)));
                    return Reducer::changed(node);
                }
            }
            // If int64_constant(c) can be casted from an int32_constant:
            // -------------------------------------------------
            // word64_equal(Int32ToInt64(a), int64_constant(c))
            // ====>
            // word32_equal(a,int32_constant(c))
            // -------------------------------------------------
            if (*BinopMatcherInt64Matcher::left(m)).base.base.is_change_int32_to_int64() {
                let right_value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                // int64_constant can be casted from an int32_constant
                if right_value == right_value as i32 as isize {
                    NodeProperties::change_op(node, MachineOperatorBuilder::word32_equal(Self::machine(this)));
                    Node::replace_input(node, 0, (*BinopMatcherInt64Matcher::left(m)).base.base.input_at(0));
                    Node::replace_input(node, 1, Self::int32_constant(this, right_value as i32));
                    return Reducer::changed(node);
                } else {
                    // Always false, change node op to zero(false).
                    Node::trim_input_count(node, 0);
                    NodeProperties::change_op(node, CommonOperatorBuilder::int32_constant(Self::common(this), 0));
                    return Reducer::changed(node);
                }
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_float64_insert_low_word32(this: *mut Self, node: *mut Node) -> Reduction {
        let mlhs = BoxedFloatMatcher::new(Node::input_at(node, 0));
        let mrhs = IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 1));
        if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(&raw const mlhs.base)
            && mrhs.base.has_resolved_value_2()
        {
            return Self::replace_float64(
                this,
                bit_cast::<usize, f64>(
                    &((bit_cast::<Float64, usize>(
                        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::resolved_value(
                            &raw const mlhs.base,
                        ),
                    ) & 0xFFFFFFFF00000000)
                        | *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const mrhs.base,
                        ) as usize),
                ),
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_float64_insert_high_word32(this: *mut Self, node: *mut Node) -> Reduction {
        let mlhs = BoxedFloatMatcher::new(Node::input_at(node, 0));
        let mrhs = IntMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new(Node::input_at(node, 1));
        if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(&raw const mlhs.base)
            && mrhs.base.has_resolved_value_2()
        {
            return Self::replace_float64(
                this,
                bit_cast::<usize, f64>(
                    &((bit_cast::<Float64, usize>(
                        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::resolved_value(
                            &raw const mlhs.base,
                        ),
                    ) & 0xFFFFFFFF)
                        | ((*ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                            &raw const mrhs.base,
                        ) as usize)
                            << 32)),
                ),
            );
        }
        Reducer::no_change()
    }
}

pub unsafe fn is_float64_representable_as_float32(m: *const BoxedFloatMatcher) -> bool {
    if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
        m as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
    ) {
        let v = BoxedFloatMatcher::scalar_value(m);
        return double_to_float32(v) as f64 == v;
    }
    false
}

impl MachineOperatorReducer {
    pub unsafe fn reduce_float64_compare(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m = BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::construct(node));
        if BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::is_foldable_float64_matcher(m) {
            match Node::opcode(node) {
                IrOpcodeValue::Float64Equal => {
                    return Self::replace_bool(
                        this,
                        BoxedFloatMatcher::scalar_value(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m))
                            == BoxedFloatMatcher::scalar_value(BinopMatcher::<
                                BoxedFloatMatcher,
                                { MachineRepresentation::Float64 as u8 },
                            >::right(m)),
                    );
                }
                IrOpcodeValue::Float64LessThan => {
                    return Self::replace_bool(
                        this,
                        BoxedFloatMatcher::scalar_value(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m))
                            < BoxedFloatMatcher::scalar_value(BinopMatcher::<
                                BoxedFloatMatcher,
                                { MachineRepresentation::Float64 as u8 },
                            >::right(m)),
                    );
                }
                IrOpcodeValue::Float64LessThanOrEqual => {
                    return Self::replace_bool(
                        this,
                        BoxedFloatMatcher::scalar_value(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m))
                            <= BoxedFloatMatcher::scalar_value(BinopMatcher::<
                                BoxedFloatMatcher,
                                { MachineRepresentation::Float64 as u8 },
                            >::right(m)),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        } else if ((*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
            .base
            .base
            .is_change_float32_to_float64()
            && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))
                .base
                .base
                .is_change_float32_to_float64())
            || ((*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                .base
                .base
                .is_change_float32_to_float64()
                && is_float64_representable_as_float32(BinopMatcher::<
                    BoxedFloatMatcher,
                    { MachineRepresentation::Float64 as u8 },
                >::right(m)))
            || (is_float64_representable_as_float32(BinopMatcher::<
                BoxedFloatMatcher,
                { MachineRepresentation::Float64 as u8 },
            >::left(m))
                && (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))
                    .base
                    .base
                    .is_change_float32_to_float64())
        {
            // As all Float32 values have an exact representation in Float64, comparing
            // two Float64 values both converted from Float32 is equivalent to comparing
            // the original Float32s, so we can ignore the conversions. We can also
            // reduce comparisons of converted Float64 values against constants that
            // can be represented exactly as Float32.
            match Node::opcode(node) {
                IrOpcodeValue::Float64Equal => {
                    NodeProperties::change_op(node, MachineOperatorBuilder::float32_equal(Self::machine(this)));
                }
                IrOpcodeValue::Float64LessThan => {
                    NodeProperties::change_op(node, MachineOperatorBuilder::float32_less_than(Self::machine(this)));
                }
                IrOpcodeValue::Float64LessThanOrEqual => {
                    NodeProperties::change_op(
                        node,
                        MachineOperatorBuilder::float32_less_than_or_equal(Self::machine(this)),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
            Node::replace_input(
                node,
                0,
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m)
                        as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
                ) {
                    Self::float32_constant(
                        this,
                        BoxedFloatMatcher::scalar_value(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::left(m)) as f32,
                    )
                } else {
                    (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::left(m))
                        .base
                        .base
                        .input_at(0)
                },
            );
            Node::replace_input(
                node,
                1,
                if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
                    BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m)
                        as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
                ) {
                    Self::float32_constant(
                        this,
                        BoxedFloatMatcher::scalar_value(BinopMatcher::<
                            BoxedFloatMatcher,
                            { MachineRepresentation::Float64 as u8 },
                        >::right(m)) as f32,
                    )
                } else {
                    (*BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::right(m))
                        .base
                        .base
                        .input_at(0)
                },
            );
            return Reducer::changed(node);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_float64_round_down(this: *mut Self, node: *mut Node) -> Reduction {
        let m = BoxedFloatMatcher::new(Node::input_at(node, 0));
        if ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            return Self::replace_float64(this, rt::math::floor(BoxedFloatMatcher::scalar_value(&raw const m)));
        }
        Reducer::no_change()
    }
}

/// Returns true if |node| is a constant whose value is 0.
pub unsafe fn is_zero(node: *mut Node) -> bool {
    match Node::opcode(node) {
        IrOpcodeValue::Int32Constant => {
            let m = IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::new(node);
            return IntMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::is(&raw const m, &0);
        }
        IrOpcodeValue::Int64Constant => {
            let m = IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::new(node);
            return IntMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::is(&raw const m, &0);
        }
        _ => {}
    }
    false
}

/// If |node| is of the form "x == 0", then return "x" (in order to remove the
/// "== 0" part).
pub unsafe fn try_get_inverted_condition(cond: *mut Node) -> optional<*mut Node> {
    if matches!(Node::opcode(cond), IrOpcodeValue::Word32Equal) {
        rt::local!(m = BinopMatcherInt32Matcher::construct(cond));
        if is_zero((*BinopMatcherInt32Matcher::right(m)).base.base.node()) {
            return optional::from_v((*BinopMatcherInt32Matcher::left(m)).base.base.node());
        }
    }
    optional::from_nullopt_t_nullopt_t_3(NULLOPT)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedCondition {
    pub condition: *mut Node,
    pub is_inverted: bool,
}

/// Tries to simplifies |cond| by removing all top-level "== 0". Everytime such a
/// construction is removed, the meaning of the comparison is inverted. This is
/// recorded by the variable |is_inverted| throughout this function, and returned
/// at the end. If |is_inverted| is true at the end, the caller should invert the
/// if/else branches following the comparison.
pub unsafe fn try_simplify_compare_zero(mut cond: *mut Node) -> optional<SimplifiedCondition> {
    let mut is_inverted = false;
    let mut changed = false;
    let mut new_cond = optional::<*mut Node>::new_4();
    while (*{
        new_cond = try_get_inverted_condition(cond);
        &raw mut new_cond
    })
    .base
    .base
    .base
    .base
    .base
    .has_value()
    {
        cond = *optional::<*mut Node>::deref_mut(&raw mut new_cond);
        is_inverted = !is_inverted;
        changed = true;
    }
    if changed {
        optional::<SimplifiedCondition>::from_v(SimplifiedCondition { condition: cond, is_inverted })
    } else {
        optional::<SimplifiedCondition>::new()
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
pub unsafe fn try_simplify_compare_for_test_bit(cond: *mut Node) -> *mut Node {
    if !matches!(Node::opcode(cond), IrOpcodeValue::Word32Equal) {
        return std::ptr::null_mut::<Node>();
    }
    let word_equal_left = Node::input_at(cond, 0);
    let word_equal_right = Node::input_at(cond, 1);
    if !matches!(Node::opcode(word_equal_left), IrOpcodeValue::Word32And)
        || !matches!(Node::opcode(word_equal_right), IrOpcodeValue::Int32Constant)
    {
        return std::ptr::null_mut::<Node>();
    }
    let word_and_right = Node::input_at(word_equal_left, 1);
    if !matches!(Node::opcode(word_and_right), IrOpcodeValue::Int32Constant) {
        return std::ptr::null_mut::<Node>();
    }
    let a = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(word_and_right));
    let b = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(word_equal_right));
    if a != b || !is_power_of_two_i32(a) {
        return std::ptr::null_mut::<Node>();
    }
    word_equal_left
}

impl MachineOperatorReducer {
    /// Helper for simplify_branch; swaps the if/else of a branch.
    pub unsafe fn swap_branches(this: *mut Self, node: *mut Node) {
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            match Node::opcode(use_) {
                IrOpcodeValue::IfTrue => {
                    NodeProperties::change_op(use_, CommonOperatorBuilder::if_false(Self::common(this)));
                }
                IrOpcodeValue::IfFalse => {
                    NodeProperties::change_op(use_, CommonOperatorBuilder::if_true(Self::common(this)));
                }
                _ => {
                    unreachable!();
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        NodeProperties::change_op(
            node,
            CommonOperatorBuilder::branch(
                Self::common(this),
                negate_branch_hint(branch_hint_of(Node::op(node))),
                BranchSemantics::Unspecified,
            ),
        );
    }

    /// Tries to simplify "if(x == 0)" by removing the "== 0" and inverting
    /// branches.
    /// If |node| is a branch, removes all top-level 32-bit "== 0" from |node|.
    pub unsafe fn simplify_branch(this: *mut Self, node: *mut Node) -> Reduction {
        let cond = Node::input_at(node, 0);
        let mut simplified = try_simplify_compare_zero(cond);
        if optional::<SimplifiedCondition>::to_bool_2(&raw const simplified) {
            Node::replace_input(node, 0, (*optional::<SimplifiedCondition>::arrow_mut(&raw mut simplified)).condition);
            if (*optional::<SimplifiedCondition>::arrow_mut(&raw mut simplified)).is_inverted {
                match Node::opcode(node) {
                    IrOpcodeValue::Branch => {
                        Self::swap_branches(this, node);
                    }
                    IrOpcodeValue::TrapIf => {
                        let has_frame_state = Operator::value_input_count(Node::op(node)) > 1;
                        NodeProperties::change_op(
                            node,
                            CommonOperatorBuilder::trap_unless(
                                Self::common(this),
                                trap_id_of(Node::op(node)),
                                has_frame_state,
                            ),
                        );
                    }
                    IrOpcodeValue::TrapUnless => {
                        let has_frame_state = Operator::value_input_count(Node::op(node)) > 1;
                        NodeProperties::change_op(
                            node,
                            CommonOperatorBuilder::trap_if(
                                Self::common(this),
                                trap_id_of(Node::op(node)),
                                has_frame_state,
                            ),
                        );
                    }
                    IrOpcodeValue::DeoptimizeIf => {
                        let p = *deoptimize_parameters_of(Node::op(node));
                        NodeProperties::change_op(
                            node,
                            CommonOperatorBuilder::deoptimize_unless(
                                Self::common(this),
                                DeoptimizeParameters::reason(&raw const p),
                                DeoptimizeParameters::feedback(&raw const p),
                            ),
                        );
                    }
                    IrOpcodeValue::DeoptimizeUnless => {
                        let p = *deoptimize_parameters_of(Node::op(node));
                        NodeProperties::change_op(
                            node,
                            CommonOperatorBuilder::deoptimize_if(
                                Self::common(this),
                                DeoptimizeParameters::reason(&raw const p),
                                DeoptimizeParameters::feedback(&raw const p),
                            ),
                        );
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
                Node::replace_input(node, 0, new_cond);
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_conditional(this: *mut Self, node: *mut Node) -> Reduction {
        // This reducer only applies operator reductions to the branch condition.
        // Reductions involving control flow happen elsewhere. Non-zero inputs are
        // considered true in all conditional ops.
        let condition = NodeMatcher::new(NodeProperties::get_value_input(node, 0));
        let mut reduction = Reducer::no_change();
        if condition.is_truncate_int64_to_int32() {
            let mut replacement = Self::reduce_conditional_n::<Word64Adapter>(this, condition.node());
            if replacement.to_bool() {
                NodeProperties::replace_value_input(node, *optional::<*mut Node>::deref_mut(&raw mut replacement), 0);
                reduction = Reducer::changed(node);
            }
        } else {
            let mut replacement = Self::reduce_conditional_n::<Word32Adapter>(this, node);
            if replacement.to_bool() {
                NodeProperties::replace_value_input(node, *optional::<*mut Node>::deref_mut(&raw mut replacement), 0);
                reduction = Reducer::changed(node);
            }
        }
        reduction.followed_by(Self::simplify_branch(this, node))
    }

    /// Helper for reduce_conditional. Does not perform the actual reduction; just
    /// returns a new Node that could be used as the input to the condition.
    pub unsafe fn reduce_conditional_n<WordNAdapter: Copy>(this: *mut Self, node: *mut Node) -> optional<*mut Node>
    where
        Self: ReduceWordEqualForConstantRhs<WordNAdapter>,
    {
        let condition = NodeMatcher::new(NodeProperties::get_value_input(node, 0));
        // Branch conditions are 32-bit comparisons against zero, so they are the
        // opposite of a 32-bit `x == 0` node. To avoid repetition, we can reuse logic
        // for word32_equal: if `x == 0` can reduce to `y == 0`, then branch(x) can
        // reduce to branch(y).
        let mut replacements =
            <Self as ReduceWordEqualForConstantRhs<WordNAdapter>>::reduce_word_equal_for_constant_rhs(
                this,
                condition.node(),
                0,
            );
        if OptionalNodeU32::to_bool_4(&raw const replacements)
            && (*OptionalNodeU32::arrow_mut_4(&raw mut replacements)).second == 0
        {
            return optional::from_v_ref((*OptionalNodeU32::arrow_mut_4(&raw mut replacements)).first);
        }
        optional::new_4()
    }
}

pub trait ReduceWordEqualForConstantRhs<WordNAdapter>: Sized {
    unsafe fn reduce_word_equal_for_constant_rhs(
        this: *mut MachineOperatorReducer,
        lhs: *mut Node,
        rhs: u32,
    ) -> OptionalNodeU32;
}

impl MachineOperatorReducer {
    /// Helper for finding a reduced equality condition. Does not perform the
    /// actual reduction; just returns a new pair that could be compared for the
    /// same outcome. uintN_t corresponds to the size of the Equal operator, and
    /// thus the size of rhs. While the size of the WordNAdaptor corresponds to the
    /// size of lhs, with the sizes being different for
    /// word32_equal(truncate_int64_to_int32(lhs), rhs).
    pub unsafe fn reduce_word_equal_for_constant_rhs_word32_adapter(
        this: *mut Self,
        lhs: *mut Node,
        rhs: u32,
    ) -> OptionalNodeU32 {
        if Word32Adapter::is_word_n_and_node_matcher(NodeMatcher::new(lhs)) {
            rt::local!(mand = BinopMatcherUint32Matcher::construct(lhs));
            if (Word32Adapter::is_word_n_shr::<u32>(*BinopMatcherUint32Matcher::left(mand))
                || Word32Adapter::is_word_n_sar::<u32>(*BinopMatcherUint32Matcher::left(mand)))
                && (*BinopMatcherUint32Matcher::right(mand)).base.has_resolved_value_2()
            {
                rt::local!(
                    mshift =
                        BinopMatcherUint32Matcher::construct((*BinopMatcherUint32Matcher::left(mand)).base.base.node())
                );
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if (*BinopMatcherUint32Matcher::right(mshift)).base.has_resolved_value_2() {
                    let shift_bits = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(mshift)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    let mask = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        BinopMatcherUint32Matcher::right(mand)
                            as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                    );
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= count_leading_zeros_u32(mask)
                        && shift_bits <= count_leading_zeros_u32(rhs)
                        && mask.wrapping_shl(shift_bits) <= u32::MAX
                    {
                        let mut new_input = (*BinopMatcherUint32Matcher::left(mshift)).base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits);
                        let new_rhs = rhs.wrapping_shl(shift_bits);
                        if Word32Adapter::WORD_SIZE == 64 {
                            // We can truncate before performing the And.
                            new_input = Self::truncate_int64_to_int32(this, new_input);
                            return OptionalNodeU32::from_v_move(make_pair::<*mut Node, u32>(
                                Self::word32_and(this, new_input, new_mask),
                                new_rhs,
                            ));
                        } else {
                            let mut a = Word32Adapter::new(this);
                            return OptionalNodeU32::from_v_move(make_pair::<*mut Node, u32>(
                                Word32Adapter::word_n_and(
                                    &raw mut a,
                                    new_input,
                                    Word32Adapter::uint_n_constant(&raw mut a, new_mask),
                                ),
                                new_rhs,
                            ));
                        }
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        if Word32Adapter::is_word_n_sar_shift_out_zeros(Node::op(lhs)) && Node::use_count(lhs) == 1 {
            rt::local!(mshift = BinopMatcherUint32Matcher::construct(lhs));
            if (*BinopMatcherUint32Matcher::right(mshift)).base.has_resolved_value_2() {
                let shift = *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherUint32Matcher::right(mshift)
                        as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
                ) as i32;
                if can_revert_left_shift_with_right_shift_i32(rhs as i32, shift) {
                    return OptionalNodeU32::from_v_move(make_pair::<*mut Node, u32>(
                        (*BinopMatcherUint32Matcher::left(mshift)).base.base.node(),
                        rhs.wrapping_shl(shift as u32),
                    ));
                }
            }
        }
        OptionalNodeU32::new()
    }

    pub unsafe fn reduce_word_equal_for_constant_rhs_word64_adapter_u32(
        this: *mut Self,
        lhs: *mut Node,
        rhs: u32,
    ) -> OptionalNodeU32 {
        if Word64Adapter::is_word_n_and_node_matcher(NodeMatcher::new(lhs)) {
            rt::local!(mand = BinopMatcherUint64Matcher::construct(lhs));
            if (Word64Adapter::is_word_n_shr::<usize>(BinopMatcherUint64Matcher::left(mand))
                || Word64Adapter::is_word_n_sar::<usize>(BinopMatcherUint64Matcher::left(mand)))
                && ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherUint64Matcher::right(mand)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                )
            {
                rt::local!(
                    mshift =
                        BinopMatcherUint64Matcher::construct((*BinopMatcherUint64Matcher::left(mand)).base.base.node())
                );
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherUint64Matcher::right(mshift)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) {
                    let shift_bits = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(mshift)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    );
                    let mask = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(mand)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    );
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= count_leading_zeros_usize(mask) as usize
                        && shift_bits <= count_leading_zeros_u32(rhs) as usize
                        && mask.wrapping_shl(shift_bits as u32) <= u32::MAX as usize
                    {
                        let mut new_input = (*BinopMatcherUint64Matcher::left(mshift)).base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits as u32) as u32;
                        let new_rhs = rhs.wrapping_shl(shift_bits as u32);
                        if Word64Adapter::WORD_SIZE == 64 {
                            // We can truncate before performing the And.
                            new_input = Self::truncate_int64_to_int32(this, new_input);
                            return OptionalNodeU32::from_v_move(make_pair::<*mut Node, u32>(
                                Self::word32_and(this, new_input, new_mask),
                                new_rhs,
                            ));
                        } else {
                            let mut a = Word64Adapter::new(this);
                            return OptionalNodeU32::from_v_move(make_pair::<*mut Node, u32>(
                                Word64Adapter::word_n_and(
                                    &raw mut a,
                                    new_input,
                                    Word64Adapter::uint_n_constant(&raw mut a, new_mask as usize),
                                ),
                                new_rhs,
                            ));
                        }
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        OptionalNodeU32::new()
    }

    pub unsafe fn reduce_word_equal_for_constant_rhs_word64_adapter_usize(
        this: *mut Self,
        lhs: *mut Node,
        rhs: usize,
    ) -> OptionalNodeUsize {
        if Word64Adapter::is_word_n_and_node_matcher(NodeMatcher::new(lhs)) {
            rt::local!(mand = BinopMatcherUint64Matcher::construct(lhs));
            if (Word64Adapter::is_word_n_shr::<usize>(BinopMatcherUint64Matcher::left(mand))
                || Word64Adapter::is_word_n_sar::<usize>(BinopMatcherUint64Matcher::left(mand)))
                && ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherUint64Matcher::right(mand)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                )
            {
                rt::local!(
                    mshift =
                        BinopMatcherUint64Matcher::construct((*BinopMatcherUint64Matcher::left(mand)).base.base.node())
                );
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                    BinopMatcherUint64Matcher::right(mshift)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) {
                    let shift_bits = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(mshift)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    );
                    let mask = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        BinopMatcherUint64Matcher::right(mand)
                            as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                    );
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= count_leading_zeros_usize(mask) as usize
                        && shift_bits <= count_leading_zeros_usize(rhs) as usize
                    {
                        let new_input = (*BinopMatcherUint64Matcher::left(mshift)).base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits as u32);
                        let new_rhs = rhs.wrapping_shl(shift_bits as u32);
                        let mut a = Word64Adapter::new(this);
                        return OptionalNodeUsize::from_v_move(make_pair::<*mut Node, usize>(
                            Word64Adapter::word_n_and(
                                &raw mut a,
                                new_input,
                                Word64Adapter::uint_n_constant(&raw mut a, new_mask),
                            ),
                            new_rhs,
                        ));
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        if Word64Adapter::is_word_n_sar_shift_out_zeros(Node::op(lhs)) && Node::use_count(lhs) == 1 {
            rt::local!(mshift = BinopMatcherUint64Matcher::construct(lhs));
            if ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherUint64Matcher::right(mshift)
                    as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) {
                let shift = *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherUint64Matcher::right(mshift)
                        as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
                ) as isize;
                if can_revert_left_shift_with_right_shift_isize(rhs as isize, shift) {
                    return OptionalNodeUsize::from_v_move(make_pair::<*mut Node, usize>(
                        (*BinopMatcherUint64Matcher::left(mshift)).base.base.node(),
                        rhs.wrapping_shl(shift as u32),
                    ));
                }
            }
        }
        OptionalNodeUsize::new()
    }
}

impl ReduceWordEqualForConstantRhs<Word32Adapter> for MachineOperatorReducer {
    #[inline(always)]
    unsafe fn reduce_word_equal_for_constant_rhs(this: *mut Self, lhs: *mut Node, rhs: u32) -> OptionalNodeU32 {
        MachineOperatorReducer::reduce_word_equal_for_constant_rhs_word32_adapter(this, lhs, rhs)
    }
}

impl ReduceWordEqualForConstantRhs<Word64Adapter> for MachineOperatorReducer {
    #[inline(always)]
    unsafe fn reduce_word_equal_for_constant_rhs(this: *mut Self, lhs: *mut Node, rhs: u32) -> OptionalNodeU32 {
        MachineOperatorReducer::reduce_word_equal_for_constant_rhs_word64_adapter_u32(this, lhs, rhs)
    }
}

impl MachineOperatorReducer {
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { MachineGraph::common(Self::mcgraph(this)) }

    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::mcgraph(this))
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { MachineGraph::graph(Self::mcgraph(this)) }
}
