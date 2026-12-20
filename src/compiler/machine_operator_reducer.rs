// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-operator-reducer.cc, src/compiler/machine-operator-reducer.h

use crate::copies::src::base::overflowing_math::NegateWithWraparound_i32;
use crate::lib::__math::copysign::copysign_f64_f32_0;
use crate::lib::__math::traits::{isnan, isnormal_f64};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_BitfieldCheck_1_b1250, __Cr_optional_15d95, __Cr_optional_695cf,
    optional_pair_Node_ptr_u32, optional_pair_Node_ptr_usize,
};
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::src::base::bits::{
    CountTrailingZeros_usize_64, IsPowerOfTwo_i32, IsPowerOfTwo_usize, RotateRight32, SignedAddOverflow32, SignedDiv32,
    SignedDiv64, SignedMod32, SignedMod64, SignedMulOverflow32, SignedSubOverflow32, UnsignedDiv32, UnsignedDiv64,
    UnsignedMod32, UnsignedMod64, WhichPowerOfTwo_usize,
};
use crate::src::base::division_by_constant::{
    SignedDivisionByConstant_u32, SignedDivisionByConstant_usize, UnsignedDivisionByConstant_u32,
    UnsignedDivisionByConstant_usize,
};
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_i32_455_c5fa3};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::machine_type::{ElementSizeLog2Of, MachineRepresentation, MachineType, machine_representation};
use crate::src::common::globals::{branch_hint, kMaxInt, kMaxUInt32_};
use crate::src::compiler::common_operator::{
    BranchHintOf, CommonOperatorBuilder, DeoptimizeParameters, DeoptimizeParametersOf, NegateBranchHint,
    ProjectionIndexOf, TrapIdOf, branch_semantics,
};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{
    LoadRepresentationOf, MachineOperatorBuilder, ShiftKind, StoreRepresentationOf, UnalignedStoreRepresentationOf,
    shift_kind,
};
use crate::src::compiler::node::{Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_matchers::{
    BinopMatcher, Float32BinopMatcher, Float64Matcher, FloatMatcher, Int32AddMatcher, Int32BinopMatcher,
    Int64AddMatcher, Int64BinopMatcher, IntMatcher, NodeMatcher, Uint32BinopMatcher, Uint64BinopMatcher, ValueMatcher,
};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::bits::{
    CountLeadingZeros_u32_32, CountLeadingZeros_usize_64, CountTrailingZeros_i32_32, CountTrailingZeros_isize_64,
    CountTrailingZeros_u32_32, IsPowerOfTwo_u32, WhichPowerOfTwo_i32, WhichPowerOfTwo_isize, WhichPowerOfTwo_u32,
};
use crate::src::copies::base::overflowing_math::{
    AddWithWraparound_i32, AddWithWraparound_isize, Divide_f64, MulWithWraparound_i32, MulWithWraparound_isize,
    NegateWithWraparound_isize, ShlWithWraparound_i32, ShlWithWraparound_isize, SubWithWraparound_i32,
    SubWithWraparound_isize,
};
use crate::src::numbers::conversions::{DoubleToFloat32, DoubleToInt32, FastD2IChecked, FastD2UI, FastI2D, FastUI2D};
use crate::src::numbers::ieee754::pow;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::{Abs_i32, Abs_isize, Modulo};

/// Some optimizations performed by the MachineOperatorReducer can be applied
/// to both Word32 and Word64 operations. Those are implemented in a generic
/// way to be reused for different word sizes.
/// This class adapts a generic algorithm to Word32 operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word32Adapter {
    pub r_: *mut MachineOperatorReducer,
}

impl Word32Adapter {
    /// WORD_SIZE refers to the N for which this adapter specializes.
    pub const WORD_SIZE: usize = 32;

    #[inline]
    pub unsafe fn new(reducer: *mut MachineOperatorReducer) -> Self { Self { r_: reducer } }

    #[inline]
    pub unsafe fn IsWordNAnd_Int32Matcher(x: IntMatcher<i32, 27>) -> bool { x.base.base.IsWord32And() }

    #[inline]
    pub unsafe fn IsWordNAnd_NodeMatcher(x: NodeMatcher) -> bool { x.IsWord32And() }

    #[inline]
    pub unsafe fn IsWordNShl_Int32Matcher(x: IntMatcher<i32, 27>) -> bool { x.base.base.IsWord32Shl() }

    #[inline]
    pub unsafe fn IsWordNShr<T: Copy>(x: IntMatcher<T, 27>) -> bool { x.base.base.IsWord32Shr() }

    #[inline]
    pub unsafe fn IsWordNSar<T: Copy>(x: IntMatcher<T, 27>) -> bool { x.base.base.IsWord32Sar() }

    #[inline]
    pub unsafe fn IsWordNSarShiftOutZeros(op: *const Operator) -> bool {
        Operator::opcode(op) as i32 == IrOpcode::kWord32Sar as i32
            && *OpParameter::<ShiftKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(op)
                == shift_kind::kShiftOutZeros
    }

    #[inline]
    pub unsafe fn IsWordNXor_Int32Matcher(x: IntMatcher<i32, 27>) -> bool { x.base.base.IsWord32Xor() }

    #[inline]
    pub unsafe fn IsIntNAdd_Int32Matcher(x: IntMatcher<i32, 27>) -> bool { x.base.base.IsInt32Add() }

    #[inline]
    pub unsafe fn IsIntNMul_Int32Matcher(x: IntMatcher<i32, 27>) -> bool { x.base.base.IsInt32Mul() }

    #[inline]
    pub unsafe fn IntNAdd(this: *mut Self, machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::Int32Add(machine)
    }

    #[inline]
    pub unsafe fn WordNEqual(machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::Word32Equal(machine)
    }

    #[inline]
    pub unsafe fn ReplaceIntN(this: *mut Self, value: i32) -> Reduction {
        MachineOperatorReducer::ReplaceInt32((*this).r_, value)
    }

    #[inline]
    pub unsafe fn ReduceWordNAnd(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::ReduceWord32And((*this).r_, node)
    }

    #[inline]
    pub unsafe fn ReduceIntNAdd(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::ReduceInt32Add((*this).r_, node)
    }

    #[inline]
    pub unsafe fn TryMatchWordNRor(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::TryMatchWord32Ror((*this).r_, node)
    }

    #[inline]
    pub unsafe fn IntNConstant(this: *mut Self, value: i32) -> *mut Node {
        MachineOperatorReducer::Int32Constant((*this).r_, value)
    }

    #[inline]
    pub unsafe fn UintNConstant(this: *mut Self, value: u32) -> *mut Node {
        MachineOperatorReducer::Uint32Constant((*this).r_, value)
    }

    #[inline]
    pub unsafe fn WordNAnd(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        MachineOperatorReducer::Word32And_Node_ptr((*this).r_, lhs, rhs)
    }

    #[inline]
    pub unsafe fn ReduceWordNComparisons(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::ReduceWord32Comparisons((*this).r_, node)
    }
}

/// Some optimizations performed by the MachineOperatorReducer can be applied
/// to both Word32 and Word64 operations. Those are implemented in a generic
/// way to be reused for different word sizes.
/// This class adapts a generic algorithm to Word64 operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Word64Adapter {
    pub r_: *mut MachineOperatorReducer,
}

impl Word64Adapter {
    /// WORD_SIZE refers to the N for which this adapter specializes.
    pub const WORD_SIZE: usize = 64;

    #[inline]
    pub unsafe fn new(reducer: *mut MachineOperatorReducer) -> Self { Self { r_: reducer } }

    #[inline]
    pub unsafe fn IsWordNAnd_Int64Matcher(x: *const IntMatcher<isize, 28>) -> bool { (*x).base.base.IsWord64And() }

    #[inline]
    pub unsafe fn IsWordNAnd_NodeMatcher(x: NodeMatcher) -> bool { x.IsWord64And() }

    #[inline]
    pub unsafe fn IsWordNShl_Int64Matcher(x: *const IntMatcher<isize, 28>) -> bool { (*x).base.base.IsWord64Shl() }

    #[inline]
    pub unsafe fn IsWordNShr<T: Copy>(x: *const IntMatcher<T, 28>) -> bool { (*x).base.base.IsWord64Shr() }

    #[inline]
    pub unsafe fn IsWordNSar<T: Copy>(x: *const IntMatcher<T, 28>) -> bool { (*x).base.base.IsWord64Sar() }

    #[inline]
    pub unsafe fn IsWordNSarShiftOutZeros(op: *const Operator) -> bool {
        Operator::opcode(op) as i32 == IrOpcode::kWord64Sar as i32
            && *OpParameter::<ShiftKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(op)
                == shift_kind::kShiftOutZeros
    }

    #[inline]
    pub unsafe fn IsWordNXor_Int64Matcher(x: *const IntMatcher<isize, 28>) -> bool { (*x).base.base.IsWord64Xor() }

    #[inline]
    pub unsafe fn IsIntNAdd_Int64Matcher(x: *const IntMatcher<isize, 28>) -> bool { (*x).base.base.IsInt64Add() }

    #[inline]
    pub unsafe fn IsIntNMul_Int64Matcher(x: *const IntMatcher<isize, 28>) -> bool { (*x).base.base.IsInt64Mul() }

    #[inline]
    pub unsafe fn IntNAdd(machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::Int64Add(machine)
    }

    #[inline]
    pub unsafe fn WordNEqual(machine: *mut MachineOperatorBuilder) -> *const Operator {
        MachineOperatorBuilder::Word64Equal(machine)
    }

    #[inline]
    pub unsafe fn ReplaceIntN(this: *mut Self, value: isize) -> Reduction {
        MachineOperatorReducer::ReplaceInt64((*this).r_, value)
    }

    #[inline]
    pub unsafe fn ReduceWordNAnd(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::ReduceWord64And((*this).r_, node)
    }

    #[inline]
    pub unsafe fn ReduceIntNAdd(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::ReduceInt64Add((*this).r_, node)
    }

    #[inline]
    pub unsafe fn TryMatchWordNRor(this: *mut Self, node: *mut Node) -> Reduction {
        // TODO(nicohartmann@): Add a MachineOperatorReducer::TryMatchWord64Ror.
        Reducer::NoChange()
    }

    #[inline]
    pub unsafe fn IntNConstant(this: *mut Self, value: isize) -> *mut Node {
        MachineOperatorReducer::Int64Constant((*this).r_, value)
    }

    #[inline]
    pub unsafe fn UintNConstant(this: *mut Self, value: usize) -> *mut Node {
        MachineOperatorReducer::Uint64Constant((*this).r_, value)
    }

    #[inline]
    pub unsafe fn WordNAnd(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        MachineOperatorReducer::Word64And_Node_ptr((*this).r_, lhs, rhs)
    }

    #[inline]
    pub unsafe fn ReduceWordNComparisons(this: *mut Self, node: *mut Node) -> Reduction {
        MachineOperatorReducer::ReduceWord64Comparisons((*this).r_, node)
    }
}

/// TODO(jgruber): Consider replacing all uses of this function by
/// std::numeric_limits<T>::quiet_NaN().
pub unsafe fn SilenceNaN_f32_30(x: FloatMatcher<f32, 30>) -> f32 { f32::NAN }

pub unsafe fn SilenceNaN(x: Float64Matcher) -> f64 { f64::NAN }

impl MachineOperatorReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        mcgraph: *mut MachineGraph,
        signalling_nan_propagation: MachineOperatorReducer_SignallingNanPropagation,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const MachineOperatorReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).mcgraph_ = mcgraph;
        (*this).signalling_nan_propagation_ = signalling_nan_propagation;
    }

    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    pub unsafe fn Float32Constant(this: *mut Self, value: f32) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Float32Constant(Self::common(this), value))
    }

    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *mut Node {
        MachineGraph::Float64Constant(Self::mcgraph(this), value)
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *mut Node {
        MachineGraph::Int32Constant(Self::mcgraph(this), value)
    }

    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> *mut Node {
        TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Int64Constant(Self::common(this), value))
    }

    pub unsafe fn Float64Mul(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Float64Mul(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn Float64PowHalf(this: *mut Self, mut value: *mut Node) -> *mut Node {
        value = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Float64Add(Self::machine(this)),
            Self::Float64Constant(this, 0.0),
            value,
        );
        let mut d = Diamond::new(
            Self::graph(this),
            Self::common(this),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64LessThanOrEqual(Self::machine(this)),
                value,
                Self::Float64Constant(this, -f64::INFINITY),
            ),
            branch_hint::kFalse,
            branch_semantics::kUnspecified,
        );
        Diamond::Phi(
            &raw mut d,
            machine_representation::kFloat64,
            Self::Float64Constant(this, f64::INFINITY),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64Sqrt(Self::machine(this)),
                value,
            ),
        )
    }

    pub unsafe fn Word32And_Node_ptr(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32And(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::ReduceWord32And(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn Word32Sar(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Sar(Self::machine(this)),
            lhs,
            Self::Uint32Constant(this, rhs),
        )
    }

    pub unsafe fn Word64Sar(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word64Sar(Self::machine(this)),
            lhs,
            Self::Uint64Constant(this, rhs as usize),
        )
    }

    pub unsafe fn Word32Shr(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Shr(Self::machine(this)),
            lhs,
            Self::Uint32Constant(this, rhs),
        )
    }

    pub unsafe fn Word64Shr(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        if rhs == 0 {
            return lhs;
        }
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word64Shr(Self::machine(this)),
            lhs,
            Self::Uint64Constant(this, rhs as usize),
        )
    }

    pub unsafe fn Word32Equal(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Equal(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn Word64Equal(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word64Equal(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn Word64And_Node_ptr(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word64And(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::ReduceWord64And(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn Int32Add(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Add(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::ReduceInt32Add(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn Int64Add(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int64Add(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::ReduceInt64Add(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn Int32Sub(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::ReduceInt32Sub(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn Int64Sub(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int64Sub(Self::machine(this)),
            lhs,
            rhs,
        );
        let reduction = Self::ReduceInt64Sub(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn Int32Mul(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Mul(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn Int64Mul(this: *mut Self, lhs: *mut Node, rhs: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int64Mul(Self::machine(this)),
            lhs,
            rhs,
        )
    }

    pub unsafe fn Int32Div(this: *mut Self, dividend: *mut Node, divisor: i32) -> *mut Node {
        let mag = SignedDivisionByConstant_u32(base_bit_cast_T_144_2b5b3::<i32, u32>(&raw const divisor));
        let mut quotient = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32MulHigh(Self::machine(this)),
            dividend,
            Self::Uint32Constant(this, mag.multiplier),
        );
        if divisor > 0 && base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const mag.multiplier) < 0 {
            quotient = Self::Int32Add(this, quotient, dividend);
        } else if divisor < 0 && base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const mag.multiplier) > 0 {
            quotient = Self::Int32Sub(this, quotient, dividend);
        }
        Self::Int32Add(this, Self::Word32Sar(this, quotient, mag.shift), Self::Word32Shr(this, dividend, 31))
    }

    pub unsafe fn Int64Div(this: *mut Self, dividend: *mut Node, divisor: isize) -> *mut Node {
        let mag = SignedDivisionByConstant_usize(base_bit_cast_T_144_2b5b3::<isize, usize>(&raw const divisor));
        let mut quotient = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int64MulHigh(Self::machine(this)),
            dividend,
            Self::Uint64Constant(this, mag.multiplier),
        );
        if divisor > 0 && base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const mag.multiplier) < 0 {
            quotient = Self::Int64Add(this, quotient, dividend);
        } else if divisor < 0 && base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const mag.multiplier) > 0 {
            quotient = Self::Int64Sub(this, quotient, dividend);
        }
        Self::Int64Add(this, Self::Word64Sar(this, quotient, mag.shift), Self::Word64Shr(this, dividend, 63))
    }

    pub unsafe fn Uint32Div(this: *mut Self, mut dividend: *mut Node, mut divisor: u32) -> *mut Node {
        // If the divisor is even, we can avoid using the expensive fixup by shifting
        // the dividend upfront.
        let shift = CountTrailingZeros_u32_32(divisor);
        dividend = Self::Word32Shr(this, dividend, shift);
        divisor = divisor.wrapping_shr(shift);
        // Compute the magic number for the (shifted) divisor.
        let mag = UnsignedDivisionByConstant_u32(divisor, shift);
        let mut quotient = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Uint32MulHigh(Self::machine(this)),
            dividend,
            Self::Uint32Constant(this, mag.multiplier),
        );
        if mag.add {
            quotient = Self::Word32Shr(
                this,
                Self::Int32Add(this, Self::Word32Shr(this, Self::Int32Sub(this, dividend, quotient), 1), quotient),
                mag.shift.wrapping_sub(1),
            );
        } else {
            quotient = Self::Word32Shr(this, quotient, mag.shift);
        }
        quotient
    }

    pub unsafe fn Uint64Div(this: *mut Self, mut dividend: *mut Node, mut divisor: usize) -> *mut Node {
        // If the divisor is even, we can avoid using the expensive fixup by shifting
        // the dividend upfront.
        let shift = CountTrailingZeros_usize_64(divisor);
        dividend = Self::Word64Shr(this, dividend, shift);
        divisor = divisor.wrapping_shr(shift);
        // Compute the magic number for the (shifted) divisor.
        let mag = UnsignedDivisionByConstant_usize(divisor, shift);
        let mut quotient = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Uint64MulHigh(Self::machine(this)),
            dividend,
            Self::Uint64Constant(this, mag.multiplier),
        );
        if mag.add {
            quotient = Self::Word64Shr(
                this,
                Self::Int64Add(this, Self::Word64Shr(this, Self::Int64Sub(this, dividend, quotient), 1), quotient),
                mag.shift.wrapping_sub(1),
            );
        } else {
            quotient = Self::Word64Shr(this, quotient, mag.shift);
        }
        quotient
    }

    pub unsafe fn TruncateInt64ToInt32(this: *mut Self, value: *mut Node) -> *mut Node {
        let node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
            value,
        );
        let reduction = Self::ReduceTruncateInt64ToInt32(this, node);
        if reduction.Changed() { reduction.replacement() } else { node }
    }

    pub unsafe fn ChangeInt32ToInt64(this: *mut Self, value: *mut Node) -> *mut Node {
        TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            MachineOperatorBuilder::ChangeInt32ToInt64(Self::machine(this)),
            value,
        )
    }

    /// Perform constant folding and strength reduction on machine operators.
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kProjection => {
                return Self::ReduceProjection(this, ProjectionIndexOf(Node::op(node)), Node::InputAt(node, 0));
            }
            IrOpcode::kWord32And => return Self::ReduceWord32And(this, node),
            IrOpcode::kWord64And => return Self::ReduceWord64And(this, node),
            IrOpcode::kWord32Or => return Self::ReduceWord32Or(this, node),
            IrOpcode::kWord64Or => return Self::ReduceWord64Or(this, node),
            IrOpcode::kWord32Xor => return Self::ReduceWord32Xor(this, node),
            IrOpcode::kWord64Xor => return Self::ReduceWord64Xor(this, node),
            IrOpcode::kWord32Shl => return Self::ReduceWord32Shl(this, node),
            IrOpcode::kWord64Shl => return Self::ReduceWord64Shl(this, node),
            IrOpcode::kWord32Shr => return Self::ReduceWord32Shr(this, node),
            IrOpcode::kWord64Shr => return Self::ReduceWord64Shr(this, node),
            IrOpcode::kWord32Sar => return Self::ReduceWord32Sar(this, node),
            IrOpcode::kWord64Sar => return Self::ReduceWord64Sar(this, node),
            IrOpcode::kWord32Ror => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
                    // x ror 0 => x
                    return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
                }
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    // K ror K => K  (K stands for arbitrary constants)
                    return Self::ReplaceInt32(
                        this,
                        RotateRight32(
                            *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                            ) as u32,
                            (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                            ) & 31) as u32,
                        ) as i32,
                    );
                }
            }
            IrOpcode::kWord32Equal => return Self::ReduceWord32Equal(this, node),
            IrOpcode::kWord64Equal => return Self::ReduceWord64Equal(this, node),
            IrOpcode::kInt32Add => return Self::ReduceInt32Add(this, node),
            IrOpcode::kInt64Add => return Self::ReduceInt64Add(this, node),
            IrOpcode::kInt32Sub => return Self::ReduceInt32Sub(this, node),
            IrOpcode::kInt64Sub => return Self::ReduceInt64Sub(this, node),
            IrOpcode::kInt32Mul => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
                    // x * 0 => 0
                    return AdvancedReducer::Replace((*Int32BinopMatcher::right(m)).base.base.node());
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &1) {
                    // x * 1 => x
                    return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
                }
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    // K * K => K  (K stands for arbitrary constants)
                    return Self::ReplaceInt32(
                        this,
                        MulWithWraparound_i32(
                            *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                            ),
                            *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                            ),
                        ),
                    );
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
                    // x * -1 => 0 - x
                    Node::ReplaceInput(node, 0, Self::Int32Constant(this, 0));
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(m)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
                    return Reducer::Changed(node);
                }
                if IntMatcher::<i32, 27>::compiler_IsPowerOf2_const_c08d4(Int32BinopMatcher::right(m)) {
                    // x * 2^n => x << n
                    Node::ReplaceInput(
                        node,
                        1,
                        Self::Int32Constant(
                            this,
                            WhichPowerOfTwo_i32(*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>,
                            )),
                        ),
                    );
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32Shl(Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Self::ReduceWord32Shl(this, node));
                }
                // (x * Int32Constant(a)) * Int32Constant(b)) => x * Int32Constant(a * b)
                if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
                    && (*Int32BinopMatcher::left(m)).base.base.IsInt32Mul()
                {
                    rt::local!(n, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(n, (*Int32BinopMatcher::left(m)).base.base.node());
                    if (*Int32BinopMatcher::right(n)).base.compiler_HasResolvedValue_const_a8ed3()
                        && Int32BinopMatcher::OwnsInput(m, (*Int32BinopMatcher::left(m)).base.base.node())
                    {
                        Node::ReplaceInput(
                            node,
                            1,
                            Self::Int32Constant(
                                this,
                                MulWithWraparound_i32(
                                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>,
                                    ),
                                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                        Int32BinopMatcher::right(n) as *const ValueMatcher<i32, 27>,
                                    ),
                                ),
                            ),
                        );
                        Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(n)).base.base.node());
                        return Reducer::Changed(node);
                    }
                }
            }
            IrOpcode::kInt32MulWithOverflow => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &2) {
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(m)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32AddWithOverflow(Self::machine(this)));
                    return Reducer::Changed(node);
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
                    Node::ReplaceInput(node, 0, Self::Int32Constant(this, 0));
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(m)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32SubWithOverflow(Self::machine(this)));
                    return Reducer::Changed(node);
                }
            }
            IrOpcode::kInt64Mul => return Self::ReduceInt64Mul(this, node),
            IrOpcode::kInt32Div => return Self::ReduceInt32Div(this, node),
            IrOpcode::kInt64Div => return Self::ReduceInt64Div(this, node),
            IrOpcode::kUint32Div => return Self::ReduceUint32Div(this, node),
            IrOpcode::kUint64Div => return Self::ReduceUint64Div(this, node),
            IrOpcode::kInt32Mod => return Self::ReduceInt32Mod(this, node),
            IrOpcode::kInt64Mod => return Self::ReduceInt64Mod(this, node),
            IrOpcode::kUint32Mod => return Self::ReduceUint32Mod(this, node),
            IrOpcode::kUint64Mod => return Self::ReduceUint64Mod(this, node),
            IrOpcode::kInt32LessThan => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::ReplaceBool(
                        this,
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                        ) < *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ),
                    );
                }
                if Int32BinopMatcher::LeftEqualsRight(m) {
                    // x < x => false
                    return Self::ReplaceBool(this, false);
                }
                if (*Int32BinopMatcher::left(m)).base.base.IsWord32Or()
                    && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0)
                {
                    // (x | K) < 0 => true or (K | x) < 0 => true iff K < 0
                    rt::local!(mleftmatcher, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleftmatcher,
                        (*Int32BinopMatcher::left(m)).base.base.node(),
                    );
                    if IntMatcher::<i32, 27>::IsNegative(Int32BinopMatcher::left(mleftmatcher))
                        || IntMatcher::<i32, 27>::IsNegative(Int32BinopMatcher::right(mleftmatcher))
                    {
                        return Self::ReplaceBool(this, true);
                    }
                }
                return Self::ReduceWord32Comparisons(this, node);
            }
            IrOpcode::kInt32LessThanOrEqual => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    // K <= K => K  (K stands for arbitrary constants)
                    return Self::ReplaceBool(
                        this,
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                        ) <= *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ),
                    );
                }
                if Int32BinopMatcher::LeftEqualsRight(m) {
                    // x <= x => true
                    return Self::ReplaceBool(this, true);
                }
                return Self::ReduceWord32Comparisons(this, node);
            }
            IrOpcode::kUint32LessThan => {
                rt::local!(m, Uint32BinopMatcher);
                Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
                if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::left(m), kMaxUInt32_.p()) {
                    // M < x => false
                    return Self::ReplaceBool(this, false);
                }
                if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
                    // x < 0 => false
                    return Self::ReplaceBool(this, false);
                }
                if Uint32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::ReplaceBool(
                        this,
                        *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::left(m) as *const ValueMatcher<u32, 27>
                        ) < *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                        ),
                    );
                }
                if Uint32BinopMatcher::LeftEqualsRight(m) {
                    // x < x => false
                    return Self::ReplaceBool(this, false);
                }
                if (*Uint32BinopMatcher::left(m)).base.base.IsWord32Sar()
                    && (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
                {
                    rt::local!(mleft, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleft,
                        (*Uint32BinopMatcher::left(m)).base.base.node(),
                    );
                    if (*Int32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3() {
                        // (x >> K) < C => x < (C << K)
                        // when C < (M >> K)
                        let c = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>,
                        );
                        let k = (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>,
                        ) & 0x1F) as u32;
                        if c < kMaxInt.wrapping_shr(k) as u32 {
                            Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mleft)).base.base.node());
                            Node::ReplaceInput(node, 1, Self::Uint32Constant(this, c.wrapping_shl(k)));
                            return Reducer::Changed(node);
                        }
                        // TODO(turbofan): else the comparison is always true.
                    }
                }
                return Self::ReduceWord32Comparisons(this, node);
            }
            IrOpcode::kUint32LessThanOrEqual => return Self::ReduceUintNLessThanOrEqual_Word32Adapter(this, node),
            IrOpcode::kFloat32Sub => {
                rt::local!(m, Float32BinopMatcher);
                Float32BinopMatcher::compiler_ctor_Node_ptr_b6581(m, node);
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && FloatMatcher::<f32, 30>::Is(Float32BinopMatcher::right(m), &0.0)
                    && copysign_f64_f32_0(
                        1.0,
                        *ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(
                            Float32BinopMatcher::right(m) as *const ValueMatcher<f32, 30>
                        ),
                    ) > 0.0
                {
                    // x - 0 => x
                    return AdvancedReducer::Replace((*Float32BinopMatcher::left(m)).base.base.node());
                }
                if FloatMatcher::<f32, 30>::IsNaN(Float32BinopMatcher::right(m)) {
                    // x - NaN => NaN
                    return Self::ReplaceFloat32(this, SilenceNaN_f32_30(*Float32BinopMatcher::right(m)));
                }
                if FloatMatcher::<f32, 30>::IsNaN(Float32BinopMatcher::left(m)) {
                    // NaN - x => NaN
                    return Self::ReplaceFloat32(this, SilenceNaN_f32_30(*Float32BinopMatcher::left(m)));
                }
                if Float32BinopMatcher::compiler_IsFoldable_const_f8079(m) {
                    // L - R => (L - R)
                    return Self::ReplaceFloat32(
                        this,
                        *ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(
                            Float32BinopMatcher::left(m) as *const ValueMatcher<f32, 30>
                        ) - *ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(
                            Float32BinopMatcher::right(m) as *const ValueMatcher<f32, 30>
                        ),
                    );
                }
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && FloatMatcher::<f32, 30>::IsMinusZero(Float32BinopMatcher::left(m))
                {
                    // -0.0 - round_down(-0.0 - R) => round_up(R)
                    if MachineOperatorBuilder::Float32RoundUp(Self::machine(this)).IsSupported()
                        && (*Float32BinopMatcher::right(m)).base.base.IsFloat32RoundDown()
                    {
                        if Node::opcode((*Float32BinopMatcher::right(m)).base.base.InputAt(0)) == IrOpcode::kFloat32Sub
                        {
                            rt::local!(mright0, Float32BinopMatcher);
                            Float32BinopMatcher::compiler_ctor_Node_ptr_b6581(
                                mright0,
                                (*Float32BinopMatcher::right(m)).base.base.InputAt(0),
                            );
                            if FloatMatcher::<f32, 30>::IsMinusZero(Float32BinopMatcher::left(mright0)) {
                                return AdvancedReducer::Replace(TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    Self::graph(this),
                                    MachineOperatorBuilder::Float32RoundUp(Self::machine(this)).op(),
                                    (*Float32BinopMatcher::right(mright0)).base.base.node(),
                                ));
                            }
                        }
                    }
                    // -0.0 - R => -R
                    Node::RemoveInput(node, 0);
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float32Neg(Self::machine(this)));
                    return Reducer::Changed(node);
                }
            }
            IrOpcode::kFloat64Add => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::right(m)) {
                    // x + NaN => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::right(m)));
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::left(m)) {
                    // NaN + x => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::left(m)));
                }
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    // K + K => K  (K stands for arbitrary constants)
                    return Self::ReplaceFloat64(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m))
                            + Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                    );
                }
            }
            IrOpcode::kFloat64Sub => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && Float64Matcher::IsZero(BinopMatcher::<Float64Matcher, 18>::right(m))
                {
                    // x - 0 => x
                    return AdvancedReducer::Replace((*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node());
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::right(m)) {
                    // x - NaN => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::right(m)));
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::left(m)) {
                    // NaN - x => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::left(m)));
                }
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    // L - R => (L - R)
                    return Self::ReplaceFloat64(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m))
                            - Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                    );
                }
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && Float64Matcher::IsMinusZero(BinopMatcher::<Float64Matcher, 18>::left(m))
                {
                    // -0.0 - round_down(-0.0 - R) => round_up(R)
                    if MachineOperatorBuilder::Float64RoundUp(Self::machine(this)).IsSupported()
                        && (*BinopMatcher::<Float64Matcher, 18>::right(m)).base.base.IsFloat64RoundDown()
                    {
                        if Node::opcode((*BinopMatcher::<Float64Matcher, 18>::right(m)).base.base.InputAt(0))
                            == IrOpcode::kFloat64Sub
                        {
                            rt::local!(mright0, BinopMatcher<Float64Matcher, 18>);
                            BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(
                                mright0,
                                (*BinopMatcher::<Float64Matcher, 18>::right(m)).base.base.InputAt(0),
                            );
                            if Float64Matcher::IsMinusZero(BinopMatcher::<Float64Matcher, 18>::left(mright0)) {
                                return AdvancedReducer::Replace(TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                    Self::graph(this),
                                    MachineOperatorBuilder::Float64RoundUp(Self::machine(this)).op(),
                                    (*BinopMatcher::<Float64Matcher, 18>::right(mright0)).base.base.node(),
                                ));
                            }
                        }
                    }
                    // -0.0 - R => -R
                    Node::RemoveInput(node, 0);
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float64Neg(Self::machine(this)));
                    return Reducer::Changed(node);
                }
            }
            IrOpcode::kFloat64Mul => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &1.0)
                {
                    // x * 1.0 => x
                    return AdvancedReducer::Replace((*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node());
                }
                if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &-1.0) {
                    // x * -1.0 => -0.0 - x
                    Node::ReplaceInput(node, 0, Self::Float64Constant(this, -0.0));
                    Node::ReplaceInput(node, 1, (*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float64Sub(Self::machine(this)));
                    return Reducer::Changed(node);
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::right(m)) {
                    // x * NaN => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::right(m)));
                }
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    // K * K => K  (K stands for arbitrary constants)
                    return Self::ReplaceFloat64(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m))
                            * Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                    );
                }
                if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &2.0) {
                    // x * 2.0 => x + x
                    Node::ReplaceInput(node, 1, (*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float64Add(Self::machine(this)));
                    return Reducer::Changed(node);
                }
            }
            IrOpcode::kFloat64Div => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &1.0)
                {
                    // x / 1.0 => x
                    return AdvancedReducer::Replace((*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node());
                }
                // TODO(ahaas): We could do x / 1.0 = x if we knew that x is not an sNaN.
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::right(m)) {
                    // x / NaN => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::right(m)));
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::left(m)) {
                    // NaN / x => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::left(m)));
                }
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    // K / K => K  (K stands for arbitrary constants)
                    return Self::ReplaceFloat64(
                        this,
                        Divide_f64(
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m)),
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                        ),
                    );
                }
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &-1.0)
                {
                    // x / -1.0 => -x
                    Node::RemoveInput(node, 1);
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float64Neg(Self::machine(this)));
                    return Reducer::Changed(node);
                }
                if Float64Matcher::IsNormal(BinopMatcher::<Float64Matcher, 18>::right(m))
                    && Float64Matcher::IsPositiveOrNegativePowerOf2(BinopMatcher::<Float64Matcher, 18>::right(m))
                {
                    // All reciprocals of non-denormal powers of two can be represented
                    // exactly, so division by power of two can be reduced to
                    // multiplication by reciprocal, with the same result.
                    let recip: f64 = 1.0 / Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m));
                    if isnormal_f64(recip) {
                        Node::ReplaceInput(node, 1, Self::Float64Constant(this, recip));
                        NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float64Mul(Self::machine(this)));
                        return Reducer::Changed(node);
                    }
                }
            }
            IrOpcode::kFloat64Mod => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &0.0) {
                    // x % 0 => NaN
                    return Self::ReplaceFloat64(this, f64::NAN);
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::right(m)) {
                    // x % NaN => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::right(m)));
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::left(m)) {
                    // NaN % x => NaN
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::left(m)));
                }
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    // K % K => K  (K stands for arbitrary constants)
                    return Self::ReplaceFloat64(
                        this,
                        Modulo(
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m)),
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                        ),
                    );
                }
            }
            IrOpcode::kFloat64Acos => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, acos(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Acosh => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, acosh(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Asin => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, asin(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Asinh => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, asinh(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Atan => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, atan(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Atanh => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, atanh(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Atan2 => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::right(m)) {
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::right(m)));
                }
                if Float64Matcher::IsNaN(BinopMatcher::<Float64Matcher, 18>::left(m)) {
                    return Self::ReplaceFloat64(this, SilenceNaN(*BinopMatcher::<Float64Matcher, 18>::left(m)));
                }
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    return Self::ReplaceFloat64(
                        this,
                        atan2(
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m)),
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                        ),
                    );
                }
            }
            IrOpcode::kFloat64Cbrt => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, cbrt(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Cos => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, cos(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Cosh => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, cosh(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Exp => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, exp(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Expm1 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, expm1(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Log => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, log(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Log1p => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, log1p(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Log10 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, log10(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Log2 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, log2(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Pow => {
                rt::local!(m, BinopMatcher<Float64Matcher, 18>);
                BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
                if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
                    return Self::ReplaceFloat64(
                        this,
                        pow(
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m)),
                            Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                        ),
                    );
                } else if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &0.0) {
                    // x ** +-0.0 => 1.0
                    return Self::ReplaceFloat64(this, 1.0);
                } else if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &2.0) {
                    // x ** 2.0 => x * x
                    Node::ReplaceInput(node, 1, (*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float64Mul(Self::machine(this)));
                    return Reducer::Changed(node);
                } else if Float64Matcher::Is(BinopMatcher::<Float64Matcher, 18>::right(m), &0.5) {
                    // x ** 0.5 => if x <= -Infinity then Infinity else sqrt(0.0 + x)
                    return AdvancedReducer::Replace(Self::Float64PowHalf(
                        this,
                        (*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.node(),
                    ));
                }
            }
            IrOpcode::kFloat64Sin => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, sin(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Sinh => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, sinh(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Tan => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, tan(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kFloat64Tanh => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(this, tanh(Float64Matcher::ScalarValue(&raw const m)));
                }
            }
            IrOpcode::kChangeFloat32ToFloat64 => {
                let m = FloatMatcher::<f32, 30>::compiler_new_Node_ptr_b32af(Node::InputAt(node, 0));
                if m.base.compiler_HasResolvedValue_const_a8ed3() {
                    if (*this).signalling_nan_propagation_ == Self::kSilenceSignallingNan
                        && isnan(*ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(&raw const m.base))
                    {
                        return Self::ReplaceFloat64(this, SilenceNaN_f32_30(m) as f64);
                    }
                    return Self::ReplaceFloat64(
                        this,
                        *ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(&raw const m.base) as f64,
                    );
                }
            }
            IrOpcode::kChangeFloat64ToInt32 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceInt32(this, FastD2IChecked(Float64Matcher::ScalarValue(&raw const m)));
                }
                if m.base.base.IsChangeInt32ToFloat64() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
            }
            IrOpcode::kChangeFloat64ToInt64 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceInt64(this, rt::f64_to_isize(Float64Matcher::ScalarValue(&raw const m)));
                }
                if m.base.base.IsChangeInt64ToFloat64() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
            }
            IrOpcode::kChangeFloat64ToUint32 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceInt32(this, FastD2UI(Float64Matcher::ScalarValue(&raw const m)) as i32);
                }
                if m.base.base.IsChangeUint32ToFloat64() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
            }
            IrOpcode::kChangeInt32ToFloat64 => {
                let m = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(Node::InputAt(node, 0));
                if m.base.compiler_HasResolvedValue_const_a8ed3() {
                    return Self::ReplaceFloat64(
                        this,
                        FastI2D(*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base)),
                    );
                }
            }
            IrOpcode::kChangeInt32ToInt64 => {
                let m = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(Node::InputAt(node, 0));
                if m.base.compiler_HasResolvedValue_const_a8ed3() {
                    return Self::ReplaceInt64(
                        this,
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base) as isize,
                    );
                }
            }
            IrOpcode::kChangeInt64ToFloat64 => {
                let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(Node::InputAt(node, 0));
                if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceFloat64(
                        this,
                        *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base) as f64,
                    );
                }
                if m.base.base.IsChangeFloat64ToInt64() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
            }
            IrOpcode::kChangeUint32ToFloat64 => {
                let m = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc(Node::InputAt(node, 0));
                if m.base.compiler_HasResolvedValue_const_a8ed3() {
                    return Self::ReplaceFloat64(
                        this,
                        FastUI2D(*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base)),
                    );
                }
            }
            IrOpcode::kChangeUint32ToUint64 => {
                let m = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc(Node::InputAt(node, 0));
                if m.base.compiler_HasResolvedValue_const_a8ed3() {
                    return Self::ReplaceInt64(
                        this,
                        *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(&raw const m.base) as isize,
                    );
                }
            }
            IrOpcode::kTruncateFloat64ToWord32 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceInt32(this, DoubleToInt32(Float64Matcher::ScalarValue(&raw const m)));
                }
                if m.base.base.IsChangeInt32ToFloat64() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
                return Reducer::NoChange();
            }
            IrOpcode::kTruncateInt64ToInt32 => return Self::ReduceTruncateInt64ToInt32(this, node),
            IrOpcode::kTruncateFloat64ToFloat32 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    if (*this).signalling_nan_propagation_ == Self::kSilenceSignallingNan
                        && Float64Matcher::IsNaN(&raw const m)
                    {
                        return Self::ReplaceFloat32(this, DoubleToFloat32(SilenceNaN(m)));
                    }
                    return Self::ReplaceFloat32(this, DoubleToFloat32(Float64Matcher::ScalarValue(&raw const m)));
                }
                if (*this).signalling_nan_propagation_ == Self::kPropagateSignallingNan
                    && m.base.base.IsChangeFloat32ToFloat64()
                {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
            }
            IrOpcode::kRoundFloat64ToInt32 => {
                let m = Float64Matcher::new(Node::InputAt(node, 0));
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                    return Self::ReplaceInt32(this, DoubleToInt32(Float64Matcher::ScalarValue(&raw const m)));
                }
                if m.base.base.IsChangeInt32ToFloat64() {
                    return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
                }
            }
            IrOpcode::kFloat64InsertLowWord32 => return Self::ReduceFloat64InsertLowWord32(this, node),
            IrOpcode::kFloat64InsertHighWord32 => return Self::ReduceFloat64InsertHighWord32(this, node),
            IrOpcode::kStore | IrOpcode::kUnalignedStore => return Self::ReduceStore(this, node),
            IrOpcode::kFloat64Equal | IrOpcode::kFloat64LessThan | IrOpcode::kFloat64LessThanOrEqual => {
                return Self::ReduceFloat64Compare(this, node);
            }
            IrOpcode::kFloat64RoundDown => return Self::ReduceFloat64RoundDown(this, node),
            IrOpcode::kBitcastTaggedToWord | IrOpcode::kBitcastTaggedToWordForTagAndSmiBits => {
                let m = NodeMatcher::new(Node::InputAt(node, 0));
                if m.IsBitcastWordToTaggedSigned() {
                    AdvancedReducer::RelaxEffectsAndControls(this as *mut AdvancedReducer, node);
                    return AdvancedReducer::Replace(m.InputAt(0));
                }
            }
            IrOpcode::kBranch
            | IrOpcode::kDeoptimizeIf
            | IrOpcode::kDeoptimizeUnless
            | IrOpcode::kTrapIf
            | IrOpcode::kTrapUnless => return Self::ReduceConditional(this, node),
            IrOpcode::kInt64LessThan => {
                rt::local!(m, Int64BinopMatcher);
                Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
                if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::ReplaceBool(
                        this,
                        *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                        ) < *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                        ),
                    );
                }
                return Self::ReduceWord64Comparisons(this, node);
            }
            IrOpcode::kInt64LessThanOrEqual => {
                rt::local!(m, Int64BinopMatcher);
                Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
                if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
                    // K <= K => K  (K stands for arbitrary constants)
                    return Self::ReplaceBool(
                        this,
                        *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                        ) <= *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                        ),
                    );
                }
                return Self::ReduceWord64Comparisons(this, node);
            }
            IrOpcode::kUint64LessThan => {
                rt::local!(m, Uint64BinopMatcher);
                Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(m, node);
                if Uint64BinopMatcher::compiler_IsFoldable_const_8dc67::<usize, 28>(m) {
                    // K < K => K  (K stands for arbitrary constants)
                    return Self::ReplaceBool(
                        this,
                        *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                            Uint64BinopMatcher::left(m) as *const ValueMatcher<usize, 28>
                        ) < *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                            Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>,
                        ),
                    );
                }
                return Self::ReduceWord64Comparisons(this, node);
            }
            IrOpcode::kUint64LessThanOrEqual => return Self::ReduceUintNLessThanOrEqual_Word64Adapter(this, node),
            IrOpcode::kFloat32Select | IrOpcode::kFloat64Select | IrOpcode::kWord32Select | IrOpcode::kWord64Select => {
                let match_ = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(Node::InputAt(node, 0));
                if match_.base.compiler_HasResolvedValue_const_a8ed3() {
                    if IntMatcher::<i32, 27>::Is(&raw const match_, &0) {
                        return AdvancedReducer::Replace(Node::InputAt(node, 2));
                    } else {
                        return AdvancedReducer::Replace(Node::InputAt(node, 1));
                    }
                }
            }
            IrOpcode::kLoad | IrOpcode::kTrappingLoad | IrOpcode::kLoadTrapOnNull => {
                let input0 = Node::InputAt(node, 0);
                let input1 = Node::InputAt(node, 1);
                if Node::opcode(input0) == IrOpcode::kInt64Add {
                    rt::local!(m, Int64BinopMatcher);
                    Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, input0);
                    if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ) {
                        let value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                        );
                        Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(m)).base.base.node());
                        let new_node = Self::Int64Add(this, input1, Self::Int64Constant(this, value));
                        Node::ReplaceInput(node, 1, new_node);
                        return Reducer::Changed(node);
                    }
                }
            }
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceTruncateInt64ToInt32(this: *mut Self, node: *mut Node) -> Reduction {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(Node::InputAt(node, 0));
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            return Self::ReplaceInt32(
                this,
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base) as i32,
            );
        }
        if m.base.base.IsChangeInt32ToInt64() || m.base.base.IsChangeUint32ToUint64() {
            return AdvancedReducer::Replace(Node::InputAt(m.base.base.node(), 0));
        }
        // TruncateInt64ToInt32(BitcastTaggedToWordForTagAndSmiBits(Load(x))) =>
        // Load(x)
        // where the new Load uses Int32 rather than the tagged representation.
        if m.base.base.IsBitcastTaggedToWordForTagAndSmiBits() && Node::UseCount(m.base.base.node()) == 1 {
            let input = Node::InputAt(m.base.base.node(), 0);
            if Node::opcode(input) == IrOpcode::kLoad || Node::opcode(input) == IrOpcode::kLoadImmutable {
                let load_rep = LoadRepresentationOf(Node::op(input));
                if ElementSizeLog2Of(load_rep.representation()) == 2 {
                    // Ensure that the value output of the load is only ever used by the
                    // BitcastTaggedToWordForTagAndSmiBits.
                    let mut value_edges: i32 = 0;
                    let range_1 = Node::use_edges(input);
                    let mut begin_1 = range_1.begin();
                    let end_1 = range_1.end();
                    while begin_1.op_ne(end_1) {
                        let edge = begin_1.op_deref();
                        if NodeProperties::IsValueEdge(edge) {
                            value_edges = value_edges.wrapping_add(1);
                        }
                        Node_UseEdges_iterator::op_inc(&raw mut begin_1);
                    }
                    if value_edges == 1 {
                        // Removing the input is required as node is replaced by the Load, but
                        // is still used by the BitcastTaggedToWordForTagAndSmiBits, so
                        // will prevent future CanCover calls being true.
                        Node::RemoveInput(m.base.base.node(), 0);
                        NodeProperties::ChangeOp(
                            input,
                            if Node::opcode(input) == IrOpcode::kLoad {
                                MachineOperatorBuilder::Load(Self::machine(this), MachineType::Int32())
                            } else {
                                MachineOperatorBuilder::LoadImmutable(Self::machine(this), MachineType::Int32())
                            },
                        );
                        return AdvancedReducer::Replace(input);
                    }
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt32Add(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x + 0 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K + K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                AddWithWraparound_i32(
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                    ),
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ),
                ),
            );
        }
        if (*Int32BinopMatcher::left(m)).base.base.IsInt32Sub() {
            rt::local!(mleft, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
            if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(mleft), &0) {
                // (0 - x) + y => y - x
                Node::ReplaceInput(node, 0, (*Int32BinopMatcher::right(m)).base.base.node());
                Node::ReplaceInput(node, 1, (*Int32BinopMatcher::right(mleft)).base.base.node());
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
                return Reducer::Changed(node).FollowedBy(Self::ReduceInt32Sub(this, node));
            }
        }
        if (*Int32BinopMatcher::right(m)).base.base.IsInt32Sub() {
            rt::local!(mright, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mright, (*Int32BinopMatcher::right(m)).base.base.node());
            if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(mright), &0) {
                // y + (0 - x) => y - x
                Node::ReplaceInput(node, 1, (*Int32BinopMatcher::right(mright)).base.base.node());
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
                return Reducer::Changed(node).FollowedBy(Self::ReduceInt32Sub(this, node));
            }
        }
        // (x + Int32Constant(a)) + Int32Constant(b)) => x + Int32Constant(a + b)
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
            && (*Int32BinopMatcher::left(m)).base.base.IsInt32Add()
        {
            rt::local!(n, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(n, (*Int32BinopMatcher::left(m)).base.base.node());
            if (*Int32BinopMatcher::right(n)).base.compiler_HasResolvedValue_const_a8ed3()
                && Int32BinopMatcher::OwnsInput(m, (*Int32BinopMatcher::left(m)).base.base.node())
            {
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Int32Constant(
                        this,
                        AddWithWraparound_i32(
                            *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                            ),
                            *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::right(n) as *const ValueMatcher<i32, 27>
                            ),
                        ),
                    ),
                );
                Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(n)).base.base.node());
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt64Add(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x + 0 => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            return Self::ReplaceInt64(
                this,
                AddWithWraparound_isize(
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                    ),
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ),
                ),
            );
        }
        // (x + Int64Constant(a)) + Int64Constant(b) => x + Int64Constant(a + b)
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) && (*Int64BinopMatcher::left(m)).base.base.IsInt64Add()
        {
            rt::local!(n, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(n, (*Int64BinopMatcher::left(m)).base.base.node());
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(n) as *const ValueMatcher<isize, 28>
            ) && Int64BinopMatcher::OwnsInput(m, (*Int64BinopMatcher::left(m)).base.base.node())
            {
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Int64Constant(
                        this,
                        AddWithWraparound_isize(
                            *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                            ),
                            *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                                Int64BinopMatcher::right(n) as *const ValueMatcher<isize, 28>
                            ),
                        ),
                    ),
                );
                Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(n)).base.base.node());
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt32Sub(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x - 0 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K - K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                SubWithWraparound_i32(
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                    ),
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ),
                ),
            );
        }
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x - x => 0
            return Self::ReplaceInt32(this, 0);
        }
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            // x - K => x + -K
            Node::ReplaceInput(
                node,
                1,
                Self::Int32Constant(
                    this,
                    NegateWithWraparound_i32(*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>,
                    )),
                ),
            );
            NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Add(Self::machine(this)));
            return Reducer::Changed(node).FollowedBy(Self::ReduceInt32Add(this, node));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt64Sub(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x - 0 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K - K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt64(
                this,
                SubWithWraparound_isize(
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                    ),
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ),
                ),
            );
        }
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x - x => 0
            return AdvancedReducer::Replace(Self::Int64Constant(this, 0));
        }
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) {
            // x - K => x + -K
            Node::ReplaceInput(
                node,
                1,
                Self::Int64Constant(
                    this,
                    NegateWithWraparound_isize(*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                    )),
                ),
            );
            NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int64Add(Self::machine(this)));
            return Reducer::Changed(node).FollowedBy(Self::ReduceInt64Add(this, node));
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt64Mul(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x * 0 => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &1) {
            // x * 1 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K * K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt64(
                this,
                MulWithWraparound_isize(
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                    ),
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ),
                ),
            );
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &-1) {
            // x * -1 => 0 - x
            Node::ReplaceInput(node, 0, Self::Int64Constant(this, 0));
            Node::ReplaceInput(node, 1, (*Int64BinopMatcher::left(m)).base.base.node());
            NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int64Sub(Self::machine(this)));
            return Reducer::Changed(node);
        }
        if IntMatcher::<isize, 28>::compiler_IsPowerOf2_const_31202(Int64BinopMatcher::right(m)) {
            // x * 2^n => x << n
            Node::ReplaceInput(
                node,
                1,
                Self::Int64Constant(
                    this,
                    WhichPowerOfTwo_isize(*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                    )) as isize,
                ),
            );
            NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word64Shl(Self::machine(this)));
            return Reducer::Changed(node).FollowedBy(Self::ReduceWord64Shl(this, node));
        }
        // (x * Int64Constant(a)) * Int64Constant(b)) => x * Int64Constant(a * b)
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) && (*Int64BinopMatcher::left(m)).base.base.IsInt64Mul()
        {
            rt::local!(n, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(n, (*Int64BinopMatcher::left(m)).base.base.node());
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(n) as *const ValueMatcher<isize, 28>
            ) && Int64BinopMatcher::OwnsInput(m, (*Int64BinopMatcher::left(m)).base.base.node())
            {
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Int64Constant(
                        this,
                        MulWithWraparound_isize(
                            *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                            ),
                            *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                                Int64BinopMatcher::right(n) as *const ValueMatcher<isize, 28>
                            ),
                        ),
                    ),
                );
                Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(n)).base.base.node());
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt32Div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::Replace((*Int32BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                SignedDiv32(
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                    ),
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ),
                ),
            );
        }
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x / x => x != 0
            let zero = Self::Int32Constant(this, 0);
            return AdvancedReducer::Replace(Self::Word32Equal(
                this,
                Self::Word32Equal(this, (*Int32BinopMatcher::left(m)).base.base.node(), zero),
                zero,
            ));
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
            // x / -1 => 0 - x
            Node::ReplaceInput(node, 0, Self::Int32Constant(this, 0));
            Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(m)).base.base.node());
            Node::TrimInputCount(node, 2);
            NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
            return Reducer::Changed(node);
        }
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            let divisor = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
            );
            let dividend = (*Int32BinopMatcher::left(m)).base.base.node();
            let mut quotient = dividend;
            if IsPowerOfTwo_u32(Abs_i32(divisor)) {
                let shift = WhichPowerOfTwo_u32(Abs_i32(divisor)) as u32;
                if shift > 1 {
                    quotient = Self::Word32Sar(this, quotient, 31);
                }
                quotient = Self::Int32Add(this, Self::Word32Shr(this, quotient, 32u32.wrapping_sub(shift)), dividend);
                quotient = Self::Word32Sar(this, quotient, shift);
            } else {
                quotient = Self::Int32Div(this, quotient, Abs_i32(divisor) as i32);
            }
            if divisor < 0 {
                Node::ReplaceInput(node, 0, Self::Int32Constant(this, 0));
                Node::ReplaceInput(node, 1, quotient);
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
                return Reducer::Changed(node);
            }
            return AdvancedReducer::Replace(quotient);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt64Div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt64(
                this,
                SignedDiv64(
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                    ),
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ),
                ),
            );
        }
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x / x => x != 0
            let zero = Self::Int64Constant(this, 0);
            // {Word64Equal} can get reduced to a bool/int32, but we need this
            // operation to produce an int64.
            return AdvancedReducer::Replace(Self::ChangeInt32ToInt64(
                this,
                Self::Word64Equal(
                    this,
                    Self::Word64Equal(this, (*Int64BinopMatcher::left(m)).base.base.node(), zero),
                    zero,
                ),
            ));
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &-1) {
            // x / -1 => 0 - x
            Node::ReplaceInput(node, 0, Self::Int64Constant(this, 0));
            Node::ReplaceInput(node, 1, (*Int64BinopMatcher::left(m)).base.base.node());
            Node::TrimInputCount(node, 2);
            NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int64Sub(Self::machine(this)));
            return Reducer::Changed(node);
        }
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) {
            let divisor = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
            );
            let dividend = (*Int64BinopMatcher::left(m)).base.base.node();
            let mut quotient = dividend;
            if IsPowerOfTwo_usize(Abs_isize(divisor)) {
                let shift = WhichPowerOfTwo_usize(Abs_isize(divisor)) as u32;
                if shift > 1 {
                    quotient = Self::Word64Sar(this, quotient, 63);
                }
                quotient = Self::Int64Add(this, Self::Word64Shr(this, quotient, 64u32.wrapping_sub(shift)), dividend);
                quotient = Self::Word64Sar(this, quotient, shift);
            } else {
                quotient = Self::Int64Div(this, quotient, Abs_isize(divisor) as isize);
            }
            if divisor < 0 {
                Node::ReplaceInput(node, 0, Self::Int64Constant(this, 0));
                Node::ReplaceInput(node, 1, quotient);
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int64Sub(Self::machine(this)));
                return Reducer::Changed(node);
            }
            return AdvancedReducer::Replace(quotient);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUint32Div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Uint32BinopMatcher);
        Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::Replace((*Uint32BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::Replace((*Uint32BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::Replace((*Uint32BinopMatcher::left(m)).base.base.node());
        }
        if Uint32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::ReplaceUint32(
                this,
                UnsignedDiv32(
                    *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::left(m) as *const ValueMatcher<u32, 27>
                    ),
                    *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                    ),
                ),
            );
        }
        if Uint32BinopMatcher::LeftEqualsRight(m) {
            // x / x => x != 0
            let zero = Self::Int32Constant(this, 0);
            return AdvancedReducer::Replace(Self::Word32Equal(
                this,
                Self::Word32Equal(this, (*Uint32BinopMatcher::left(m)).base.base.node(), zero),
                zero,
            ));
        }
        if (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            let dividend = (*Uint32BinopMatcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
            );
            if IsPowerOfTwo_u32(divisor) {
                // x / 2^n => x >> n
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint32Constant(
                        this,
                        WhichPowerOfTwo_u32(*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>,
                        )) as u32,
                    ),
                );
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32Shr(Self::machine(this)));
                return Reducer::Changed(node);
            } else {
                return AdvancedReducer::Replace(Self::Uint32Div(this, dividend, divisor));
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUint64Div(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Uint64BinopMatcher);
        Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(m, node);
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::left(m), &0) {
            // 0 / x => 0
            return AdvancedReducer::Replace((*Uint64BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &0) {
            // x / 0 => 0
            return AdvancedReducer::Replace((*Uint64BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &1) {
            // x / 1 => x
            return AdvancedReducer::Replace((*Uint64BinopMatcher::left(m)).base.base.node());
        }
        if Uint64BinopMatcher::compiler_IsFoldable_const_8dc67::<usize, 28>(m) {
            // K / K => K  (K stands for arbitrary constants)
            return Self::ReplaceUint64(
                this,
                UnsignedDiv64(
                    *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::left(m) as *const ValueMatcher<usize, 28>
                    ),
                    *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
                    ),
                ),
            );
        }
        if Uint64BinopMatcher::LeftEqualsRight(m) {
            // x / x => x != 0
            let zero = Self::Int64Constant(this, 0);
            // {Word64Equal} can get reduced to a bool/int32, but we need this
            // operation to produce an int64.
            return AdvancedReducer::Replace(Self::ChangeInt32ToInt64(
                this,
                Self::Word64Equal(
                    this,
                    Self::Word64Equal(this, (*Uint64BinopMatcher::left(m)).base.base.node(), zero),
                    zero,
                ),
            ));
        }
        if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
            Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
        ) {
            let dividend = (*Uint64BinopMatcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
            );
            if IsPowerOfTwo_usize(divisor) {
                // x / 2^n => x >> n
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint64Constant(
                        this,
                        WhichPowerOfTwo_usize(*ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                            Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>,
                        )) as usize,
                    ),
                );
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word64Shr(Self::machine(this)));
                return Reducer::Changed(node);
            } else {
                return AdvancedReducer::Replace(Self::Uint64Div(this, dividend, divisor));
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt32Mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(m), &0) {
            // 0 % x  => 0
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x % 0  => 0
            return AdvancedReducer::Replace((*Int32BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &1) {
            // x % 1  => 0
            return Self::ReplaceInt32(this, 0);
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
            // x % -1 => 0
            return Self::ReplaceInt32(this, 0);
        }
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x % x  => 0
            return Self::ReplaceInt32(this, 0);
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                SignedMod32(
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                    ),
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ),
                ),
            );
        }
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            let dividend = (*Int32BinopMatcher::left(m)).base.base.node();
            let divisor = Abs_i32(*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>,
            ));
            if IsPowerOfTwo_u32(divisor) {
                let mask = divisor.wrapping_sub(1);
                let zero = Self::Int32Constant(this, 0);
                let mut d = Diamond::new(
                    Self::graph(this),
                    Self::common(this),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
                        dividend,
                        zero,
                    ),
                    branch_hint::kFalse,
                    branch_semantics::kUnspecified,
                );
                return AdvancedReducer::Replace(Diamond::Phi(
                    &raw mut d,
                    machine_representation::kWord32,
                    Self::Int32Sub(this, zero, Self::Word32And(this, Self::Int32Sub(this, zero, dividend), mask)),
                    Self::Word32And(this, dividend, mask),
                ));
            } else {
                let quotient = Self::Int32Div(this, dividend, divisor as i32);
                Node::ReplaceInput(node, 1, Self::Int32Mul(this, quotient, Self::Int32Constant(this, divisor as i32)));
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
            }
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceInt64Mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::left(m), &0) {
            // 0 % x  => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x % 0  => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &1) {
            // x % 1  => 0
            return Self::ReplaceInt64(this, 0);
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &-1) {
            // x % -1 => 0
            return Self::ReplaceInt64(this, 0);
        }
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x % x  => 0
            return Self::ReplaceInt64(this, 0);
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt64(
                this,
                SignedMod64(
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                    ),
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ),
                ),
            );
        }
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) {
            let dividend = (*Int64BinopMatcher::left(m)).base.base.node();
            let divisor = Abs_isize(*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
            ));
            if IsPowerOfTwo_usize(divisor) {
                let mask = divisor.wrapping_sub(1);
                let zero = Self::Int64Constant(this, 0);
                let mut d = Diamond::new(
                    Self::graph(this),
                    Self::common(this),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        MachineOperatorBuilder::Int64LessThan(Self::machine(this)),
                        dividend,
                        zero,
                    ),
                    branch_hint::kFalse,
                    branch_semantics::kUnspecified,
                );
                return AdvancedReducer::Replace(Diamond::Phi(
                    &raw mut d,
                    machine_representation::kWord64,
                    Self::Int64Sub(this, zero, Self::Word64And(this, Self::Int64Sub(this, zero, dividend), mask)),
                    Self::Word64And(this, dividend, mask),
                ));
            } else {
                let quotient = Self::Int64Div(this, dividend, divisor as isize);
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Int64Mul(this, quotient, Self::Int64Constant(this, divisor as isize)),
                );
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int64Sub(Self::machine(this)));
            }
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUint32Mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Uint32BinopMatcher);
        Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::left(m), &0) {
            // 0 % x => 0
            return AdvancedReducer::Replace((*Uint32BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
            // x % 0 => 0
            return AdvancedReducer::Replace((*Uint32BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &1) {
            // x % 1 => 0
            return Self::ReplaceUint32(this, 0);
        }
        if Uint32BinopMatcher::LeftEqualsRight(m) {
            // x % x  => 0
            return Self::ReplaceUint32(this, 0);
        }
        if Uint32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::ReplaceUint32(
                this,
                UnsignedMod32(
                    *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::left(m) as *const ValueMatcher<u32, 27>
                    ),
                    *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                    ),
                ),
            );
        }
        if (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            let dividend = (*Uint32BinopMatcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
            );
            if IsPowerOfTwo_u32(divisor) {
                // x % 2^n => x & 2^n-1
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint32Constant(
                        this,
                        (*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                        ))
                        .wrapping_sub(1),
                    ),
                );
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32And(Self::machine(this)));
            } else {
                let quotient = Self::Uint32Div(this, dividend, divisor);
                Node::ReplaceInput(node, 1, Self::Int32Mul(this, quotient, Self::Uint32Constant(this, divisor)));
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
            }
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUint64Mod(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Uint64BinopMatcher);
        Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(m, node);
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::left(m), &0) {
            // 0 % x => 0
            return AdvancedReducer::Replace((*Uint64BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &0) {
            // x % 0 => 0
            return AdvancedReducer::Replace((*Uint64BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &1) {
            // x % 1 => 0
            return Self::ReplaceUint64(this, 0);
        }
        if Uint64BinopMatcher::LeftEqualsRight(m) {
            // x % x  => 0
            return Self::ReplaceUint64(this, 0);
        }
        if Uint64BinopMatcher::compiler_IsFoldable_const_8dc67::<usize, 28>(m) {
            // K % K => K  (K stands for arbitrary constants)
            return Self::ReplaceUint64(
                this,
                UnsignedMod64(
                    *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::left(m) as *const ValueMatcher<usize, 28>
                    ),
                    *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
                    ),
                ),
            );
        }
        if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
            Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
        ) {
            let dividend = (*Uint64BinopMatcher::left(m)).base.base.node();
            let divisor = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
            );
            if IsPowerOfTwo_usize(divisor) {
                // x % 2^n => x & 2^n-1
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint64Constant(
                        this,
                        (*ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                            Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
                        ))
                        .wrapping_sub(1),
                    ),
                );
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word64And(Self::machine(this)));
            } else {
                let quotient = Self::Uint64Div(this, dividend, divisor);
                Node::ReplaceInput(node, 1, Self::Int64Mul(this, quotient, Self::Uint64Constant(this, divisor)));
                Node::TrimInputCount(node, 2);
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int64Sub(Self::machine(this)));
            }
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceStore(this: *mut Self, node: *mut Node) -> Reduction {
        let nm = NodeMatcher::new(node);
        let rep: MachineRepresentation = if nm.IsStore() {
            (*StoreRepresentationOf(Node::op(node))).representation()
        } else {
            *UnalignedStoreRepresentationOf(Node::op(node))
        };
        let value_input: i32 = 2;
        let value = Node::InputAt(node, value_input);
        match Node::opcode(value) {
            IrOpcode::kWord32And => {
                rt::local!(m, Uint32BinopMatcher);
                Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, value);
                if (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
                    && ((rep == machine_representation::kWord8
                        && (*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>,
                        ) & 0xFF)
                            == 0xFF)
                        || (rep == machine_representation::kWord16
                            && (*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                                Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>,
                            ) & 0xFFFF)
                                == 0xFFFF))
                {
                    Node::ReplaceInput(node, value_input, (*Uint32BinopMatcher::left(m)).base.base.node());
                    return Reducer::Changed(node);
                }
            }
            IrOpcode::kWord32Sar => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, value);
                if (*Int32BinopMatcher::left(m)).base.base.IsWord32Shl()
                    && ((rep == machine_representation::kWord8
                        && IntMatcher::<i32, 27>::IsInRange(Int32BinopMatcher::right(m), &1, &24))
                        || (rep == machine_representation::kWord16
                            && IntMatcher::<i32, 27>::IsInRange(Int32BinopMatcher::right(m), &1, &16)))
                {
                    rt::local!(mleft, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleft,
                        (*Int32BinopMatcher::left(m)).base.base.node(),
                    );
                    if IntMatcher::<i32, 27>::Is(
                        Int32BinopMatcher::right(mleft),
                        ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ),
                    ) {
                        Node::ReplaceInput(node, value_input, (*Int32BinopMatcher::left(mleft)).base.base.node());
                        return Reducer::Changed(node);
                    }
                }
            }
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceProjection(this: *mut Self, index: usize, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kInt32AddWithOverflow => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    let mut val: i32 = 0;
                    let ovf = SignedAddOverflow32(
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                        ),
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ),
                        &raw mut val,
                    );
                    return Self::ReplaceInt32(this, if index == 0 { val } else { ovf as i32 });
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
                    return AdvancedReducer::Replace(if index == 0 {
                        (*Int32BinopMatcher::left(m)).base.base.node()
                    } else {
                        (*Int32BinopMatcher::right(m)).base.base.node()
                    });
                }
            }
            IrOpcode::kInt32SubWithOverflow => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    let mut val: i32 = 0;
                    let ovf = SignedSubOverflow32(
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                        ),
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ),
                        &raw mut val,
                    );
                    return Self::ReplaceInt32(this, if index == 0 { val } else { ovf as i32 });
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
                    return AdvancedReducer::Replace(if index == 0 {
                        (*Int32BinopMatcher::left(m)).base.base.node()
                    } else {
                        (*Int32BinopMatcher::right(m)).base.base.node()
                    });
                }
            }
            IrOpcode::kInt32MulWithOverflow => {
                rt::local!(m, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
                if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
                    let mut val: i32 = 0;
                    let ovf = SignedMulOverflow32(
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                        ),
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ),
                        &raw mut val,
                    );
                    return Self::ReplaceInt32(this, if index == 0 { val } else { ovf as i32 });
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
                    return AdvancedReducer::Replace((*Int32BinopMatcher::right(m)).base.base.node());
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &1) {
                    return if index == 0 {
                        AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node())
                    } else {
                        Self::ReplaceInt32(this, 0)
                    };
                }
            }
            _ => {}
        }
        Reducer::NoChange()
    }
}

/// Returns true if "value << shift >> shift == value". This can be interpreted
/// as "left shifting |value| by |shift| doesn't shift away significant bits".
/// Or, equivalently, "left shifting |value| by |shift| doesn't have signed
/// overflow".
pub unsafe fn CanRevertLeftShiftWithRightShift_i32(value: i32, shift: i32) -> bool {
    if shift < 0 || shift >= 31 + 1 {
        // This shift would be UB in C++
        return false;
    }
    if ((value as u32).wrapping_shl(shift as u32) as i32).wrapping_shr(shift as u32) != value {
        return false;
    }
    true
}

pub unsafe fn CanRevertLeftShiftWithRightShift_isize(value: isize, shift: isize) -> bool {
    if shift < 0 || shift >= (63i32 + 1) as isize {
        // This shift would be UB in C++
        return false;
    }
    if ((value as usize).wrapping_shl(shift as u32) as isize).wrapping_shr(shift as u32) != value {
        return false;
    }
    true
}

pub unsafe fn CanTruncate(value: isize) -> bool { value >= i32::MIN as isize && value <= i32::MAX as isize }

impl MachineOperatorReducer {
    pub unsafe fn ReduceWord32Comparisons(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        // (x >> K) < (y >> K) => x < y   if only zeros shifted out
        if (*Int32BinopMatcher::left(m)).base.base.op()
            == MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this))
            && (*Int32BinopMatcher::right(m)).base.base.op()
                == MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this))
        {
            rt::local!(mleft, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
            rt::local!(mright, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mright, (*Int32BinopMatcher::right(m)).base.base.node());
            if (*Int32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3()
                && IntMatcher::<i32, 27>::Is(
                    Int32BinopMatcher::right(mright),
                    ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>
                    ),
                )
            {
                Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mleft)).base.base.node());
                Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(mright)).base.base.node());
                return Reducer::Changed(node);
            }
        }
        // Simplifying (x >> n) <= k into x <= (k << n), with "k << n" being
        // computed here at compile time.
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
            && (*Int32BinopMatcher::left(m)).base.base.op()
                == MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this))
            && Node::UseCount((*Int32BinopMatcher::left(m)).base.base.node()) == 1
        {
            let right = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
            ) as u32;
            rt::local!(mleft, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
            if (*Int32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3() {
                let shift = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>,
                );
                if CanRevertLeftShiftWithRightShift_i32(right as i32, shift) {
                    Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mleft)).base.base.node());
                    Node::ReplaceInput(node, 1, Self::Int32Constant(this, right.wrapping_shl(shift as u32) as i32));
                    return Reducer::Changed(node);
                }
            }
        }
        // Simplifying k <= (x >> n) into (k << n) <= x, with "k << n" being
        // computed here at compile time.
        if (*Int32BinopMatcher::left(m)).base.compiler_HasResolvedValue_const_a8ed3()
            && (*Int32BinopMatcher::right(m)).base.base.op()
                == MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this))
            && Node::UseCount((*Int32BinopMatcher::right(m)).base.base.node()) == 1
        {
            let left = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
            ) as u32;
            rt::local!(mright, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mright, (*Int32BinopMatcher::right(m)).base.base.node());
            if (*Int32BinopMatcher::right(mright)).base.compiler_HasResolvedValue_const_a8ed3() {
                let shift = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(Int32BinopMatcher::right(
                    mright,
                )
                    as *const ValueMatcher<i32, 27>);
                if CanRevertLeftShiftWithRightShift_i32(left as i32, shift) {
                    Node::ReplaceInput(node, 0, Self::Int32Constant(this, left.wrapping_shl(shift as u32) as i32));
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(mright)).base.base.node());
                    return Reducer::Changed(node);
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn Map64To32Comparison(this: *mut Self, op: *const Operator, sign_extended: bool) -> *const Operator {
        match Operator::opcode(op) as IrOpcode_Value {
            IrOpcode::kInt64LessThan => {
                if sign_extended {
                    MachineOperatorBuilder::Int32LessThan(Self::machine(this))
                } else {
                    MachineOperatorBuilder::Uint32LessThan(Self::machine(this))
                }
            }
            IrOpcode::kInt64LessThanOrEqual => {
                if sign_extended {
                    MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this))
                } else {
                    MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this))
                }
            }
            IrOpcode::kUint64LessThan => MachineOperatorBuilder::Uint32LessThan(Self::machine(this)),
            IrOpcode::kUint64LessThanOrEqual => MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this)),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn ReduceWord64Comparisons(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        let mut sign_extended = (*Int64BinopMatcher::left(m)).base.base.IsChangeInt32ToInt64()
            && (*Int64BinopMatcher::right(m)).base.base.IsChangeInt32ToInt64();
        if sign_extended
            || ((*Int64BinopMatcher::left(m)).base.base.IsChangeUint32ToUint64()
                && (*Int64BinopMatcher::right(m)).base.base.IsChangeUint32ToUint64())
        {
            Node::ReplaceInput(
                node,
                0,
                NodeProperties::GetValueInput((*Int64BinopMatcher::left(m)).base.base.node(), 0),
            );
            Node::ReplaceInput(
                node,
                1,
                NodeProperties::GetValueInput((*Int64BinopMatcher::right(m)).base.base.node(), 0),
            );
            NodeProperties::ChangeOp(node, Self::Map64To32Comparison(this, Node::op(node), sign_extended));
            return Reducer::Changed(node).FollowedBy(Self::Reduce(this, node));
        }
        // (x >> K) < (y >> K) => x < y   if only zeros shifted out
        // This is useful for Smi untagging, which results in such a shift.
        if (*Int64BinopMatcher::left(m)).base.base.op()
            == MachineOperatorBuilder::Word64SarShiftOutZeros(Self::machine(this))
            && (*Int64BinopMatcher::right(m)).base.base.op()
                == MachineOperatorBuilder::Word64SarShiftOutZeros(Self::machine(this))
        {
            rt::local!(mleft, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
            rt::local!(mright, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mright, (*Int64BinopMatcher::right(m)).base.base.node());
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
            ) && IntMatcher::<isize, 28>::Is_isize_ref(
                Int64BinopMatcher::right(mright),
                ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
                ),
            ) {
                Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(mleft)).base.base.node());
                Node::ReplaceInput(node, 1, (*Int64BinopMatcher::left(mright)).base.base.node());
                return Reducer::Changed(node);
            }
        }
        // Simplifying (x >> n) <= k into x <= (k << n), with "k << n" being
        // computed here at compile time.
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) && (*Int64BinopMatcher::left(m)).base.base.op()
            == MachineOperatorBuilder::Word64SarShiftOutZeros(Self::machine(this))
            && Node::UseCount((*Int64BinopMatcher::left(m)).base.base.node()) == 1
        {
            rt::local!(mleft, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
            let right = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
            ) as usize;
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
            ) {
                let shift = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(Int64BinopMatcher::right(
                    mleft,
                )
                    as *const ValueMatcher<isize, 28>);
                if CanRevertLeftShiftWithRightShift_isize(right as isize, shift) {
                    sign_extended = (*Int64BinopMatcher::left(mleft)).base.base.IsChangeInt32ToInt64();
                    let value = right.wrapping_shl(shift as u32);
                    // Reducing to 32-bit comparison when possible.
                    if (sign_extended || (*Int64BinopMatcher::left(mleft)).base.base.IsChangeUint32ToUint64())
                        && CanTruncate(value as isize)
                    {
                        NodeProperties::ChangeOp(node, Self::Map64To32Comparison(this, Node::op(node), sign_extended));
                        Node::ReplaceInput(
                            node,
                            0,
                            Node::InputAt((*Int64BinopMatcher::left(mleft)).base.base.node(), 0),
                        );
                        Node::ReplaceInput(node, 1, Self::Int32Constant(this, value as i32));
                        return Reducer::Changed(node).FollowedBy(Self::Reduce(this, node));
                    }
                    Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(mleft)).base.base.node());
                    Node::ReplaceInput(node, 1, Self::Int64Constant(this, value as isize));
                    return Reducer::Changed(node);
                }
            }
        }
        // Simplifying k <= (x >> n) into (k << n) <= x, with "k << n" being
        // computed here at compile time.
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
        ) && (*Int64BinopMatcher::right(m)).base.base.op()
            == MachineOperatorBuilder::Word64SarShiftOutZeros(Self::machine(this))
            && Node::UseCount((*Int64BinopMatcher::right(m)).base.base.node()) == 1
        {
            let left = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
            ) as usize;
            rt::local!(mright, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mright, (*Int64BinopMatcher::right(m)).base.base.node());
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(mright) as *const ValueMatcher<isize, 28>
            ) {
                let shift = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(Int64BinopMatcher::right(
                    mright,
                )
                    as *const ValueMatcher<isize, 28>);
                if CanRevertLeftShiftWithRightShift_isize(left as isize, shift) {
                    sign_extended = (*Int64BinopMatcher::left(mright)).base.base.IsChangeInt32ToInt64();
                    let value = left.wrapping_shl(shift as u32);
                    // Reducing to 32-bit comparison when possible.
                    if (sign_extended || (*Int64BinopMatcher::left(mright)).base.base.IsChangeUint32ToUint64())
                        && CanTruncate(value as isize)
                    {
                        NodeProperties::ChangeOp(node, Self::Map64To32Comparison(this, Node::op(node), sign_extended));
                        Node::ReplaceInput(node, 0, Self::Int32Constant(this, value as i32));
                        Node::ReplaceInput(
                            node,
                            1,
                            Node::InputAt((*Int64BinopMatcher::left(mright)).base.base.node(), 0),
                        );
                        return Reducer::Changed(node).FollowedBy(Self::Reduce(this, node));
                    }
                    Node::ReplaceInput(node, 0, Self::Int64Constant(this, value as isize));
                    Node::ReplaceInput(node, 1, (*Int64BinopMatcher::left(mright)).base.base.node());
                    return Reducer::Changed(node);
                }
            }
        }
        // If Int64Constant(c) can be casted from an Int32Constant:
        // -------------------------------------------------
        // Int64LessThan(Int32ToInt64(a), Int64Constant(c))
        // ====>
        // Int32LessThan(a,Int32Constant(c))
        // -------------------------------------------------
        if Node::opcode(node) == IrOpcode::kInt64LessThan || Node::opcode(node) == IrOpcode::kInt64LessThanOrEqual {
            // Int64LessThan(Int32ToInt64(a), Int64Constant(c))
            if (*Int64BinopMatcher::left(m)).base.base.IsChangeInt32ToInt64()
                && ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                )
            {
                let right_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                );
                // Int64Constant can be casted from an Int32Constant
                if right_value == right_value as i32 as isize {
                    let new_op: *const Operator = if Node::opcode(node) == IrOpcode::kInt64LessThan {
                        MachineOperatorBuilder::Int32LessThan(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this))
                    };
                    NodeProperties::ChangeOp(node, new_op);
                    Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(m)).base.base.InputAt(0));
                    Node::ReplaceInput(node, 1, Self::Int32Constant(this, right_value as i32));
                    return Reducer::Changed(node);
                } else if right_value < i32::MIN as isize {
                    // left > right always
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 0));
                    return Reducer::Changed(node);
                } else if right_value > i32::MAX as isize {
                    // left < right always
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 1));
                    return Reducer::Changed(node);
                }
            }
            // Int64LessThan(Int64Constant(c), Int32ToInt64(a))
            if (*Int64BinopMatcher::right(m)).base.base.IsChangeInt32ToInt64()
                && ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                )
            {
                let left_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>,
                );
                // Int64Constant can be casted from an Int32Constant
                if left_value == left_value as i32 as isize {
                    let new_op: *const Operator = if Node::opcode(node) == IrOpcode::kInt64LessThan {
                        MachineOperatorBuilder::Int32LessThan(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this))
                    };
                    NodeProperties::ChangeOp(node, new_op);
                    Node::ReplaceInput(node, 1, (*Int64BinopMatcher::right(m)).base.base.InputAt(0));
                    Node::ReplaceInput(node, 0, Self::Int32Constant(this, left_value as i32));
                    return Reducer::Changed(node);
                } else if left_value < i32::MIN as isize {
                    // left < right always
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 1));
                    return Reducer::Changed(node);
                } else if left_value > i32::MAX as isize {
                    // left > right always
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 0));
                    return Reducer::Changed(node);
                }
            }
        }
        // If Uint64Constant(c) can be casted from an Uint32Constant:
        // -------------------------------------------------
        // Uint64LessThan(Uint32ToInt64(a), Uint64Constant(c))
        // ====>
        // Uint32LessThan(a,Uint32Constant(c))
        // -------------------------------------------------
        if Node::opcode(node) == IrOpcode::kUint64LessThan || Node::opcode(node) == IrOpcode::kUint64LessThanOrEqual {
            // Uint64LessThan(Uint32ToInt64(a), Uint32Constant(c))
            if (*Int64BinopMatcher::left(m)).base.base.IsChangeUint32ToUint64()
                && ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                )
            {
                let right_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                ) as usize;
                // Uint64Constant can be casted from an Uint32Constant
                if right_value == right_value as u32 as usize {
                    let new_op: *const Operator = if Node::opcode(node) == IrOpcode::kUint64LessThan {
                        MachineOperatorBuilder::Uint32LessThan(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this))
                    };
                    NodeProperties::ChangeOp(node, new_op);
                    Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(m)).base.base.InputAt(0));
                    Node::ReplaceInput(node, 1, Self::Uint32Constant(this, right_value as u32));
                    return Reducer::Changed(node);
                } else {
                    // left < right always
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 1));
                    return Reducer::Changed(node);
                }
            }
            // Uint64LessThan(Uint64Constant(c), Uint32ToInt64(a))
            if (*Int64BinopMatcher::right(m)).base.base.IsChangeUint32ToUint64()
                && ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                )
            {
                let left_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>,
                ) as usize;
                // Uint64Constant can be casted from an Uint32Constant
                if left_value == left_value as u32 as usize {
                    let new_op: *const Operator = if Node::opcode(node) == IrOpcode::kUint64LessThan {
                        MachineOperatorBuilder::Uint32LessThan(Self::machine(this))
                    } else {
                        MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this))
                    };
                    NodeProperties::ChangeOp(node, new_op);
                    Node::ReplaceInput(node, 1, (*Int64BinopMatcher::right(m)).base.base.InputAt(0));
                    Node::ReplaceInput(node, 0, Self::Uint32Constant(this, left_value as u32));
                    return Reducer::Changed(node);
                } else {
                    // left > right always
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 0));
                    return Reducer::Changed(node);
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWord32Shifts(this: *mut Self, node: *mut Node) -> Reduction {
        if MachineOperatorBuilder::Word32ShiftIsSafe(Self::machine(this)) {
            // Remove the explicit 'and' with 0x1F if the shift provided by the machine
            // instruction matches that required by JavaScript.
            rt::local!(m, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
            if (*Int32BinopMatcher::right(m)).base.base.IsWord32And() {
                rt::local!(mright, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                    mright,
                    (*Int32BinopMatcher::right(m)).base.base.node(),
                );
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(mright), &0x1F) {
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(mright)).base.base.node());
                    return Reducer::Changed(node);
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWord32Shl(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x << 0 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K << K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                ShlWithWraparound_i32(
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                    ),
                    *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ),
                ),
            );
        }
        if IntMatcher::<i32, 27>::IsInRange(Int32BinopMatcher::right(m), &1, &31) {
            if (*Int32BinopMatcher::left(m)).base.base.IsWord32Sar()
                || (*Int32BinopMatcher::left(m)).base.base.IsWord32Shr()
            {
                rt::local!(mleft, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
                // If x >> K only shifted out zeros:
                // (x >> K) << L => x           if K == L
                // (x >> K) << L => x >> (K-L) if K > L
                // (x >> K) << L => x << (L-K)  if K < L
                // Since this is used for Smi untagging, we currently only need it for
                // signed shifts.
                if (*mleft).base.op() == MachineOperatorBuilder::Word32SarShiftOutZeros(Self::machine(this))
                    && IntMatcher::<i32, 27>::IsInRange(Int32BinopMatcher::right(mleft), &1, &31)
                {
                    let x = (*Int32BinopMatcher::left(mleft)).base.base.node();
                    let k = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>,
                    );
                    let l = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    );
                    if k == l {
                        return AdvancedReducer::Replace(x);
                    } else if k > l {
                        Node::ReplaceInput(node, 0, x);
                        Node::ReplaceInput(node, 1, Self::Uint32Constant(this, k.wrapping_sub(l) as u32));
                        NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32Sar(Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Self::ReduceWord32Sar(this, node));
                    } else {
                        Node::ReplaceInput(node, 0, x);
                        Node::ReplaceInput(node, 1, Self::Uint32Constant(this, l.wrapping_sub(k) as u32));
                        return Reducer::Changed(node);
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if IntMatcher::<i32, 27>::Is(
                    Int32BinopMatcher::right(mleft),
                    ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ),
                ) {
                    Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mleft)).base.base.node());
                    Node::ReplaceInput(
                        node,
                        1,
                        Self::Uint32Constant(
                            this,
                            u32::MAX.wrapping_shl(*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>,
                            ) as u32),
                        ),
                    );
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32And(Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Self::ReduceWord32And(this, node));
                }
            }
        }
        Self::ReduceWord32Shifts(this, node)
    }

    pub unsafe fn ReduceWord64Shl(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x << 0 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K << K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt64(
                this,
                ShlWithWraparound_isize(
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                    ),
                    *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ),
                ),
            );
        }
        if IntMatcher::<isize, 28>::IsInRange_isize_ref(Int64BinopMatcher::right(m), &1, &63)
            && ((*Int64BinopMatcher::left(m)).base.base.IsWord64Sar()
                || (*Int64BinopMatcher::left(m)).base.base.IsWord64Shr())
        {
            rt::local!(mleft, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
            // If x >> K only shifted out zeros:
            // (x >> K) << L => x           if K == L
            // (x >> K) << L => x >> (K-L) if K > L
            // (x >> K) << L => x << (L-K)  if K < L
            // Since this is used for Smi untagging, we currently only need it for
            // signed shifts.
            if (*mleft).base.op() == MachineOperatorBuilder::Word64SarShiftOutZeros(Self::machine(this))
                && IntMatcher::<isize, 28>::IsInRange_isize_ref(Int64BinopMatcher::right(mleft), &1, &63)
            {
                let x = (*Int64BinopMatcher::left(mleft)).base.base.node();
                let k = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
                );
                let l = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                );
                if k == l {
                    return AdvancedReducer::Replace(x);
                } else if k > l {
                    Node::ReplaceInput(node, 0, x);
                    Node::ReplaceInput(node, 1, Self::Uint64Constant(this, k.wrapping_sub(l) as usize));
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word64Sar(Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Self::ReduceWord64Sar(this, node));
                } else {
                    Node::ReplaceInput(node, 0, x);
                    Node::ReplaceInput(node, 1, Self::Uint64Constant(this, l.wrapping_sub(k) as usize));
                    return Reducer::Changed(node);
                }
            }
            // (x >>> K) << K => x & ~(2^K - 1)
            // (x >> K) << K => x & ~(2^K - 1)
            if IntMatcher::<isize, 28>::Is_isize_ref(
                Int64BinopMatcher::right(mleft),
                ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                ),
            ) {
                Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(mleft)).base.base.node());
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint64Constant(
                        this,
                        usize::MAX.wrapping_shl(*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                        ) as u32),
                    ),
                );
                NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word64And(Self::machine(this)));
                return Reducer::Changed(node).FollowedBy(Self::ReduceWord64And(this, node));
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWord32Shr(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Uint32BinopMatcher);
        Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
            // x >>> 0 => x
            return AdvancedReducer::Replace((*Uint32BinopMatcher::left(m)).base.base.node());
        }
        if Uint32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K >>> K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                (*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                    Uint32BinopMatcher::left(m) as *const ValueMatcher<u32, 27>
                ))
                .wrapping_shr(
                    *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                    ) & 31,
                ) as i32,
            );
        }
        if (*Uint32BinopMatcher::left(m)).base.base.IsWord32And()
            && (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            rt::local!(mleft, Uint32BinopMatcher);
            Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(mleft, (*Uint32BinopMatcher::left(m)).base.base.node());
            if (*Uint32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3() {
                let shift = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                    Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                ) & 31;
                let mask = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                    Uint32BinopMatcher::right(mleft) as *const ValueMatcher<u32, 27>,
                );
                if mask.wrapping_shr(shift) == 0 {
                    // (m >>> s) == 0 implies ((x & m) >>> s) == 0
                    return Self::ReplaceInt32(this, 0);
                }
            }
        }
        Self::ReduceWord32Shifts(this, node)
    }

    pub unsafe fn ReduceWord64Shr(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Uint64BinopMatcher);
        Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(m, node);
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &0) {
            // x >>> 0 => x
            return AdvancedReducer::Replace((*Uint64BinopMatcher::left(m)).base.base.node());
        }
        if Uint64BinopMatcher::compiler_IsFoldable_const_8dc67::<usize, 28>(m) {
            // K >> K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt64(
                this,
                (*ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                    Uint64BinopMatcher::left(m) as *const ValueMatcher<usize, 28>
                ))
                .wrapping_shr(
                    (*ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
                    ) & 63) as u32,
                ) as isize,
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWord32Sar(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x >> 0 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K >> K => K  (K stands for arbitrary constants)
            return Self::ReplaceInt32(
                this,
                (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                ))
                .wrapping_shr(
                    (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ) & 31) as u32,
                ),
            );
        }
        if (*Int32BinopMatcher::left(m)).base.base.IsWord32Shl() {
            rt::local!(mleft, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
            if NodeMatcher::IsComparison(Int32BinopMatcher::left(mleft) as *const NodeMatcher) {
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &31)
                    && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(mleft), &31)
                {
                    // Comparison << 31 >> 31 => 0 - Comparison
                    Node::ReplaceInput(node, 0, Self::Int32Constant(this, 0));
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::left(mleft)).base.base.node());
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Int32Sub(Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Self::ReduceInt32Sub(this, node));
                }
            } else if (*Int32BinopMatcher::left(mleft)).base.base.IsLoad() {
                let rep = LoadRepresentationOf(Node::op((*Int32BinopMatcher::left(mleft)).base.base.node()));
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &24)
                    && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(mleft), &24)
                    && rep.op_eq(MachineType::Int8())
                {
                    // Load[kMachInt8] << 24 >> 24 => Load[kMachInt8]
                    return AdvancedReducer::Replace((*Int32BinopMatcher::left(mleft)).base.base.node());
                }
                if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &16)
                    && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(mleft), &16)
                    && rep.op_eq(MachineType::Int16())
                {
                    // Load[kMachInt16] << 16 >> 16 => Load[kMachInt8]
                    return AdvancedReducer::Replace((*Int32BinopMatcher::left(mleft)).base.base.node());
                }
            }
        }
        Self::ReduceWord32Shifts(this, node)
    }

    pub unsafe fn ReduceWord64Sar(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x >> 0 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            return Self::ReplaceInt64(
                this,
                (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                ))
                .wrapping_shr(
                    (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ) & 63) as u32,
                ),
            );
        }
        Reducer::NoChange()
    }

    /// These reductions can be applied to operations of different word sizes.
    /// Use Word32Adapter or Word64Adapter to specialize for a particular one.
    pub unsafe fn ReduceWordNAnd_Word32Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x & 0  => 0
            return AdvancedReducer::Replace((*Int32BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
            // x & -1 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &1) {
            // (x + x) & 1 => 0
            let mut left = (*Int32BinopMatcher::left(m)).base.base.node();
            while Node::opcode(left) == IrOpcode::kTruncateInt64ToInt32
                || Node::opcode(left) == IrOpcode::kChangeInt32ToInt64
                || Node::opcode(left) == IrOpcode::kChangeUint32ToUint64
            {
                left = Node::InputAt(left, 0);
            }
            if (Node::opcode(left) == IrOpcode::kInt32Add || Node::opcode(left) == IrOpcode::kInt64Add)
                && Node::InputAt(left, 0) == Node::InputAt(left, 1)
            {
                return Word32Adapter::ReplaceIntN(&raw mut a, 0);
            }
        }
        if NodeMatcher::IsComparison(Int32BinopMatcher::left(m) as *const NodeMatcher)
            && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &1)
        {
            // CMP & 1 => CMP
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K & K  => K  (K stands for arbitrary constants)
            return Word32Adapter::ReplaceIntN(
                &raw mut a,
                *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                ) & *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                ),
            );
        }
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x & x => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Word32Adapter::IsWordNAnd_Int32Matcher(*Int32BinopMatcher::left(m))
            && (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            rt::local!(mleft, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
            if (*Int32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3() {
                // (x & K) & K => x & K
                Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mleft)).base.base.node());
                Node::ReplaceInput(
                    node,
                    1,
                    Word32Adapter::IntNConstant(
                        &raw mut a,
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ) & *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>,
                        ),
                    ),
                );
                return Reducer::Changed(node).FollowedBy(Word32Adapter::ReduceWordNAnd(&raw mut a, node));
            }
        }
        if IntMatcher::<i32, 27>::compiler_IsNegativePowerOf2_const_7de7b(Int32BinopMatcher::right(m)) {
            let mask = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
            );
            let neg_mask = NegateWithWraparound_i32(mask);
            if Word32Adapter::IsWordNShl_Int32Matcher(*Int32BinopMatcher::left(m)) {
                rt::local!(mleft, Uint32BinopMatcher);
                Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
                if (*Uint32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3()
                    && (*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::right(mleft) as *const ValueMatcher<u32, 27>
                    ) as usize
                        & (Word32Adapter::WORD_SIZE - 1))
                        >= CountTrailingZeros_i32_32(mask) as usize
                {
                    // (x << L) & (-1 << K) => x << L iff L >= K
                    return AdvancedReducer::Replace((*mleft).base.node());
                }
            } else if Word32Adapter::IsIntNAdd_Int32Matcher(*Int32BinopMatcher::left(m)) {
                rt::local!(mleft, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
                if (*Int32BinopMatcher::right(mleft)).base.compiler_HasResolvedValue_const_a8ed3()
                    && (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>
                    ) & mask)
                        == *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(mleft) as *const ValueMatcher<i32, 27>
                        )
                {
                    // (x + (K << L)) & (-1 << L) => (x & (-1 << L)) + (K << L)
                    Node::ReplaceInput(
                        node,
                        0,
                        Word32Adapter::WordNAnd(
                            &raw mut a,
                            (*Int32BinopMatcher::left(mleft)).base.base.node(),
                            (*Int32BinopMatcher::right(m)).base.base.node(),
                        ),
                    );
                    Node::ReplaceInput(node, 1, (*Int32BinopMatcher::right(mleft)).base.base.node());
                    NodeProperties::ChangeOp(node, Word32Adapter::IntNAdd(&raw mut a, Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Word32Adapter::ReduceIntNAdd(&raw mut a, node));
                }
                if Word32Adapter::IsIntNMul_Int32Matcher(*Int32BinopMatcher::left(mleft)) {
                    rt::local!(mleftleft, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleftleft,
                        (*Int32BinopMatcher::left(mleft)).base.base.node(),
                    );
                    if IntMatcher::<i32, 27>::IsMultipleOf(Int32BinopMatcher::right(mleftleft), neg_mask) {
                        // (y * (K << L) + x) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::ReplaceInput(
                            node,
                            0,
                            Word32Adapter::WordNAnd(
                                &raw mut a,
                                (*Int32BinopMatcher::right(mleft)).base.base.node(),
                                (*Int32BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftleft).base.node());
                        NodeProperties::ChangeOp(node, Word32Adapter::IntNAdd(&raw mut a, Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word32Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
                if Word32Adapter::IsIntNMul_Int32Matcher(*Int32BinopMatcher::right(mleft)) {
                    rt::local!(mleftright, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleftright,
                        (*Int32BinopMatcher::right(mleft)).base.base.node(),
                    );
                    if IntMatcher::<i32, 27>::IsMultipleOf(Int32BinopMatcher::right(mleftright), neg_mask) {
                        // (x + y * (K << L)) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::ReplaceInput(
                            node,
                            0,
                            Word32Adapter::WordNAnd(
                                &raw mut a,
                                (*Int32BinopMatcher::left(mleft)).base.base.node(),
                                (*Int32BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftright).base.node());
                        NodeProperties::ChangeOp(node, Word32Adapter::IntNAdd(&raw mut a, Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word32Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
                if Word32Adapter::IsWordNShl_Int32Matcher(*Int32BinopMatcher::left(mleft)) {
                    rt::local!(mleftleft, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleftleft,
                        (*Int32BinopMatcher::left(mleft)).base.base.node(),
                    );
                    if IntMatcher::<i32, 27>::Is(
                        Int32BinopMatcher::right(mleftleft),
                        &(CountTrailingZeros_i32_32(mask) as i32),
                    ) {
                        // (y << L + x) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::ReplaceInput(
                            node,
                            0,
                            Word32Adapter::WordNAnd(
                                &raw mut a,
                                (*Int32BinopMatcher::right(mleft)).base.base.node(),
                                (*Int32BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftleft).base.node());
                        NodeProperties::ChangeOp(node, Word32Adapter::IntNAdd(&raw mut a, Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word32Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
                if Word32Adapter::IsWordNShl_Int32Matcher(*Int32BinopMatcher::right(mleft)) {
                    rt::local!(mleftright, Int32BinopMatcher);
                    Int32BinopMatcher::compiler_ctor_Node_ptr_49410(
                        mleftright,
                        (*Int32BinopMatcher::right(mleft)).base.base.node(),
                    );
                    if IntMatcher::<i32, 27>::Is(
                        Int32BinopMatcher::right(mleftright),
                        &(CountTrailingZeros_i32_32(mask) as i32),
                    ) {
                        // (x + y << L) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::ReplaceInput(
                            node,
                            0,
                            Word32Adapter::WordNAnd(
                                &raw mut a,
                                (*Int32BinopMatcher::left(mleft)).base.base.node(),
                                (*Int32BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftright).base.node());
                        NodeProperties::ChangeOp(node, Word32Adapter::IntNAdd(&raw mut a, Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word32Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
            } else if Word32Adapter::IsIntNMul_Int32Matcher(*Int32BinopMatcher::left(m)) {
                rt::local!(mleft, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
                if IntMatcher::<i32, 27>::IsMultipleOf(Int32BinopMatcher::right(mleft), neg_mask) {
                    // (x * (K << L)) & (-1 << L) => x * (K << L)
                    return AdvancedReducer::Replace((*mleft).base.node());
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWordNAnd_Word64Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x & 0  => 0
            return AdvancedReducer::Replace((*Int64BinopMatcher::right(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &-1) {
            // x & -1 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &1) {
            // (x + x) & 1 => 0
            let mut left = (*Int64BinopMatcher::left(m)).base.base.node();
            while Node::opcode(left) == IrOpcode::kTruncateInt64ToInt32
                || Node::opcode(left) == IrOpcode::kChangeInt32ToInt64
                || Node::opcode(left) == IrOpcode::kChangeUint32ToUint64
            {
                left = Node::InputAt(left, 0);
            }
            if (Node::opcode(left) == IrOpcode::kInt32Add || Node::opcode(left) == IrOpcode::kInt64Add)
                && Node::InputAt(left, 0) == Node::InputAt(left, 1)
            {
                return Word64Adapter::ReplaceIntN(&raw mut a, 0);
            }
        }
        if NodeMatcher::IsComparison(Int64BinopMatcher::left(m) as *const NodeMatcher)
            && IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &1)
        {
            // CMP & 1 => CMP
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K & K  => K  (K stands for arbitrary constants)
            return Word64Adapter::ReplaceIntN(
                &raw mut a,
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                ) & *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                ),
            );
        }
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x & x => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Word64Adapter::IsWordNAnd_Int64Matcher(Int64BinopMatcher::left(m))
            && ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
            )
        {
            rt::local!(mleft, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
            ) {
                // (x & K) & K => x & K
                Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(mleft)).base.base.node());
                Node::ReplaceInput(
                    node,
                    1,
                    Word64Adapter::IntNConstant(
                        &raw mut a,
                        *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                        ) & *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(Int64BinopMatcher::right(
                            mleft,
                        )
                            as *const ValueMatcher<isize, 28>),
                    ),
                );
                return Reducer::Changed(node).FollowedBy(Word64Adapter::ReduceWordNAnd(&raw mut a, node));
            }
        }
        if IntMatcher::<isize, 28>::compiler_IsNegativePowerOf2_const_bb7fa(Int64BinopMatcher::right(m)) {
            let mask = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
            );
            let neg_mask = NegateWithWraparound_isize(mask);
            if Word64Adapter::IsWordNShl_Int64Matcher(Int64BinopMatcher::left(m)) {
                rt::local!(mleft, Uint64BinopMatcher);
                Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
                if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                    Uint64BinopMatcher::right(mleft) as *const ValueMatcher<usize, 28>
                ) && (*ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                    Uint64BinopMatcher::right(mleft) as *const ValueMatcher<usize, 28>,
                ) & (Word64Adapter::WORD_SIZE - 1))
                    >= CountTrailingZeros_isize_64(mask) as usize
                {
                    // (x << L) & (-1 << K) => x << L iff L >= K
                    return AdvancedReducer::Replace((*mleft).base.node());
                }
            } else if Word64Adapter::IsIntNAdd_Int64Matcher(Int64BinopMatcher::left(m)) {
                rt::local!(mleft, Int64BinopMatcher);
                Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
                if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                    Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
                ) && (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>,
                ) & mask)
                    == *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(mleft) as *const ValueMatcher<isize, 28>
                    )
                {
                    // (x + (K << L)) & (-1 << L) => (x & (-1 << L)) + (K << L)
                    Node::ReplaceInput(
                        node,
                        0,
                        Word64Adapter::WordNAnd(
                            &raw mut a,
                            (*Int64BinopMatcher::left(mleft)).base.base.node(),
                            (*Int64BinopMatcher::right(m)).base.base.node(),
                        ),
                    );
                    Node::ReplaceInput(node, 1, (*Int64BinopMatcher::right(mleft)).base.base.node());
                    NodeProperties::ChangeOp(node, Word64Adapter::IntNAdd(Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Word64Adapter::ReduceIntNAdd(&raw mut a, node));
                }
                if Word64Adapter::IsIntNMul_Int64Matcher(Int64BinopMatcher::left(mleft)) {
                    rt::local!(mleftleft, Int64BinopMatcher);
                    Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(
                        mleftleft,
                        (*Int64BinopMatcher::left(mleft)).base.base.node(),
                    );
                    if IntMatcher::<isize, 28>::IsMultipleOf_isize(Int64BinopMatcher::right(mleftleft), neg_mask) {
                        // (y * (K << L) + x) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::ReplaceInput(
                            node,
                            0,
                            Word64Adapter::WordNAnd(
                                &raw mut a,
                                (*Int64BinopMatcher::right(mleft)).base.base.node(),
                                (*Int64BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftleft).base.node());
                        NodeProperties::ChangeOp(node, Word64Adapter::IntNAdd(Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word64Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
                if Word64Adapter::IsIntNMul_Int64Matcher(Int64BinopMatcher::right(mleft)) {
                    rt::local!(mleftright, Int64BinopMatcher);
                    Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(
                        mleftright,
                        (*Int64BinopMatcher::right(mleft)).base.base.node(),
                    );
                    if IntMatcher::<isize, 28>::IsMultipleOf_isize(Int64BinopMatcher::right(mleftright), neg_mask) {
                        // (x + y * (K << L)) & (-1 << L) => (x & (-1 << L)) + y * (K << L)
                        Node::ReplaceInput(
                            node,
                            0,
                            Word64Adapter::WordNAnd(
                                &raw mut a,
                                (*Int64BinopMatcher::left(mleft)).base.base.node(),
                                (*Int64BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftright).base.node());
                        NodeProperties::ChangeOp(node, Word64Adapter::IntNAdd(Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word64Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
                if Word64Adapter::IsWordNShl_Int64Matcher(Int64BinopMatcher::left(mleft)) {
                    rt::local!(mleftleft, Int64BinopMatcher);
                    Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(
                        mleftleft,
                        (*Int64BinopMatcher::left(mleft)).base.base.node(),
                    );
                    if IntMatcher::<isize, 28>::Is_isize_ref(
                        Int64BinopMatcher::right(mleftleft),
                        &(CountTrailingZeros_isize_64(mask) as isize),
                    ) {
                        // (y << L + x) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::ReplaceInput(
                            node,
                            0,
                            Word64Adapter::WordNAnd(
                                &raw mut a,
                                (*Int64BinopMatcher::right(mleft)).base.base.node(),
                                (*Int64BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftleft).base.node());
                        NodeProperties::ChangeOp(node, Word64Adapter::IntNAdd(Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word64Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
                if Word64Adapter::IsWordNShl_Int64Matcher(Int64BinopMatcher::right(mleft)) {
                    rt::local!(mleftright, Int64BinopMatcher);
                    Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(
                        mleftright,
                        (*Int64BinopMatcher::right(mleft)).base.base.node(),
                    );
                    if IntMatcher::<isize, 28>::Is_isize_ref(
                        Int64BinopMatcher::right(mleftright),
                        &(CountTrailingZeros_isize_64(mask) as isize),
                    ) {
                        // (x + y << L) & (-1 << L) => (x & (-1 << L)) + y << L
                        Node::ReplaceInput(
                            node,
                            0,
                            Word64Adapter::WordNAnd(
                                &raw mut a,
                                (*Int64BinopMatcher::left(mleft)).base.base.node(),
                                (*Int64BinopMatcher::right(m)).base.base.node(),
                            ),
                        );
                        Node::ReplaceInput(node, 1, (*mleftright).base.node());
                        NodeProperties::ChangeOp(node, Word64Adapter::IntNAdd(Self::machine(this)));
                        return Reducer::Changed(node).FollowedBy(Word64Adapter::ReduceIntNAdd(&raw mut a, node));
                    }
                }
            } else if Word64Adapter::IsIntNMul_Int64Matcher(Int64BinopMatcher::left(m)) {
                rt::local!(mleft, Int64BinopMatcher);
                Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
                if IntMatcher::<isize, 28>::IsMultipleOf_isize(Int64BinopMatcher::right(mleft), neg_mask) {
                    // (x * (K << L)) & (-1 << L) => x * (K << L)
                    return AdvancedReducer::Replace((*mleft).base.node());
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceUintNLessThanOrEqual_Word32Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m, Uint32BinopMatcher);
        Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
        let kMaxUIntN: u32 = u32::MAX;
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::left(m), &0) {
            // 0 <= x  =>  true
            return Self::ReplaceBool(this, true);
        }
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &raw const kMaxUIntN) {
            // x <= M  =>  true
            return Self::ReplaceBool(this, true);
        }
        if Uint32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K <= K  =>  K  (K stands for arbitrary constants)
            return Self::ReplaceBool(
                this,
                *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                    Uint32BinopMatcher::left(m) as *const ValueMatcher<u32, 27>
                ) <= *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                    Uint32BinopMatcher::right(m) as *const ValueMatcher<u32, 27>
                ),
            );
        }
        if Uint32BinopMatcher::LeftEqualsRight(m) {
            // x <= x  =>  true
            return Self::ReplaceBool(this, true);
        }
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
            // x <= 0  =>  x == 0
            NodeProperties::ChangeOp(node, Word32Adapter::WordNEqual(Self::machine(this)));
            return Reducer::Changed(node);
        }
        Word32Adapter::ReduceWordNComparisons(&raw mut a, node)
    }

    pub unsafe fn ReduceUintNLessThanOrEqual_Word64Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m, Uint64BinopMatcher);
        Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(m, node);
        let kMaxUIntN: usize = usize::MAX;
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::left(m), &0) {
            // 0 <= x  =>  true
            return Self::ReplaceBool(this, true);
        }
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &raw const kMaxUIntN) {
            // x <= M  =>  true
            return Self::ReplaceBool(this, true);
        }
        if Uint64BinopMatcher::compiler_IsFoldable_const_8dc67::<usize, 28>(m) {
            // K <= K  =>  K  (K stands for arbitrary constants)
            return Self::ReplaceBool(
                this,
                *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                    Uint64BinopMatcher::left(m) as *const ValueMatcher<usize, 28>
                ) <= *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                    Uint64BinopMatcher::right(m) as *const ValueMatcher<usize, 28>
                ),
            );
        }
        if Uint64BinopMatcher::LeftEqualsRight(m) {
            // x <= x  =>  true
            return Self::ReplaceBool(this, true);
        }
        if IntMatcher::<usize, 28>::Is_usize_ref(Uint64BinopMatcher::right(m), &0) {
            // x <= 0  =>  x == 0
            NodeProperties::ChangeOp(node, Word64Adapter::WordNEqual(Self::machine(this)));
            return Reducer::Changed(node);
        }
        Word64Adapter::ReduceWordNComparisons(&raw mut a, node)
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
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(masked_value & !mask, 0);
        rt::check!(_cmp, V8_Fatal, c"masked_value & ~mask == 0");
        this
    }

    #[inline]
    pub unsafe fn Detect(
        node: *mut Node,
    ) -> __Cr_optional_695cf<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250> {
        // There are two patterns to check for here:
        // 1. Single-bit checks: `(val >> shift) & 1`, where:
        //    - the shift may be omitted, and/or
        //    - the result may be truncated from 64 to 32
        // 2. Equality checks: `(val & mask) == expected`, where:
        //    - val may be truncated from 64 to 32 before masking (see
        //      ReduceWordEqualForConstantRhs)
        if Node::opcode(node) == IrOpcode::kWord32Equal {
            rt::local!(eq, Uint32BinopMatcher);
            Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(eq, node);
            if (*Uint32BinopMatcher::left(eq)).base.base.IsWord32And() {
                rt::local!(mand, Uint32BinopMatcher);
                Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(
                    mand,
                    (*Uint32BinopMatcher::left(eq)).base.base.node(),
                );
                if (*Uint32BinopMatcher::right(mand)).base.compiler_HasResolvedValue_const_a8ed3()
                    && (*Uint32BinopMatcher::right(eq)).base.compiler_HasResolvedValue_const_a8ed3()
                {
                    let mask = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(Uint32BinopMatcher::right(
                        mand,
                    )
                        as *const ValueMatcher<u32, 27>);
                    let masked_value = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::right(eq) as *const ValueMatcher<u32, 27>,
                    );
                    if (masked_value & !mask) != 0 {
                        return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_9b70d();
                    }
                    if (*Uint32BinopMatcher::left(mand)).base.base.IsTruncateInt64ToInt32() {
                        return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(&mut Self::new(NodeProperties::GetValueInput((*Uint32BinopMatcher::left(mand)).base.base.node(), 0), mask, masked_value, true));
                    } else {
                        return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(&mut Self::new((*Uint32BinopMatcher::left(mand)).base.base.node(), mask, masked_value, false));
                    }
                }
            }
        } else if Node::opcode(node) == IrOpcode::kTruncateInt64ToInt32 {
            return Self::TryDetectShiftAndMaskOneBit_Word64Adapter(NodeProperties::GetValueInput(node, 0));
        } else {
            return Self::TryDetectShiftAndMaskOneBit_Word32Adapter(node);
        }
        __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_9b70d()
    }

    #[inline]
    pub unsafe fn TryCombine(
        this: *mut Self,
        other: *const Self,
    ) -> __Cr_optional_695cf<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250> {
        if (*this).source != (*other).source || (*this).truncate_from_64_bit != (*other).truncate_from_64_bit {
            return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_9b70d();
        }
        let overlapping_bits = (*this).mask & (*other).mask;
        // It would be kind of strange to have any overlapping bits, but they can be
        // allowed as long as they don't require opposite values in the same
        // positions.
        if ((*this).masked_value & overlapping_bits) != ((*other).masked_value & overlapping_bits) {
            return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_9b70d();
        }
        __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(
            &mut Self::new(
                (*this).source,
                (*this).mask | (*other).mask,
                (*this).masked_value | (*other).masked_value,
                (*this).truncate_from_64_bit,
            ),
        )
    }

    #[inline]
    pub unsafe fn TryDetectShiftAndMaskOneBit_Word32Adapter(
        node: *mut Node,
    ) -> __Cr_optional_695cf<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250> {
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        if Word32Adapter::IsWordNAnd_NodeMatcher(NodeMatcher::new(node)) {
            rt::local!(mand, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mand, node);
            if (*Int32BinopMatcher::right(mand)).base.compiler_HasResolvedValue_const_a8ed3()
                && *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(mand) as *const ValueMatcher<i32, 27>
                ) == 1
            {
                if Word32Adapter::IsWordNShr::<i32>(*Int32BinopMatcher::left(mand))
                    || Word32Adapter::IsWordNSar::<i32>(*Int32BinopMatcher::left(mand))
                {
                    rt::local!(shift, Uint32BinopMatcher);
                    Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(
                        shift,
                        (*Int32BinopMatcher::left(mand)).base.base.node(),
                    );
                    if (*Uint32BinopMatcher::right(shift)).base.compiler_HasResolvedValue_const_a8ed3()
                        && *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(shift) as *const ValueMatcher<u32, 27>,
                        ) < 32
                    {
                        let mask = 1i32.wrapping_shl(*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                            Uint32BinopMatcher::right(shift) as *const ValueMatcher<u32, 27>,
                        )) as u32;
                        return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(&mut Self::new((*Uint32BinopMatcher::left(shift)).base.base.node(), mask, mask, Word32Adapter::WORD_SIZE == 64));
                    }
                }
                return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(&mut Self::new((*Int32BinopMatcher::left(mand)).base.base.node(), 1, 1, Word32Adapter::WORD_SIZE == 64));
            }
        }
        __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_9b70d()
    }

    #[inline]
    pub unsafe fn TryDetectShiftAndMaskOneBit_Word64Adapter(
        node: *mut Node,
    ) -> __Cr_optional_695cf<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250> {
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        if Word64Adapter::IsWordNAnd_NodeMatcher(NodeMatcher::new(node)) {
            rt::local!(mand, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mand, node);
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(mand) as *const ValueMatcher<isize, 28>
            ) && *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                Int64BinopMatcher::right(mand) as *const ValueMatcher<isize, 28>
            ) == 1
            {
                if Word64Adapter::IsWordNShr::<isize>(Int64BinopMatcher::left(mand))
                    || Word64Adapter::IsWordNSar::<isize>(Int64BinopMatcher::left(mand))
                {
                    rt::local!(shift, Uint64BinopMatcher);
                    Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(
                        shift,
                        (*Int64BinopMatcher::left(mand)).base.base.node(),
                    );
                    if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                        Uint64BinopMatcher::right(shift) as *const ValueMatcher<usize, 28>,
                    ) && *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(Uint64BinopMatcher::right(
                        shift,
                    )
                        as *const ValueMatcher<usize, 28>)
                        < 32
                    {
                        let mask = 1i32.wrapping_shl(*ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                            Uint64BinopMatcher::right(shift) as *const ValueMatcher<usize, 28>,
                        ) as u32) as u32;
                        return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(&mut Self::new((*Uint64BinopMatcher::left(shift)).base.base.node(), mask, mask, Word64Adapter::WORD_SIZE == 64));
                    }
                }
                return __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_T_389_cfb17(&mut Self::new((*Int64BinopMatcher::left(mand)).base.base.node(), 1, 1, Word64Adapter::WORD_SIZE == 64));
            }
        }
        __Cr_optional_695cf::<Self, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_new_9b70d()
    }
}

impl MachineOperatorReducer {
    pub unsafe fn ReduceWord32And(this: *mut Self, node: *mut Node) -> Reduction {
        let reduction = Self::ReduceWordNAnd_Word32Adapter(this, node);
        if reduction.Changed() {
            return reduction;
        }
        // Attempt to detect multiple bitfield checks from the same bitfield struct
        // and fold them into a single check.
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        let mut right_bitfield = BitfieldCheck::Detect((*Int32BinopMatcher::right(m)).base.base.node());
        if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_to_bool_const_f2ef7(&raw const right_bitfield) {
            let mut left_bitfield = BitfieldCheck::Detect((*Int32BinopMatcher::left(m)).base.base.node());
            if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_to_bool_const_f2ef7(&raw const left_bitfield) {
                let mut combined_bitfield = BitfieldCheck::TryCombine(__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_op_arrow_27cff(&raw mut left_bitfield), __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_op_deref_6b635(&raw mut right_bitfield));
                if __Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_to_bool_const_f2ef7(&raw const combined_bitfield) {
                    let mut source = (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).source;
                    if (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).truncate_from_64_bit {
                        source = Self::TruncateInt64ToInt32(this, source);
                    }
                    Node::ReplaceInput(node, 0, Self::Word32And(this, source, (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).mask));
                    Node::ReplaceInput(node, 1, Self::Int32Constant(this, (*__Cr_optional_695cf::<BitfieldCheck, __Cr___optional_move_base_BitfieldCheck_1_b1250>::__Cr_op_arrow_27cff(&raw mut combined_bitfield)).masked_value as i32));
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32Equal(Self::machine(this)));
                    return Reducer::Changed(node).FollowedBy(Self::ReduceWord32Equal(this, node));
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWord64And(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceWordNAnd_Word64Adapter(this, node)
    }

    pub unsafe fn TryMatchWord32Ror(this: *mut Self, node: *mut Node) -> Reduction {
        // Recognize rotation, we are matching and transforming as follows:
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if y & 31 != 0
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if y & 31 != 0
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // multiples of 32.

        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        let shl: *mut Node;
        let shr: *mut Node;
        if (*Int32BinopMatcher::left(m)).base.base.IsWord32Shl()
            && (*Int32BinopMatcher::right(m)).base.base.IsWord32Shr()
        {
            shl = (*Int32BinopMatcher::left(m)).base.base.node();
            shr = (*Int32BinopMatcher::right(m)).base.base.node();
        } else if (*Int32BinopMatcher::left(m)).base.base.IsWord32Shr()
            && (*Int32BinopMatcher::right(m)).base.base.IsWord32Shl()
        {
            shl = (*Int32BinopMatcher::right(m)).base.base.node();
            shr = (*Int32BinopMatcher::left(m)).base.base.node();
        } else {
            return Reducer::NoChange();
        }
        rt::local!(mshl, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mshl, shl);
        rt::local!(mshr, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mshr, shr);
        if (*Int32BinopMatcher::left(mshl)).base.base.node() != (*Int32BinopMatcher::left(mshr)).base.base.node() {
            return Reducer::NoChange();
        }
        if (*Int32BinopMatcher::right(mshl)).base.compiler_HasResolvedValue_const_a8ed3()
            && (*Int32BinopMatcher::right(mshr)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            // Case where y is a constant.
            if (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::right(mshl) as *const ValueMatcher<i32, 27>
            ))
            .wrapping_add(*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                Int32BinopMatcher::right(mshr) as *const ValueMatcher<i32, 27>,
            )) != 32
            {
                return Reducer::NoChange();
            }
            if Node::opcode(node) == IrOpcode::kWord32Xor
                && (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(mshl) as *const ValueMatcher<i32, 27>
                ) & 31)
                    == 0
            {
                return Reducer::NoChange();
            }
        } else {
            let sub: *mut Node;
            let y: *mut Node;
            if (*Int32BinopMatcher::right(mshl)).base.base.IsInt32Sub() {
                sub = (*Int32BinopMatcher::right(mshl)).base.base.node();
                y = (*Int32BinopMatcher::right(mshr)).base.base.node();
            } else if (*Int32BinopMatcher::right(mshr)).base.base.IsInt32Sub() {
                sub = (*Int32BinopMatcher::right(mshr)).base.base.node();
                y = (*Int32BinopMatcher::right(mshl)).base.base.node();
            } else {
                return Reducer::NoChange();
            }
            rt::local!(msub, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(msub, sub);
            if !IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(msub), &32)
                || (*Int32BinopMatcher::right(msub)).base.base.node() != y
            {
                return Reducer::NoChange();
            }
            if Node::opcode(node) == IrOpcode::kWord32Xor {
                // Can't guarantee y & 31 != 0.
                return Reducer::NoChange();
            }
        }
        Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mshl)).base.base.node());
        Node::ReplaceInput(node, 1, (*Int32BinopMatcher::right(mshr)).base.base.node());
        NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32Ror(Self::machine(this)));
        Reducer::Changed(node)
    }

    pub unsafe fn ReduceWordNOr_Word32Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x | 0  => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
            // x | -1 => -1
            return AdvancedReducer::Replace((*Int32BinopMatcher::right(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K | K  => K  (K stands for arbitrary constants)
            return Word32Adapter::ReplaceIntN(
                &raw mut a,
                *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                ) | *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                ),
            );
        }
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x | x => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
        // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            if Word32Adapter::IsWordNAnd_Int32Matcher(*Int32BinopMatcher::left(m)) {
                rt::local!(mand, Int32BinopMatcher);
                Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mand, (*Int32BinopMatcher::left(m)).base.base.node());
                if (*Int32BinopMatcher::right(mand)).base.compiler_HasResolvedValue_const_a8ed3() {
                    if (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                    ) | *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(mand) as *const ValueMatcher<i32, 27>,
                    )) == -1
                    {
                        Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(mand)).base.base.node());
                        return Reducer::Changed(node);
                    }
                }
            }
        }
        Word32Adapter::TryMatchWordNRor(&raw mut a, node)
    }

    pub unsafe fn ReduceWordNOr_Word64Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x | 0  => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &-1) {
            // x | -1 => -1
            return AdvancedReducer::Replace((*Int64BinopMatcher::right(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K | K  => K  (K stands for arbitrary constants)
            return Word64Adapter::ReplaceIntN(
                &raw mut a,
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                ) | *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                ),
            );
        }
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x | x => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
        // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) {
            if Word64Adapter::IsWordNAnd_Int64Matcher(Int64BinopMatcher::left(m)) {
                rt::local!(mand, Int64BinopMatcher);
                Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mand, (*Int64BinopMatcher::left(m)).base.base.node());
                if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                    Int64BinopMatcher::right(mand) as *const ValueMatcher<isize, 28>
                ) {
                    if (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                    ) | *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(Int64BinopMatcher::right(
                        mand,
                    )
                        as *const ValueMatcher<isize, 28>))
                        == -1
                    {
                        Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(mand)).base.base.node());
                        return Reducer::Changed(node);
                    }
                }
            }
        }
        Word64Adapter::TryMatchWordNRor(&raw mut a, node)
    }

    pub unsafe fn ReduceWord32Or(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceWordNOr_Word32Adapter(this, node)
    }

    pub unsafe fn ReduceWord64Or(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceWordNOr_Word64Adapter(this, node)
    }

    pub unsafe fn ReduceWordNXor_Word32Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word32Adapter::new(this);
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            // x ^ 0 => x
            return AdvancedReducer::Replace((*Int32BinopMatcher::left(m)).base.base.node());
        }
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K ^ K => K  (K stands for arbitrary constants)
            return Word32Adapter::ReplaceIntN(
                &raw mut a,
                *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                ) ^ *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                ),
            );
        }
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x ^ x => 0
            return AdvancedReducer::Replace(Word32Adapter::IntNConstant(&raw mut a, 0));
        }
        if Word32Adapter::IsWordNXor_Int32Matcher(*Int32BinopMatcher::left(m))
            && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1)
        {
            rt::local!(mleft, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(mleft, (*Int32BinopMatcher::left(m)).base.base.node());
            if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(mleft), &-1) {
                // (x ^ -1) ^ -1 => x
                return AdvancedReducer::Replace((*Int32BinopMatcher::left(mleft)).base.base.node());
            }
        }
        Word32Adapter::TryMatchWordNRor(&raw mut a, node)
    }

    pub unsafe fn ReduceWordNXor_Word64Adapter(this: *mut Self, node: *mut Node) -> Reduction {
        let mut a = Word64Adapter::new(this);
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0) {
            // x ^ 0 => x
            return AdvancedReducer::Replace((*Int64BinopMatcher::left(m)).base.base.node());
        }
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K ^ K => K  (K stands for arbitrary constants)
            return Word64Adapter::ReplaceIntN(
                &raw mut a,
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                ) ^ *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                ),
            );
        }
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x ^ x => 0
            return AdvancedReducer::Replace(Word64Adapter::IntNConstant(&raw mut a, 0));
        }
        if Word64Adapter::IsWordNXor_Int64Matcher(Int64BinopMatcher::left(m))
            && IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &-1)
        {
            rt::local!(mleft, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(mleft, (*Int64BinopMatcher::left(m)).base.base.node());
            if IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(mleft), &-1) {
                // (x ^ -1) ^ -1 => x
                return AdvancedReducer::Replace((*Int64BinopMatcher::left(mleft)).base.base.node());
            }
        }
        Word64Adapter::TryMatchWordNRor(&raw mut a, node)
    }

    pub unsafe fn ReduceWord32Xor(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if (*Int32BinopMatcher::right(m)).base.base.IsWord32Equal()
            && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::left(m), &1)
        {
            return AdvancedReducer::Replace(Self::Word32Equal(
                this,
                (*Int32BinopMatcher::right(m)).base.base.node(),
                Self::Int32Constant(this, 0),
            ));
        }
        Self::ReduceWordNXor_Word32Adapter(this, node)
    }

    pub unsafe fn ReduceWord64Xor(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceWordNXor_Word64Adapter(this, node)
    }

    pub unsafe fn ReduceWord32Equal(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if Int32BinopMatcher::compiler_IsFoldable_const_60931(m) {
            // K == K => K  (K stands for arbitrary constants)
            return Self::ReplaceBool(
                this,
                *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::left(m) as *const ValueMatcher<i32, 27>
                ) == *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                ),
            );
        }
        if (*Int32BinopMatcher::left(m)).base.base.IsInt32Sub()
            && IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0)
        {
            // x - y == 0 => x == y
            rt::local!(msub, Int32BinopMatcher);
            Int32BinopMatcher::compiler_ctor_Node_ptr_49410(msub, (*Int32BinopMatcher::left(m)).base.base.node());
            Node::ReplaceInput(node, 0, (*Int32BinopMatcher::left(msub)).base.base.node());
            Node::ReplaceInput(node, 1, (*Int32BinopMatcher::right(msub)).base.base.node());
            return Reducer::Changed(node);
        }
        // TODO(turbofan): fold HeapConstant, ExternalReference, pointer compares
        if Int32BinopMatcher::LeftEqualsRight(m) {
            // x == x => true
            return Self::ReplaceBool(this, true);
        }
        if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            let mut replacements = optional_pair_Node_ptr_u32::__Cr_new_9b70d();
            if (*Int32BinopMatcher::left(m)).base.base.IsTruncateInt64ToInt32() {
                optional_pair_Node_ptr_u32::__Cr_op_assign_T_ade19(
                    &raw mut replacements,
                    &mut Self::ReduceWordEqualForConstantRhs_Word64Adapter_u32_i32(
                        this,
                        NodeProperties::GetValueInput((*Int32BinopMatcher::left(m)).base.base.node(), 0),
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ) as u32,
                    ),
                );
            } else {
                optional_pair_Node_ptr_u32::__Cr_op_assign_T_ade19(
                    &raw mut replacements,
                    &mut Self::ReduceWordEqualForConstantRhs_Word32Adapter_u32_i32(
                        this,
                        (*Int32BinopMatcher::left(m)).base.base.node(),
                        *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                            Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                        ) as u32,
                    ),
                );
            }
            if optional_pair_Node_ptr_u32::__Cr_to_bool_const_f2ef7(&raw const replacements) {
                Node::ReplaceInput(
                    node,
                    0,
                    (*optional_pair_Node_ptr_u32::__Cr_op_arrow_27cff(&raw mut replacements)).first,
                );
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint32Constant(
                        this,
                        (*optional_pair_Node_ptr_u32::__Cr_op_arrow_27cff(&raw mut replacements)).second,
                    ),
                );
                return Reducer::Changed(node);
            }
            // Simplifying (x+k1)==k2 into x==k2-k1.
            if (*Int32BinopMatcher::left(m)).base.base.IsInt32Add()
                && (*Int32BinopMatcher::right(m)).base.base.IsInt32Constant()
            {
                rt::local!(m_add, Int32AddMatcher);
                Int32AddMatcher::compiler_ctor_Node_ptr_0f267(m_add, (*Int32BinopMatcher::left(m)).base.base.node());
                if (*Int32BinopMatcher::right(m_add as *const Int32BinopMatcher)).base.base.IsInt32Constant() {
                    let lte_right = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>,
                    );
                    let add_right = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        Int32BinopMatcher::right(m_add as *const Int32BinopMatcher) as *const ValueMatcher<i32, 27>,
                    );
                    // No need to consider overflow in this condition (==).
                    Node::ReplaceInput(
                        node,
                        0,
                        (*Int32BinopMatcher::left(m_add as *const Int32BinopMatcher)).base.base.node(),
                    );
                    Node::ReplaceInput(node, 1, Self::Int32Constant(this, lte_right.wrapping_sub(add_right)));
                    return Reducer::Changed(node);
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWord64Equal(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if Int64BinopMatcher::compiler_IsFoldable_const_8dc67::<isize, 28>(m) {
            // K == K => K  (K stands for arbitrary constants)
            return Self::ReplaceBool(
                this,
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::left(m) as *const ValueMatcher<isize, 28>
                ) == *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                ),
            );
        }
        if (*Int64BinopMatcher::left(m)).base.base.IsInt64Sub()
            && IntMatcher::<isize, 28>::Is_isize_ref(Int64BinopMatcher::right(m), &0)
        {
            // x - y == 0 => x == y
            rt::local!(msub, Int64BinopMatcher);
            Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(msub, (*Int64BinopMatcher::left(m)).base.base.node());
            Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(msub)).base.base.node());
            Node::ReplaceInput(node, 1, (*Int64BinopMatcher::right(msub)).base.base.node());
            return Reducer::Changed(node);
        }
        // TODO(turbofan): fold HeapConstant, ExternalReference, pointer compares
        if Int64BinopMatcher::LeftEqualsRight(m) {
            // x == x => true
            return Self::ReplaceBool(this, true);
        }
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
            Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
        ) {
            let mut replacements = Self::ReduceWordEqualForConstantRhs_Word64Adapter_usize_isize(
                this,
                (*Int64BinopMatcher::left(m)).base.base.node(),
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                ) as usize,
            );
            if optional_pair_Node_ptr_usize::__Cr_to_bool_const_f2ef7(&raw const replacements) {
                Node::ReplaceInput(
                    node,
                    0,
                    (*optional_pair_Node_ptr_usize::__Cr_op_arrow_27cff(&raw mut replacements)).first,
                );
                Node::ReplaceInput(
                    node,
                    1,
                    Self::Uint64Constant(
                        this,
                        (*optional_pair_Node_ptr_usize::__Cr_op_arrow_27cff(&raw mut replacements)).second,
                    ),
                );
                return Reducer::Changed(node);
            }
            // Simplifying (x+k1)==k2 into x==k2-k1.
            if (*Int64BinopMatcher::left(m)).base.base.IsInt64Add()
                && (*Int64BinopMatcher::right(m)).base.base.IsInt64Constant()
            {
                rt::local!(m_add, Int64AddMatcher);
                Int64AddMatcher::compiler_ctor_Node_ptr_095cf(m_add, (*Int64BinopMatcher::left(m)).base.base.node());
                if (*Int64BinopMatcher::right(m_add as *const Int64BinopMatcher)).base.base.IsInt64Constant() {
                    let lte_right = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                    );
                    let add_right = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        Int64BinopMatcher::right(m_add as *const Int64BinopMatcher) as *const ValueMatcher<isize, 28>,
                    );
                    // No need to consider overflow in this condition (==).
                    Node::ReplaceInput(
                        node,
                        0,
                        (*Int64BinopMatcher::left(m_add as *const Int64BinopMatcher)).base.base.node(),
                    );
                    Node::ReplaceInput(node, 1, Self::Int64Constant(this, lte_right.wrapping_sub(add_right)));
                    return Reducer::Changed(node);
                }
            }
            // If Int64Constant(c) can be casted from an Int32Constant:
            // -------------------------------------------------
            // Word64Equal(Int32ToInt64(a), Int64Constant(c))
            // ====>
            // Word32Equal(a,Int32Constant(c))
            // -------------------------------------------------
            if (*Int64BinopMatcher::left(m)).base.base.IsChangeInt32ToInt64() {
                let right_value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>,
                );
                // Int64Constant can be casted from an Int32Constant
                if right_value == right_value as i32 as isize {
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Word32Equal(Self::machine(this)));
                    Node::ReplaceInput(node, 0, (*Int64BinopMatcher::left(m)).base.base.InputAt(0));
                    Node::ReplaceInput(node, 1, Self::Int32Constant(this, right_value as i32));
                    return Reducer::Changed(node);
                } else {
                    // Always false, change node op to zero(false).
                    Node::TrimInputCount(node, 0);
                    NodeProperties::ChangeOp(node, CommonOperatorBuilder::Int32Constant(Self::common(this), 0));
                    return Reducer::Changed(node);
                }
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceFloat64InsertLowWord32(this: *mut Self, node: *mut Node) -> Reduction {
        let mlhs = Float64Matcher::new(Node::InputAt(node, 0));
        let mrhs = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc(Node::InputAt(node, 1));
        if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const mlhs.base)
            && mrhs.base.compiler_HasResolvedValue_const_a8ed3()
        {
            return Self::ReplaceFloat64(
                this,
                base_bit_cast_T_144_2b5b3::<usize, f64>(
                    &((base_bit_cast_T_144_2b5b3::<Float64, usize>(
                        ValueMatcher::<Float64, 31>::compiler_ResolvedValue_const_3004d(&raw const mlhs.base),
                    ) & 0xFFFFFFFF00000000)
                        | *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(&raw const mrhs.base) as usize),
                ),
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceFloat64InsertHighWord32(this: *mut Self, node: *mut Node) -> Reduction {
        let mlhs = Float64Matcher::new(Node::InputAt(node, 0));
        let mrhs = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc(Node::InputAt(node, 1));
        if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const mlhs.base)
            && mrhs.base.compiler_HasResolvedValue_const_a8ed3()
        {
            return Self::ReplaceFloat64(
                this,
                base_bit_cast_T_144_2b5b3::<usize, f64>(
                    &((base_bit_cast_T_144_2b5b3::<Float64, usize>(
                        ValueMatcher::<Float64, 31>::compiler_ResolvedValue_const_3004d(&raw const mlhs.base),
                    ) & 0xFFFFFFFF)
                        | ((*ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(&raw const mrhs.base)
                            as usize)
                            << 32)),
                ),
            );
        }
        Reducer::NoChange()
    }
}

pub unsafe fn IsFloat64RepresentableAsFloat32(m: *const Float64Matcher) -> bool {
    if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(m as *const ValueMatcher<Float64, 31>) {
        let v = Float64Matcher::ScalarValue(m);
        return DoubleToFloat32(v) as f64 == v;
    }
    false
}

impl MachineOperatorReducer {
    pub unsafe fn ReduceFloat64Compare(this: *mut Self, node: *mut Node) -> Reduction {
        rt::local!(m, BinopMatcher<Float64Matcher, 18>);
        BinopMatcher::<Float64Matcher, 18>::compiler_ctor_Node_ptr_074c4(m, node);
        if BinopMatcher::<Float64Matcher, 18>::compiler_IsFoldable_const_8dc67::<Float64, 31>(m) {
            match Node::opcode(node) {
                IrOpcode::kFloat64Equal => {
                    return Self::ReplaceBool(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m))
                            == Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                    );
                }
                IrOpcode::kFloat64LessThan => {
                    return Self::ReplaceBool(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m))
                            < Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                    );
                }
                IrOpcode::kFloat64LessThanOrEqual => {
                    return Self::ReplaceBool(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m))
                            <= Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else if ((*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.IsChangeFloat32ToFloat64()
            && (*BinopMatcher::<Float64Matcher, 18>::right(m)).base.base.IsChangeFloat32ToFloat64())
            || ((*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.IsChangeFloat32ToFloat64()
                && IsFloat64RepresentableAsFloat32(BinopMatcher::<Float64Matcher, 18>::right(m)))
            || (IsFloat64RepresentableAsFloat32(BinopMatcher::<Float64Matcher, 18>::left(m))
                && (*BinopMatcher::<Float64Matcher, 18>::right(m)).base.base.IsChangeFloat32ToFloat64())
        {
            // As all Float32 values have an exact representation in Float64, comparing
            // two Float64 values both converted from Float32 is equivalent to comparing
            // the original Float32s, so we can ignore the conversions. We can also
            // reduce comparisons of converted Float64 values against constants that
            // can be represented exactly as Float32.
            match Node::opcode(node) {
                IrOpcode::kFloat64Equal => {
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float32Equal(Self::machine(this)));
                }
                IrOpcode::kFloat64LessThan => {
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float32LessThan(Self::machine(this)));
                }
                IrOpcode::kFloat64LessThanOrEqual => {
                    NodeProperties::ChangeOp(node, MachineOperatorBuilder::Float32LessThanOrEqual(Self::machine(this)));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            Node::ReplaceInput(
                node,
                0,
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(
                    BinopMatcher::<Float64Matcher, 18>::left(m) as *const ValueMatcher<Float64, 31>,
                ) {
                    Self::Float32Constant(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::left(m)) as f32,
                    )
                } else {
                    (*BinopMatcher::<Float64Matcher, 18>::left(m)).base.base.InputAt(0)
                },
            );
            Node::ReplaceInput(
                node,
                1,
                if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(
                    BinopMatcher::<Float64Matcher, 18>::right(m) as *const ValueMatcher<Float64, 31>,
                ) {
                    Self::Float32Constant(
                        this,
                        Float64Matcher::ScalarValue(BinopMatcher::<Float64Matcher, 18>::right(m)) as f32,
                    )
                } else {
                    (*BinopMatcher::<Float64Matcher, 18>::right(m)).base.base.InputAt(0)
                },
            );
            return Reducer::Changed(node);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceFloat64RoundDown(this: *mut Self, node: *mut Node) -> Reduction {
        let m = Float64Matcher::new(Node::InputAt(node, 0));
        if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            return Self::ReplaceFloat64(this, rt::math::floor(Float64Matcher::ScalarValue(&raw const m)));
        }
        Reducer::NoChange()
    }
}

/// Returns true if |node| is a constant whose value is 0.
pub unsafe fn IsZero(node: *mut Node) -> bool {
    match Node::opcode(node) {
        IrOpcode::kInt32Constant => {
            let m = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54(node);
            return IntMatcher::<i32, 27>::Is(&raw const m, &0);
        }
        IrOpcode::kInt64Constant => {
            let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(node);
            return IntMatcher::<isize, 28>::Is_isize_ref(&raw const m, &0);
        }
        _ => {}
    }
    false
}

/// If |node| is of the form "x == 0", then return "x" (in order to remove the
/// "== 0" part).
pub unsafe fn TryGetInvertedCondition(cond: *mut Node) -> __Cr_optional_15d95<*mut Node> {
    if Node::opcode(cond) == IrOpcode::kWord32Equal {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, cond);
        if IsZero((*Int32BinopMatcher::right(m)).base.base.node()) {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(
                (*Int32BinopMatcher::left(m)).base.base.node(),
            );
        }
    }
    __Cr_optional_15d95::<*mut Node>::__Cr_new_nullopt_t_f4201(nullopt)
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
pub unsafe fn TrySimplifyCompareZero(mut cond: *mut Node) -> __Cr_optional_15d95<SimplifiedCondition> {
    let mut is_inverted = false;
    let mut changed = false;
    let mut new_cond = __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
    while (*{
        new_cond = TryGetInvertedCondition(cond);
        &raw mut new_cond
    })
    .base
    .base
    .base
    .base
    .base
    .__Cr_has_value_const_bef97()
    {
        cond = *__Cr_optional_15d95::<*mut Node>::__Cr_op_deref_67575(&raw mut new_cond);
        is_inverted = !is_inverted;
        changed = true;
    }
    if changed {
        __Cr_optional_15d95::<SimplifiedCondition>::__Cr_new_T_389_124fd(SimplifiedCondition {
            condition: cond,
            is_inverted,
        })
    } else {
        __Cr_optional_15d95::<SimplifiedCondition>::__Cr_new_0c043()
    }
}

/// Remove WordEqual after WordAnd if it aims to test a bit.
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
pub unsafe fn TrySimplifyCompareForTestBit(cond: *mut Node) -> *mut Node {
    if Node::opcode(cond) != IrOpcode::kWord32Equal {
        return std::ptr::null_mut::<Node>();
    }
    let word_equal_left = Node::InputAt(cond, 0);
    let word_equal_right = Node::InputAt(cond, 1);
    if Node::opcode(word_equal_left) != IrOpcode::kWord32And
        || Node::opcode(word_equal_right) != IrOpcode::kInt32Constant
    {
        return std::ptr::null_mut::<Node>();
    }
    let word_and_right = Node::InputAt(word_equal_left, 1);
    if Node::opcode(word_and_right) != IrOpcode::kInt32Constant {
        return std::ptr::null_mut::<Node>();
    }
    let a = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(word_and_right));
    let b = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(word_equal_right));
    if a != b || !IsPowerOfTwo_i32(a) {
        return std::ptr::null_mut::<Node>();
    }
    word_equal_left
}

impl MachineOperatorReducer {
    /// Helper for SimplifyBranch; swaps the if/else of a branch.
    pub unsafe fn SwapBranches(this: *mut Self, node: *mut Node) {
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            match Node::opcode(use_) {
                IrOpcode::kIfTrue => {
                    NodeProperties::ChangeOp(use_, CommonOperatorBuilder::IfFalse(Self::common(this)));
                }
                IrOpcode::kIfFalse => {
                    NodeProperties::ChangeOp(use_, CommonOperatorBuilder::IfTrue(Self::common(this)));
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        NodeProperties::ChangeOp(
            node,
            CommonOperatorBuilder::Branch(
                Self::common(this),
                NegateBranchHint(BranchHintOf(Node::op(node))),
                branch_semantics::kUnspecified,
            ),
        );
    }

    /// Tries to simplify "if(x == 0)" by removing the "== 0" and inverting
    /// branches.
    /// If |node| is a branch, removes all top-level 32-bit "== 0" from |node|.
    pub unsafe fn SimplifyBranch(this: *mut Self, node: *mut Node) -> Reduction {
        let cond = Node::InputAt(node, 0);
        let mut simplified = TrySimplifyCompareZero(cond);
        if __Cr_optional_15d95::<SimplifiedCondition>::__Cr_to_bool_const_7821f(&raw const simplified) {
            Node::ReplaceInput(
                node,
                0,
                (*__Cr_optional_15d95::<SimplifiedCondition>::__Cr_op_arrow_35013(&raw mut simplified)).condition,
            );
            if (*__Cr_optional_15d95::<SimplifiedCondition>::__Cr_op_arrow_35013(&raw mut simplified)).is_inverted {
                match Node::opcode(node) {
                    IrOpcode::kBranch => {
                        Self::SwapBranches(this, node);
                    }
                    IrOpcode::kTrapIf => {
                        let has_frame_state = Operator::ValueInputCount(Node::op(node)) > 1;
                        NodeProperties::ChangeOp(
                            node,
                            CommonOperatorBuilder::TrapUnless(
                                Self::common(this),
                                TrapIdOf(Node::op(node)),
                                has_frame_state,
                            ),
                        );
                    }
                    IrOpcode::kTrapUnless => {
                        let has_frame_state = Operator::ValueInputCount(Node::op(node)) > 1;
                        NodeProperties::ChangeOp(
                            node,
                            CommonOperatorBuilder::TrapIf(
                                Self::common(this),
                                TrapIdOf(Node::op(node)),
                                has_frame_state,
                            ),
                        );
                    }
                    IrOpcode::kDeoptimizeIf => {
                        let p = *DeoptimizeParametersOf(Node::op(node));
                        NodeProperties::ChangeOp(
                            node,
                            CommonOperatorBuilder::DeoptimizeUnless(
                                Self::common(this),
                                DeoptimizeParameters::reason(&raw const p),
                                DeoptimizeParameters::feedback(&raw const p),
                            ),
                        );
                    }
                    IrOpcode::kDeoptimizeUnless => {
                        let p = *DeoptimizeParametersOf(Node::op(node));
                        NodeProperties::ChangeOp(
                            node,
                            CommonOperatorBuilder::DeoptimizeIf(
                                Self::common(this),
                                DeoptimizeParameters::reason(&raw const p),
                                DeoptimizeParameters::feedback(&raw const p),
                            ),
                        );
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
            }
            return Reducer::Changed(node);
        } else {
            let new_cond = TrySimplifyCompareForTestBit(cond);
            if !new_cond.is_null() {
                Node::ReplaceInput(node, 0, new_cond);
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceConditional(this: *mut Self, node: *mut Node) -> Reduction {
        // This reducer only applies operator reductions to the branch condition.
        // Reductions involving control flow happen elsewhere. Non-zero inputs are
        // considered true in all conditional ops.
        let condition = NodeMatcher::new(NodeProperties::GetValueInput(node, 0));
        let mut reduction = Reducer::NoChange();
        if condition.IsTruncateInt64ToInt32() {
            let mut replacement = Self::ReduceConditionalN_Word64Adapter(this, condition.node());
            if replacement.__Cr_to_bool_const_b2e93() {
                NodeProperties::ReplaceValueInput(
                    node,
                    *__Cr_optional_15d95::<*mut Node>::__Cr_op_deref_67575(&raw mut replacement),
                    0,
                );
                reduction = Reducer::Changed(node);
            }
        } else {
            let mut replacement = Self::ReduceConditionalN_Word32Adapter(this, node);
            if replacement.__Cr_to_bool_const_b2e93() {
                NodeProperties::ReplaceValueInput(
                    node,
                    *__Cr_optional_15d95::<*mut Node>::__Cr_op_deref_67575(&raw mut replacement),
                    0,
                );
                reduction = Reducer::Changed(node);
            }
        }
        reduction.FollowedBy(Self::SimplifyBranch(this, node))
    }

    /// Helper for ReduceConditional. Does not perform the actual reduction; just
    /// returns a new Node that could be used as the input to the condition.
    pub unsafe fn ReduceConditionalN_Word32Adapter(this: *mut Self, node: *mut Node) -> __Cr_optional_15d95<*mut Node> {
        let condition = NodeMatcher::new(NodeProperties::GetValueInput(node, 0));
        // Branch conditions are 32-bit comparisons against zero, so they are the
        // opposite of a 32-bit `x == 0` node. To avoid repetition, we can reuse logic
        // for Word32Equal: if `x == 0` can reduce to `y == 0`, then branch(x) can
        // reduce to branch(y).
        let mut replacements = Self::ReduceWordEqualForConstantRhs_Word32Adapter_u32_i32(this, condition.node(), 0);
        if optional_pair_Node_ptr_u32::__Cr_to_bool_const_f2ef7(&raw const replacements)
            && (*optional_pair_Node_ptr_u32::__Cr_op_arrow_27cff(&raw mut replacements)).second == 0
        {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(
                (*optional_pair_Node_ptr_u32::__Cr_op_arrow_27cff(&raw mut replacements)).first,
            );
        }
        __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9()
    }

    pub unsafe fn ReduceConditionalN_Word64Adapter(this: *mut Self, node: *mut Node) -> __Cr_optional_15d95<*mut Node> {
        let condition = NodeMatcher::new(NodeProperties::GetValueInput(node, 0));
        // Branch conditions are 32-bit comparisons against zero, so they are the
        // opposite of a 32-bit `x == 0` node. To avoid repetition, we can reuse logic
        // for Word32Equal: if `x == 0` can reduce to `y == 0`, then branch(x) can
        // reduce to branch(y).
        let mut replacements = Self::ReduceWordEqualForConstantRhs_Word64Adapter_u32_i32(this, condition.node(), 0);
        if optional_pair_Node_ptr_u32::__Cr_to_bool_const_f2ef7(&raw const replacements)
            && (*optional_pair_Node_ptr_u32::__Cr_op_arrow_27cff(&raw mut replacements)).second == 0
        {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(
                (*optional_pair_Node_ptr_u32::__Cr_op_arrow_27cff(&raw mut replacements)).first,
            );
        }
        __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9()
    }

    /// Helper for finding a reduced equality condition. Does not perform the
    /// actual reduction; just returns a new pair that could be compared for the
    /// same outcome. uintN_t corresponds to the size of the Equal operator, and
    /// thus the size of rhs. While the size of the WordNAdaptor corresponds to the
    /// size of lhs, with the sizes being different for
    /// Word32Equal(TruncateInt64ToInt32(lhs), rhs).
    pub unsafe fn ReduceWordEqualForConstantRhs_Word32Adapter_u32_i32(
        this: *mut Self,
        lhs: *mut Node,
        rhs: u32,
    ) -> optional_pair_Node_ptr_u32 {
        if Word32Adapter::IsWordNAnd_NodeMatcher(NodeMatcher::new(lhs)) {
            rt::local!(mand, Uint32BinopMatcher);
            Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(mand, lhs);
            if (Word32Adapter::IsWordNShr::<u32>(*Uint32BinopMatcher::left(mand))
                || Word32Adapter::IsWordNSar::<u32>(*Uint32BinopMatcher::left(mand)))
                && (*Uint32BinopMatcher::right(mand)).base.compiler_HasResolvedValue_const_a8ed3()
            {
                rt::local!(mshift, Uint32BinopMatcher);
                Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(
                    mshift,
                    (*Uint32BinopMatcher::left(mand)).base.base.node(),
                );
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if (*Uint32BinopMatcher::right(mshift)).base.compiler_HasResolvedValue_const_a8ed3() {
                    let shift_bits = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(
                        Uint32BinopMatcher::right(mshift) as *const ValueMatcher<u32, 27>,
                    );
                    let mask = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(Uint32BinopMatcher::right(
                        mand,
                    )
                        as *const ValueMatcher<u32, 27>);
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= CountLeadingZeros_u32_32(mask)
                        && shift_bits <= CountLeadingZeros_u32_32(rhs)
                        && mask.wrapping_shl(shift_bits) <= u32::MAX
                    {
                        let mut new_input = (*Uint32BinopMatcher::left(mshift)).base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits);
                        let new_rhs = rhs.wrapping_shl(shift_bits);
                        if Word32Adapter::WORD_SIZE == 64 {
                            // We can truncate before performing the And.
                            new_input = Self::TruncateInt64ToInt32(this, new_input);
                            return optional_pair_Node_ptr_u32::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                                *mut Node,
                                u32,
                            >(
                                Self::Word32And(this, new_input, new_mask),
                                new_rhs,
                            ));
                        } else {
                            let mut a = Word32Adapter::new(this);
                            return optional_pair_Node_ptr_u32::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                                *mut Node,
                                u32,
                            >(
                                Word32Adapter::WordNAnd(
                                    &raw mut a,
                                    new_input,
                                    Word32Adapter::UintNConstant(&raw mut a, new_mask),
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
        if Word32Adapter::IsWordNSarShiftOutZeros(Node::op(lhs)) && Node::UseCount(lhs) == 1 {
            rt::local!(mshift, Uint32BinopMatcher);
            Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(mshift, lhs);
            if (*Uint32BinopMatcher::right(mshift)).base.compiler_HasResolvedValue_const_a8ed3() {
                let shift = *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(Uint32BinopMatcher::right(
                    mshift,
                )
                    as *const ValueMatcher<u32, 27>) as i32;
                if CanRevertLeftShiftWithRightShift_i32(rhs as i32, shift) {
                    return optional_pair_Node_ptr_u32::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                        *mut Node,
                        u32,
                    >(
                        (*Uint32BinopMatcher::left(mshift)).base.base.node(),
                        rhs.wrapping_shl(shift as u32),
                    ));
                }
            }
        }
        optional_pair_Node_ptr_u32::__Cr_new_9b70d()
    }

    pub unsafe fn ReduceWordEqualForConstantRhs_Word64Adapter_u32_i32(
        this: *mut Self,
        lhs: *mut Node,
        rhs: u32,
    ) -> optional_pair_Node_ptr_u32 {
        if Word64Adapter::IsWordNAnd_NodeMatcher(NodeMatcher::new(lhs)) {
            rt::local!(mand, Uint64BinopMatcher);
            Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(mand, lhs);
            if (Word64Adapter::IsWordNShr::<usize>(Uint64BinopMatcher::left(mand))
                || Word64Adapter::IsWordNSar::<usize>(Uint64BinopMatcher::left(mand)))
                && ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                    Uint64BinopMatcher::right(mand) as *const ValueMatcher<usize, 28>
                )
            {
                rt::local!(mshift, Uint64BinopMatcher);
                Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(
                    mshift,
                    (*Uint64BinopMatcher::left(mand)).base.base.node(),
                );
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                    Uint64BinopMatcher::right(mshift) as *const ValueMatcher<usize, 28>
                ) {
                    let shift_bits = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(mshift) as *const ValueMatcher<usize, 28>,
                    );
                    let mask = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(mand) as *const ValueMatcher<usize, 28>,
                    );
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= CountLeadingZeros_usize_64(mask) as usize
                        && shift_bits <= CountLeadingZeros_u32_32(rhs) as usize
                        && mask.wrapping_shl(shift_bits as u32) <= u32::MAX as usize
                    {
                        let mut new_input = (*Uint64BinopMatcher::left(mshift)).base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits as u32) as u32;
                        let new_rhs = rhs.wrapping_shl(shift_bits as u32);
                        if Word64Adapter::WORD_SIZE == 64 {
                            // We can truncate before performing the And.
                            new_input = Self::TruncateInt64ToInt32(this, new_input);
                            return optional_pair_Node_ptr_u32::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                                *mut Node,
                                u32,
                            >(
                                Self::Word32And(this, new_input, new_mask),
                                new_rhs,
                            ));
                        } else {
                            let mut a = Word64Adapter::new(this);
                            return optional_pair_Node_ptr_u32::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                                *mut Node,
                                u32,
                            >(
                                Word64Adapter::WordNAnd(
                                    &raw mut a,
                                    new_input,
                                    Word64Adapter::UintNConstant(&raw mut a, new_mask as usize),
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
        optional_pair_Node_ptr_u32::__Cr_new_9b70d()
    }

    pub unsafe fn ReduceWordEqualForConstantRhs_Word64Adapter_usize_isize(
        this: *mut Self,
        lhs: *mut Node,
        rhs: usize,
    ) -> optional_pair_Node_ptr_usize {
        if Word64Adapter::IsWordNAnd_NodeMatcher(NodeMatcher::new(lhs)) {
            rt::local!(mand, Uint64BinopMatcher);
            Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(mand, lhs);
            if (Word64Adapter::IsWordNShr::<usize>(Uint64BinopMatcher::left(mand))
                || Word64Adapter::IsWordNSar::<usize>(Uint64BinopMatcher::left(mand)))
                && ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                    Uint64BinopMatcher::right(mand) as *const ValueMatcher<usize, 28>
                )
            {
                rt::local!(mshift, Uint64BinopMatcher);
                Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(
                    mshift,
                    (*Uint64BinopMatcher::left(mand)).base.base.node(),
                );
                // ((x >> K1) & K2) == K3 => (x & (K2 << K1)) == (K3 << K1)
                if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                    Uint64BinopMatcher::right(mshift) as *const ValueMatcher<usize, 28>
                ) {
                    let shift_bits = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(mshift) as *const ValueMatcher<usize, 28>,
                    );
                    let mask = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(
                        Uint64BinopMatcher::right(mand) as *const ValueMatcher<usize, 28>,
                    );
                    // Make sure that we won't shift data off the end, and that all of the
                    // data ends up in the lower 32 bits for 64-bit mode.
                    if shift_bits <= CountLeadingZeros_usize_64(mask) as usize
                        && shift_bits <= CountLeadingZeros_usize_64(rhs) as usize
                    {
                        let new_input = (*Uint64BinopMatcher::left(mshift)).base.base.node();
                        let new_mask = mask.wrapping_shl(shift_bits as u32);
                        let new_rhs = rhs.wrapping_shl(shift_bits as u32);
                        let mut a = Word64Adapter::new(this);
                        return optional_pair_Node_ptr_usize::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                            *mut Node,
                            usize,
                        >(
                            Word64Adapter::WordNAnd(
                                &raw mut a,
                                new_input,
                                Word64Adapter::UintNConstant(&raw mut a, new_mask),
                            ),
                            new_rhs,
                        ));
                    }
                }
            }
        }
        // Replaces (x >> n) == k with x == k << n, with "k << n" being computed
        // here at compile time.
        if Word64Adapter::IsWordNSarShiftOutZeros(Node::op(lhs)) && Node::UseCount(lhs) == 1 {
            rt::local!(mshift, Uint64BinopMatcher);
            Uint64BinopMatcher::compiler_ctor_Node_ptr_5a392(mshift, lhs);
            if ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(
                Uint64BinopMatcher::right(mshift) as *const ValueMatcher<usize, 28>
            ) {
                let shift = *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(Uint64BinopMatcher::right(
                    mshift,
                )
                    as *const ValueMatcher<usize, 28>) as isize;
                if CanRevertLeftShiftWithRightShift_isize(rhs as isize, shift) {
                    return optional_pair_Node_ptr_usize::__Cr_new_T_389_979e9(__Cr_make_pair_T_T_525_9be21::<
                        *mut Node,
                        usize,
                    >(
                        (*Uint64BinopMatcher::left(mshift)).base.base.node(),
                        rhs.wrapping_shl(shift as u32),
                    ));
                }
            }
        }
        optional_pair_Node_ptr_usize::__Cr_new_9b70d()
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder { MachineGraph::common(Self::mcgraph(this)) }

    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::mcgraph(this))
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { MachineGraph::graph(Self::mcgraph(this)) }
}

/// Performs constant folding and strength reduction on nodes that have
/// machine operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorReducer {
    pub base: AdvancedReducer,
    pub mcgraph_: *mut MachineGraph,
    pub signalling_nan_propagation_: MachineOperatorReducer_SignallingNanPropagation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOperatorReducer_vtable {
    pub destroy: unsafe fn(*mut MachineOperatorReducer),
    pub delete: unsafe fn(*mut MachineOperatorReducer),
    pub reducer_name: unsafe fn(*const MachineOperatorReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut MachineOperatorReducer),
    pub Reduce: unsafe fn(*mut MachineOperatorReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for MachineOperatorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut MachineOperatorReducer) { MachineOperatorReducer::dtor(this) }
}

pub static MachineOperatorReducer_VTABLE: rt::Const<(rt::VTable<MachineOperatorReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MachineOperatorReducer_vtable {
            destroy: MachineOperatorReducer::dtor,
            delete: |p0| unsafe {
                MachineOperatorReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: MachineOperatorReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: MachineOperatorReducer::Reduce,
        },
    },));

pub type MachineOperatorReducer_SignallingNanPropagation = u32;
impl MachineOperatorReducer {
    pub const kSilenceSignallingNan: MachineOperatorReducer_SignallingNanPropagation = 0;
    pub const kPropagateSignallingNan: MachineOperatorReducer_SignallingNanPropagation = 1;

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"MachineOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn Uint32Constant(this: *mut Self, value: u32) -> *mut Node {
        Self::Int32Constant(this, base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const value))
    }

    #[inline]
    pub unsafe fn Uint64Constant(this: *mut Self, value: usize) -> *mut Node {
        Self::Int64Constant(this, base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const value))
    }

    #[inline]
    pub unsafe fn Word32And(this: *mut Self, lhs: *mut Node, rhs: u32) -> *mut Node {
        Self::Word32And_Node_ptr(this, lhs, Self::Uint32Constant(this, rhs))
    }

    #[inline]
    pub unsafe fn Word64And(this: *mut Self, lhs: *mut Node, rhs: usize) -> *mut Node {
        Self::Word64And_Node_ptr(this, lhs, Self::Uint64Constant(this, rhs))
    }

    #[inline]
    pub unsafe fn ReplaceBool(this: *mut Self, value: bool) -> Reduction {
        Self::ReplaceInt32(this, if value { 1 } else { 0 })
    }

    #[inline]
    pub unsafe fn ReplaceFloat32(this: *mut Self, value: f32) -> Reduction {
        AdvancedReducer::Replace(Self::Float32Constant(this, value))
    }

    #[inline]
    pub unsafe fn ReplaceFloat64(this: *mut Self, value: f64) -> Reduction {
        AdvancedReducer::Replace(Self::Float64Constant(this, value))
    }

    #[inline]
    pub unsafe fn ReplaceInt32(this: *mut Self, value: i32) -> Reduction {
        AdvancedReducer::Replace(Self::Int32Constant(this, value))
    }

    #[inline]
    pub unsafe fn ReplaceUint32(this: *mut Self, value: u32) -> Reduction {
        AdvancedReducer::Replace(Self::Uint32Constant(this, value))
    }

    #[inline]
    pub unsafe fn ReplaceInt64(this: *mut Self, value: isize) -> Reduction {
        AdvancedReducer::Replace(Self::Int64Constant(this, value))
    }

    #[inline]
    pub unsafe fn ReplaceUint64(this: *mut Self, value: usize) -> Reduction {
        AdvancedReducer::Replace(Self::Uint64Constant(this, value))
    }

    #[inline]
    pub unsafe fn mcgraph(this: *const Self) -> *mut MachineGraph { (*this).mcgraph_ }
}
