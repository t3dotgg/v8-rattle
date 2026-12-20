// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/loop-unrolling-reducer.cc, src/compiler/turboshaft/loop-unrolling-reducer.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node_e6c1};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_8d36b, pair};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator, unordered_map_const_Block_ptr_640b,
    unordered_map_const_Block_ptr_edf5,
};
use crate::src::base::bits::{
    SignedAddOverflow32, SignedAddOverflow64, SignedMulOverflow32, SignedMulOverflow64, SignedSubOverflow32,
    SignedSubOverflow64,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_65d3, base_kInlineSize_d7631};
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_0a00, Assembler_GraphVisitor_5b86, EmitProjectionReducer,
    GraphEmitter_944f, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::GraphVisitor;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::{Any, None_, OpIndex, V, V_AnyOrNone, Word};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer_9dc1;
use crate::src::compiler::turboshaft::loop_finder::{LoopFinder, LoopFinder_LoopInfo};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::{OperationMatcher, OptionMatch, ValueMatch_Word_0};
use crate::src::compiler::turboshaft::operations::{
    BranchOp, ComparisonOp, ComparisonOp_Kind, GotoOp, JSStackCheckOp, Operation, OperationT, OverflowCheckedBinopOp,
    OverflowCheckedBinopOp_Kind, PhiOp, ProjectionOp, WasmStackCheckOp, WordBinopOp_Kind, comparison_op_kind,
    js_stack_check_op_kind, overflow_checked_binop_op_kind, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{WordRepresentation, op_eq_MaybeRegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp, turboshaft_any_of_0a92f,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{ValueNumberingReducer_6f0a, ValueNumberingReducer_dc90};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::copies::lib::__utility::pair::get_1_const_PhiOp_ptr_const_OpIndex;
use crate::src::copies::lib::tuple::__tuple_impl_5431;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32, ZoneSet_const_Block_ptr_BlockCmp,
    ZoneUnorderedMap_const_Block_ptr_IterationCount,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_1128;

impl LoopUnrollingAnalyzer {
    pub unsafe fn DetectUnrollableLoops(this: *mut Self) {
        let range_1 = LoopFinder::LoopHeaders(&raw const (*this).loop_finder_);
        let mut begin_1 =
            unordered_map_const_Block_ptr_640b::begin_const(range_1 as *const unordered_map_const_Block_ptr_640b);
        let end_1 = unordered_map_const_Block_ptr_640b::end_const(range_1 as *const unordered_map_const_Block_ptr_640b);
        while !__Cr_op_eq_T_T_7a4cb::<*const Block, LoopFinder_LoopInfo>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let start = __Cr_get_T_604_b0417::<*const Block, LoopFinder_LoopInfo>(parts);
            let info = __Cr_get_T_604_94f2d::<*const Block, LoopFinder_LoopInfo>(parts);
            let mut iter_count = Self::GetLoopIterationCount(this, info);
            unordered_map_const_Block_ptr_edf5::__Cr_insert_T_cf27f(
                &raw mut (*this).loop_iteration_count_.base,
                &mut pair::<*const Block, IterationCount>::__Cr_new_T_T_155_a811d(*start, iter_count),
            );
            if Self::ShouldFullyUnrollLoop(this, *start) || Self::ShouldPartiallyUnrollLoop(this, *start) {
                (*this).can_unroll_at_least_one_loop_ = true;
            }
            if IterationCount::IsSmallerThan(&raw mut iter_count, Self::kMaxIterForStackCheckRemoval) {
                raw_hash_set_1128::insert(
                    &raw mut (*(*this).stack_checks_to_remove_).base.base,
                    &mut Block::index(*start).id(),
                );
            }
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e6c1>>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn GetLoopIterationCount(this: *const Self, info: *const LoopFinder_LoopInfo) -> IterationCount {
        let start = (*info).start;
        // Checking that the condition for the loop can be computed statically, and
        // that the loop contains no more than kMaxLoopIterationsForFullUnrolling
        // iterations.
        let branch =
            Operation::turboshaft_TryCast_1029_2b969::<BranchOp, { OperationT::<BranchOp>::turboshaft_opcode_5cf51 }>(
                Block::turboshaft_LastOperation_Graph_ref_const_70277(start, (*this).input_graph_),
            ) as *const BranchOp;
        if branch.is_null() {
            // This looks like an infinite loop, or like something weird is used to
            // decide whether to loop or not.
            return IterationCount::new();
        }
        // Checking that one of the successor of the loop header is indeed not in the
        // loop (otherwise, the Branch that ends the loop header is not the Branch
        // that decides to exit the loop).
        let if_true_header = LoopFinder::GetLoopHeader(&raw const (*this).loop_finder_, (*branch).if_true);
        let if_false_header = LoopFinder::GetLoopHeader(&raw const (*this).loop_finder_, (*branch).if_false);
        if if_true_header == if_false_header {
            return IterationCount::new();
        }
        // If {if_true} is in the loop, then we're looping if the condition is true,
        // but if {if_false} is in the loop, then we're looping if the condition is
        // false.
        let loop_if_cond_is = if_true_header == start;
        StaticCanonicalForLoopMatcher::GetIterCountIfStaticCanonicalForLoop(
            &raw const (*this).canonical_loop_matcher_,
            start,
            BranchOp::condition(branch).base,
            loop_if_cond_is,
        )
    }
}

impl StaticCanonicalForLoopMatcher {
    /// Tries to match `phi cmp cst` (or `cst cmp phi`).
    pub unsafe fn MatchPhiCompareCst(
        this: *const Self,
        cond_idx: OpIndex,
        cmp_op: *mut StaticCanonicalForLoopMatcher_CmpOp,
        phi: *mut OpIndex,
        cst: *mut usize,
    ) -> bool {
        let cond = (*(*this).matcher_).Get(V_AnyOrNone::new_OpIndex(cond_idx));
        let cmp = Operation::turboshaft_TryCast_const_1024_c504d::<
            ComparisonOp,
            { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
        >(cond);
        if !cmp.is_null() {
            *cmp_op = Self::ComparisonKindToCmpOp((*cmp).kind);
        } else {
            return false;
        }
        let left = Operation::input(cond, 0);
        let right = Operation::input(cond, 1);
        if (*(*this).matcher_)
            .MatchPhi(V::<Any>::new_OpIndex(left), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(2))
        {
            if (*(*this).matcher_).MatchUnsignedIntegralConstant(V::<Any>::new_OpIndex(right), cst) {
                *phi = left;
                return true;
            }
        } else if (*(*this).matcher_)
            .MatchPhi(V::<Any>::new_OpIndex(right), __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(2))
        {
            if (*(*this).matcher_).MatchUnsignedIntegralConstant(V::<Any>::new_OpIndex(left), cst) {
                *cmp_op = Self::InvertComparisonOp(*cmp_op);
                *phi = right;
                return true;
            }
        }
        false
    }

    pub unsafe fn MatchCheckedOverflowBinop(
        this: *const Self,
        idx: OpIndex,
        left: *mut V<Word>,
        right: *mut V<Word>,
        binop_op: *mut StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: *mut WordRepresentation,
    ) -> bool {
        let proj = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ProjectionOp, { OperationT::<ProjectionOp>::turboshaft_opcode_f33da }>(V_AnyOrNone::new_OpIndex(idx));
        if !proj.is_null() {
            if (*proj).index as i32 != OverflowCheckedBinopOp::kValueIndex {
                return false;
            }
            let binop = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 }>(V_AnyOrNone::new_T::<Any>(ProjectionOp::input(proj)));
            if !binop.is_null() {
                *left = OverflowCheckedBinopOp::left(binop);
                *right = OverflowCheckedBinopOp::right(binop);
                *binop_op = Self::BinopFromOverflowCheckedBinopKind((*binop).kind);
                *binop_rep = (*binop).rep;
                return true;
            }
        }
        false
    }

    pub unsafe fn MatchWordBinop(
        this: *const Self,
        idx: OpIndex,
        left: *mut V<Word>,
        right: *mut V<Word>,
        binop_op: *mut StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: *mut WordRepresentation,
    ) -> bool {
        let mut kind: WordBinopOp_Kind = 0;
        if OperationMatcher::MatchWordBinop_Word(
            (*this).matcher_,
            V::<Any>::new_OpIndex(idx),
            ValueMatch_Word_0::new(left),
            ValueMatch_Word_0::new(right),
            OptionMatch::<u8>::detail_new_T_a1719(&raw mut kind),
            OptionMatch::<WordRepresentation>::detail_new_T_a1719(binop_rep),
        ) && Self::BinopKindIsSupported(kind)
        {
            *binop_op = Self::BinopFromWordBinopKind(kind);
            return true;
        }
        false
    }

    pub unsafe fn GetIterCountIfStaticCanonicalForLoop(
        this: *const Self,
        header: *const Block,
        cond_idx: OpIndex,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        let mut cmp_op: StaticCanonicalForLoopMatcher_CmpOp = 0;
        let mut phi_idx = OpIndex::new();
        let mut cmp_cst: usize = 0;
        if !Self::MatchPhiCompareCst(this, cond_idx, &raw mut cmp_op, &raw mut phi_idx, &raw mut cmp_cst) {
            return IterationCount::new();
        }
        if !Block::Contains(header, phi_idx) {
            // The termination condition for this loop is based on a Phi that is defined
            // in another loop.
            return IterationCount::new();
        }
        let phi = (*(*this).matcher_).Cast::<PhiOp>(V_AnyOrNone::new_OpIndex(phi_idx));
        // We have: phi(..., ...) cmp_op cmp_cst
        // eg, for (i = ...; i < 42; ...)
        let mut phi_cst: usize = 0;
        if (*(*this).matcher_).MatchUnsignedIntegralConstant(PhiOp::forward_edge(phi), &raw mut phi_cst) {
            // We have: phi(phi_cst, ...) cmp_op cmp_cst
            // eg, for (i = 0; i < 42; ...)
            let mut left = V::<Word>::new();
            let mut right = V::<Word>::new();
            let mut binop_op: StaticCanonicalForLoopMatcher_BinOp = 0;
            let mut binop_rep = WordRepresentation::new();
            if Self::MatchWordBinop(
                this,
                PhiOp::back_edge(phi).base,
                &raw mut left,
                &raw mut right,
                &raw mut binop_op,
                &raw mut binop_rep,
            ) || Self::MatchCheckedOverflowBinop(
                this,
                PhiOp::back_edge(phi).base,
                &raw mut left,
                &raw mut right,
                &raw mut binop_op,
                &raw mut binop_rep,
            ) {
                // We have: phi(phi_cst, ... binop_op ...) cmp_op cmp_cst
                // eg, for (i = 0; i < 42; i = ... + ...)
                if left.base.op_eq(phi_idx) {
                    // We have: phi(phi_cst, phi binop_op ...) cmp_op cmp_cst
                    // eg, for (i = 0; i < 42; i = i + ...)
                    let mut binop_cst: usize = 0;
                    if (*(*this).matcher_)
                        .MatchUnsignedIntegralConstant(V::<Any>::new_T::<Word>(right), &raw mut binop_cst)
                    {
                        // We have: phi(phi_cst, phi binop_op binop_cst) cmp_op cmp_cst
                        // eg, for (i = 0; i < 42; i = i + 2)
                        return Self::CountIterations(
                            this,
                            cmp_cst,
                            cmp_op,
                            phi_cst,
                            binop_cst,
                            binop_op,
                            binop_rep,
                            loop_if_cond_is,
                        );
                    }
                } else if right.base.op_eq(phi_idx) {
                    // We have: phi(phi_cst, ... binop_op phi) cmp_op cmp_cst
                    // eg, for (i = 0; i < 42; i = ... + i)

                    // We need the binop to be commutative, because CountIterations will
                    // simulate i = i op cst.
                    if Self::BinopIsCommutative(binop_op) {
                        let mut binop_cst: usize = 0;
                        if (*(*this).matcher_)
                            .MatchUnsignedIntegralConstant(V::<Any>::new_T::<Word>(left), &raw mut binop_cst)
                        {
                            // We have: phi(phi_cst, binop_cst binop_op phi) cmp_op cmp_cst
                            // eg, for (i = 0; i < 42; i = 2 + i)
                            return Self::CountIterations(
                                this,
                                cmp_cst,
                                cmp_op,
                                phi_cst,
                                binop_cst,
                                binop_op,
                                binop_rep,
                                loop_if_cond_is,
                            );
                        }
                    }
                }
            }
        }
        // The condition is not an operation that we support.
        IterationCount::new()
    }

    #[inline]
    pub unsafe fn BinopKindIsSupported(binop_kind: WordBinopOp_Kind) -> bool {
        match binop_kind {
            // This list needs to be kept in sync with the `Next` function that follows.
            word_binop_op_kind::kAdd
            | word_binop_op_kind::kMul
            | word_binop_op_kind::kSub
            | word_binop_op_kind::kBitwiseAnd
            | word_binop_op_kind::kBitwiseOr
            | word_binop_op_kind::kBitwiseXor => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn BinopIsCommutative(op: StaticCanonicalForLoopMatcher_BinOp) -> bool {
        match op {
            static_canonical_for_loop_matcher_bin_op::kAdd
            | static_canonical_for_loop_matcher_bin_op::kMul
            | static_canonical_for_loop_matcher_bin_op::kBitwiseAnd
            | static_canonical_for_loop_matcher_bin_op::kBitwiseOr
            | static_canonical_for_loop_matcher_bin_op::kBitwiseXor
            | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd
            | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul => return true,
            static_canonical_for_loop_matcher_bin_op::kSub
            | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn BinopFromWordBinopKind(kind: WordBinopOp_Kind) -> StaticCanonicalForLoopMatcher_BinOp {
        match kind {
            word_binop_op_kind::kAdd => static_canonical_for_loop_matcher_bin_op::kAdd,
            word_binop_op_kind::kMul => static_canonical_for_loop_matcher_bin_op::kMul,
            word_binop_op_kind::kSub => static_canonical_for_loop_matcher_bin_op::kSub,
            word_binop_op_kind::kBitwiseAnd => static_canonical_for_loop_matcher_bin_op::kBitwiseAnd,
            word_binop_op_kind::kBitwiseOr => static_canonical_for_loop_matcher_bin_op::kBitwiseOr,
            word_binop_op_kind::kBitwiseXor => static_canonical_for_loop_matcher_bin_op::kBitwiseXor,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn BinopFromOverflowCheckedBinopKind(
        kind: OverflowCheckedBinopOp_Kind,
    ) -> StaticCanonicalForLoopMatcher_BinOp {
        match kind {
            overflow_checked_binop_op_kind::kSignedAdd => {
                return static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd;
            }
            overflow_checked_binop_op_kind::kSignedMul => {
                return static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul;
            }
            overflow_checked_binop_op_kind::kSignedSub => {
                return static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn op_shl_IterationCount_ref(os: *mut ostream, count: *const IterationCount) -> *mut ostream {
    if (*count).IsExact() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"Exact[".as_ptr()), (*count).exact_count()),
            c"]".as_ptr(),
        )
    } else if (*count).IsApprox() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"Approx[".as_ptr()), (*count).approx_count()),
            c"]".as_ptr(),
        )
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"Unknown".as_ptr())
    }
}

pub unsafe fn op_shl_CmpOp_ref(os: *mut ostream, cmp: *const StaticCanonicalForLoopMatcher_CmpOp) -> *mut ostream {
    match *cmp {
        static_canonical_for_loop_matcher_cmp_op::kEqual => return op_shl_char_traits_i8_i8_ptr(os, c"==".as_ptr()),
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThan => {
            return op_shl_char_traits_i8_i8_ptr(os, c"<ˢ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual => {
            return op_shl_char_traits_i8_i8_ptr(os, c"<=ˢ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan => {
            return op_shl_char_traits_i8_i8_ptr(os, c"<ᵘ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual => {
            return op_shl_char_traits_i8_i8_ptr(os, c"<=ᵘ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan => {
            return op_shl_char_traits_i8_i8_ptr(os, c">ˢ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual => {
            return op_shl_char_traits_i8_i8_ptr(os, c">=ˢ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan => {
            return op_shl_char_traits_i8_i8_ptr(os, c">ᵘ".as_ptr());
        }
        static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => {
            return op_shl_char_traits_i8_i8_ptr(os, c">=ᵘ".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl(os: *mut ostream, binop: *const StaticCanonicalForLoopMatcher_BinOp) -> *mut ostream {
    match *binop {
        static_canonical_for_loop_matcher_bin_op::kAdd => return op_shl_char_traits_i8_i8_ptr(os, c"+".as_ptr()),
        static_canonical_for_loop_matcher_bin_op::kMul => return op_shl_char_traits_i8_i8_ptr(os, c"*".as_ptr()),
        static_canonical_for_loop_matcher_bin_op::kSub => return op_shl_char_traits_i8_i8_ptr(os, c"-".as_ptr()),
        static_canonical_for_loop_matcher_bin_op::kBitwiseAnd => {
            return op_shl_char_traits_i8_i8_ptr(os, c"&".as_ptr());
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseOr => return op_shl_char_traits_i8_i8_ptr(os, c"|".as_ptr()),
        static_canonical_for_loop_matcher_bin_op::kBitwiseXor => {
            return op_shl_char_traits_i8_i8_ptr(os, c"^".as_ptr());
        }
        static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd => {
            return op_shl_char_traits_i8_i8_ptr(os, c"+ᵒ".as_ptr());
        }
        static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul => {
            return op_shl_char_traits_i8_i8_ptr(os, c"*ᵒ".as_ptr());
        }
        static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub => {
            return op_shl_char_traits_i8_i8_ptr(os, c"-ᵒ".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Next_i32(
    val: i32,
    incr: i32,
    binop_op: StaticCanonicalForLoopMatcher_BinOp,
    binop_rep: WordRepresentation,
) -> __Cr_optional_15d95<i32> {
    match binop_op {
        static_canonical_for_loop_matcher_bin_op::kBitwiseAnd => {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(val & incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseOr => {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(val | incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseXor => {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(val ^ incr);
        }
        static_canonical_for_loop_matcher_bin_op::kAdd
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedAddOverflow32(val, incr, &raw mut res) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res);
            } else {
                let mut res: isize = 0;
                if SignedAddOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res as i32);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kMul
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedMulOverflow32(val, incr, &raw mut res) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res);
            } else {
                let mut res: isize = 0;
                if SignedMulOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res as i32);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kSub
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedSubOverflow32(val, incr, &raw mut res) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res);
            } else {
                let mut res: isize = 0;
                if SignedSubOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt);
                }
                return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(res as i32);
            }
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Next_isize(
    val: isize,
    incr: isize,
    binop_op: StaticCanonicalForLoopMatcher_BinOp,
    binop_rep: WordRepresentation,
) -> __Cr_optional_15d95<isize> {
    match binop_op {
        static_canonical_for_loop_matcher_bin_op::kBitwiseAnd => {
            return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(val & incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseOr => {
            return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(val | incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseXor => {
            return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(val ^ incr);
        }
        static_canonical_for_loop_matcher_bin_op::kAdd
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedAddOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
                }
                return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(res as isize);
            } else {
                let mut res: isize = 0;
                if SignedAddOverflow64(val, incr, &raw mut res) {
                    return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
                }
                return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(res);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kMul
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedMulOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
                }
                return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(res as isize);
            } else {
                let mut res: isize = 0;
                if SignedMulOverflow64(val, incr, &raw mut res) {
                    return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
                }
                return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(res);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kSub
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedSubOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
                }
                return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(res as isize);
            } else {
                let mut res: isize = 0;
                if SignedSubOverflow64(val, incr, &raw mut res) {
                    return __Cr_optional_15d95::<isize>::__Cr_new_nullopt_t_8a05a(nullopt);
                }
                return __Cr_optional_15d95::<isize>::__Cr_new_T_389_124fd(res);
            }
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Next_u32(
    val: u32,
    incr: u32,
    binop_op: StaticCanonicalForLoopMatcher_BinOp,
    binop_rep: WordRepresentation,
) -> __Cr_optional_15d95<u32> {
    match binop_op {
        static_canonical_for_loop_matcher_bin_op::kBitwiseAnd => {
            return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(val & incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseOr => {
            return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(val | incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseXor => {
            return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(val ^ incr);
        }
        static_canonical_for_loop_matcher_bin_op::kAdd
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedAddOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
                }
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(res as u32);
            } else {
                let mut res: isize = 0;
                if SignedAddOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
                }
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(res as u32);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kMul
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedMulOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
                }
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(res as u32);
            } else {
                let mut res: isize = 0;
                if SignedMulOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
                }
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(res as u32);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kSub
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedSubOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
                }
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(res as u32);
            } else {
                let mut res: isize = 0;
                if SignedSubOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
                }
                return __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(res as u32);
            }
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Next_usize(
    val: usize,
    incr: usize,
    binop_op: StaticCanonicalForLoopMatcher_BinOp,
    binop_rep: WordRepresentation,
) -> __Cr_optional_15d95<usize> {
    match binop_op {
        static_canonical_for_loop_matcher_bin_op::kBitwiseAnd => {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(val & incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseOr => {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(val | incr);
        }
        static_canonical_for_loop_matcher_bin_op::kBitwiseXor => {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(val ^ incr);
        }
        static_canonical_for_loop_matcher_bin_op::kAdd
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedAdd => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedAddOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                }
                return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(res as usize);
            } else {
                let mut res: isize = 0;
                if SignedAddOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                }
                return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(res as usize);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kMul
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedMul => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedMulOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                }
                return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(res as usize);
            } else {
                let mut res: isize = 0;
                if SignedMulOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                }
                return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(res as usize);
            }
        }
        static_canonical_for_loop_matcher_bin_op::kSub
        | static_canonical_for_loop_matcher_bin_op::kOverflowCheckedSub => {
            if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                let mut res: i32 = 0;
                if SignedSubOverflow32(val as i32, incr as i32, &raw mut res) {
                    return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                }
                return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(res as usize);
            } else {
                let mut res: isize = 0;
                if SignedSubOverflow64(val as isize, incr as isize, &raw mut res) {
                    return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
                }
                return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(res as usize);
            }
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Cmp_i32(val: i32, max: i32, cmp_op: StaticCanonicalForLoopMatcher_CmpOp) -> bool {
    match cmp_op {
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan => return val < max,
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual => return val <= max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan => return val > max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => return val >= max,
        static_canonical_for_loop_matcher_cmp_op::kEqual => return val == max,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Cmp_isize(val: isize, max: isize, cmp_op: StaticCanonicalForLoopMatcher_CmpOp) -> bool {
    match cmp_op {
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan => return val < max,
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual => return val <= max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan => return val > max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => return val >= max,
        static_canonical_for_loop_matcher_cmp_op::kEqual => return val == max,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Cmp_u32(val: u32, max: u32, cmp_op: StaticCanonicalForLoopMatcher_CmpOp) -> bool {
    match cmp_op {
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan => return val < max,
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual => return val <= max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan => return val > max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => return val >= max,
        static_canonical_for_loop_matcher_cmp_op::kEqual => return val == max,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Cmp_usize(val: usize, max: usize, cmp_op: StaticCanonicalForLoopMatcher_CmpOp) -> bool {
    match cmp_op {
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan => return val < max,
        static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual => return val <= max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan => return val > max,
        static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual
        | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => return val >= max,
        static_canonical_for_loop_matcher_cmp_op::kEqual => return val == max,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn SubWillOverflow_i32(lhs: i32, rhs: i32) -> bool {
    let mut unused: i32 = 0;
    SignedSubOverflow32(lhs, rhs, &raw mut unused)
}

pub unsafe fn SubWillOverflow_isize(lhs: isize, rhs: isize) -> bool {
    let mut unused: isize = 0;
    SignedSubOverflow64(lhs, rhs, &raw mut unused)
}

pub unsafe fn SubWillOverflow_u32(lhs: u32, rhs: u32) -> bool {
    let mut unused: i32 = 0;
    SignedSubOverflow32(lhs as i32, rhs as i32, &raw mut unused)
}

pub unsafe fn SubWillOverflow_usize(lhs: usize, rhs: usize) -> bool {
    let mut unused: isize = 0;
    SignedSubOverflow64(lhs as isize, rhs as isize, &raw mut unused)
}

pub unsafe fn DivWillOverflow_i32(dividend: i32, divisor: i32) -> bool { dividend == i32::MIN && divisor == -1 }

pub unsafe fn DivWillOverflow_isize(dividend: isize, divisor: isize) -> bool { dividend == isize::MIN && divisor == -1 }

pub unsafe fn DivWillOverflow<Int: Copy>(dividend: Int, divisor: Int) -> bool { false }

impl StaticCanonicalForLoopMatcher {
    /// Returns true if the loop
    /// `for (i = init, i cmp_op max; i = i binop_op binop_cst)` has fewer than
    /// `max_iter_` iterations.
    pub unsafe fn CountIterationsImpl_i32(
        this: *const Self,
        init: i32,
        max: i32,
        cmp_op: StaticCanonicalForLoopMatcher_CmpOp,
        binop_cst: i32,
        binop_op: StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `kMaxExactIter` is
        // small.
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::kMaxExactIter {
            if Cmp_i32(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::Exact(iter_count);
            }
            let mut next = Next_i32(curr, binop_cst, binop_op, binop_rep);
            if next.__Cr_to_bool_const_b2e93() {
                curr = *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut next);
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count = iter_count.wrapping_add(1);
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if binop_op == static_canonical_for_loop_matcher_bin_op::kAdd {
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual,
                ),
            ) && init < max
                && !SubWillOverflow_i32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                let quotient: i32 = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual,
                ),
            ) && init > max
                && !SubWillOverflow_i32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow_i32(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient: i32 = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
            if cmp_op == static_canonical_for_loop_matcher_cmp_op::kEqual
                && !SubWillOverflow_i32(max, init)
                && !loop_if_cond_is
            {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow_i32(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder: i32 = rt::rem(max.wrapping_sub(init), binop_cst);
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient: i32 = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
        }
        IterationCount::new()
    }

    pub unsafe fn CountIterationsImpl_isize(
        this: *const Self,
        init: isize,
        max: isize,
        cmp_op: StaticCanonicalForLoopMatcher_CmpOp,
        binop_cst: isize,
        binop_op: StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `kMaxExactIter` is
        // small.
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::kMaxExactIter {
            if Cmp_isize(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::Exact(iter_count);
            }
            let mut next = Next_isize(curr, binop_cst, binop_op, binop_rep);
            if next.__Cr_to_bool_const_b2e93() {
                curr = *__Cr_optional_15d95::<isize>::__Cr_op_deref_67575(&raw mut next);
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count = iter_count.wrapping_add(1);
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if binop_op == static_canonical_for_loop_matcher_bin_op::kAdd {
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual,
                ),
            ) && init < max
                && !SubWillOverflow_isize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                let quotient: isize = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual,
                ),
            ) && init > max
                && !SubWillOverflow_isize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow_isize(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient: isize = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
            if cmp_op == static_canonical_for_loop_matcher_cmp_op::kEqual
                && !SubWillOverflow_isize(max, init)
                && !loop_if_cond_is
            {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow_isize(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder: isize = rt::rem(max.wrapping_sub(init), binop_cst);
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient: isize = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
        }
        IterationCount::new()
    }

    pub unsafe fn CountIterationsImpl_u32(
        this: *const Self,
        init: u32,
        max: u32,
        cmp_op: StaticCanonicalForLoopMatcher_CmpOp,
        binop_cst: u32,
        binop_op: StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `kMaxExactIter` is
        // small.
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::kMaxExactIter {
            if Cmp_u32(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::Exact(iter_count);
            }
            let mut next = Next_u32(curr, binop_cst, binop_op, binop_rep);
            if next.__Cr_to_bool_const_b2e93() {
                curr = *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut next);
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count = iter_count.wrapping_add(1);
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if binop_op == static_canonical_for_loop_matcher_bin_op::kAdd {
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual,
                ),
            ) && init < max
                && !SubWillOverflow_u32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                let quotient: u32 = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual,
                ),
            ) && init > max
                && !SubWillOverflow_u32(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow::<u32>(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient: u32 = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
            if cmp_op == static_canonical_for_loop_matcher_cmp_op::kEqual
                && !SubWillOverflow_u32(max, init)
                && !loop_if_cond_is
            {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow::<u32>(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder: u32 = rt::rem(max.wrapping_sub(init), binop_cst);
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient: u32 = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient as usize);
            }
        }
        IterationCount::new()
    }

    pub unsafe fn CountIterationsImpl_usize(
        this: *const Self,
        init: usize,
        max: usize,
        cmp_op: StaticCanonicalForLoopMatcher_CmpOp,
        binop_cst: usize,
        binop_op: StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        // It's a bit hard to compute the number of iterations without some kind of
        // (simple) SMT solver, especially when taking overflows into account. Thus,
        // we just simulate the evolution of the loop counter: we repeatedly compute
        // `init binop_op binop_cst`, and compare the result with `max`. This is
        // somewhat inefficient, so it should only be done if `kMaxExactIter` is
        // small.
        let mut curr = init;
        let mut iter_count: usize = 0;
        while iter_count < Self::kMaxExactIter {
            if Cmp_usize(curr, max, cmp_op) != loop_if_cond_is {
                return IterationCount::Exact(iter_count);
            }
            let mut next = Next_usize(curr, binop_cst, binop_op, binop_rep);
            if next.__Cr_to_bool_const_b2e93() {
                curr = *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut next);
            } else {
                // There was an overflow, bailing out.
                break;
            }
            iter_count = iter_count.wrapping_add(1);
        }
        if binop_cst == 0 {
            // If {binop_cst} is 0, the loop should either execute a single time or loop
            // infinitely (since the increment is in the form of "i = i op binop_cst"
            // with op being an arithmetic or bitwise binop). If we didn't detect above
            // that it executes a single time, then we are in the latter case.
            return IterationCount::new();
        }
        // Trying to figure out an approximate number of iterations
        if binop_op == static_canonical_for_loop_matcher_bin_op::kAdd {
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual,
                ),
            ) && init < max
                && !SubWillOverflow_usize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 0; i < 42; i += 2)
                if binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                let quotient: usize = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient);
            }
            if op_eq_CmpOp_CmpOp_CmpOp_CmpOp_CmpOp(
                cmp_op,
                turboshaft_any_of_0a92f::<StaticCanonicalForLoopMatcher_CmpOp, __tuple_impl_5431>::new_CmpOp_ref(
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan,
                    &static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual,
                ),
            ) && init > max
                && !SubWillOverflow_usize(max, init)
                && loop_if_cond_is
            {
                // eg, for (int i = 42; i > 0; i += -2)
                if binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow::<usize>(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let quotient: usize = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient);
            }
            if cmp_op == static_canonical_for_loop_matcher_cmp_op::kEqual
                && !SubWillOverflow_usize(max, init)
                && !loop_if_cond_is
            {
                // eg, for (int i = 0;  i != 42; i += 2)
                // or, for (int i = 42; i != 0;  i += -2)
                if init < max && binop_cst < 0 {
                    // Will either loop forever or rely on underflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if init > max && binop_cst > 0 {
                    // Will either loop forever or rely on overflow wrap-around to
                    // eventually stop.
                    return IterationCount::new();
                }
                if DivWillOverflow::<usize>(max.wrapping_sub(init), binop_cst) {
                    return IterationCount::new();
                }
                let remainder: usize = rt::rem(max.wrapping_sub(init), binop_cst);
                if remainder != 0 {
                    // Will loop forever or rely on over/underflow wrap-around to eventually
                    // stop.
                    return IterationCount::new();
                }
                let quotient: usize = rt::div(max.wrapping_sub(init), binop_cst);
                return IterationCount::Approx(quotient);
            }
        }
        IterationCount::new()
    }

    /// Returns true if the loop
    /// `for (i = initial_input, i cmp_op cmp_cst; i = i binop_op binop_cst)` has
    /// fewer than `max_iter_` iterations.
    pub unsafe fn CountIterations(
        this: *const Self,
        cmp_cst: usize,
        cmp_op: StaticCanonicalForLoopMatcher_CmpOp,
        initial_input: usize,
        binop_cst: usize,
        binop_op: StaticCanonicalForLoopMatcher_BinOp,
        binop_rep: WordRepresentation,
        loop_if_cond_is: bool,
    ) -> IterationCount {
        match cmp_op {
            static_canonical_for_loop_matcher_cmp_op::kSignedLessThan
            | static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual
            | static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan
            | static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual
            | static_canonical_for_loop_matcher_cmp_op::kEqual => {
                if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                    return Self::CountIterationsImpl_i32(
                        this,
                        initial_input as i32,
                        cmp_cst as i32,
                        cmp_op,
                        binop_cst as i32,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    );
                } else {
                    return Self::CountIterationsImpl_isize(
                        this,
                        initial_input as isize,
                        cmp_cst as isize,
                        cmp_op,
                        binop_cst as isize,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    );
                }
            }
            static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan
            | static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual
            | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan
            | static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => {
                if op_eq_MaybeRegisterRepresentation(binop_rep.base.base, WordRepresentation::Word32().base.base) {
                    return Self::CountIterationsImpl_u32(
                        this,
                        initial_input as u32,
                        cmp_cst as u32,
                        cmp_op,
                        binop_cst as u32,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    );
                } else {
                    return Self::CountIterationsImpl_usize(
                        this,
                        initial_input,
                        cmp_cst,
                        cmp_op,
                        binop_cst,
                        binop_op,
                        binop_rep,
                        loop_if_cond_is,
                    );
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ComparisonKindToCmpOp(kind: ComparisonOp_Kind) -> StaticCanonicalForLoopMatcher_CmpOp {
        match kind {
            comparison_op_kind::kEqual => return static_canonical_for_loop_matcher_cmp_op::kEqual,
            comparison_op_kind::kSignedLessThan => return static_canonical_for_loop_matcher_cmp_op::kSignedLessThan,
            comparison_op_kind::kSignedLessThanOrEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual;
            }
            comparison_op_kind::kUnsignedLessThan => {
                return static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan;
            }
            comparison_op_kind::kUnsignedLessThanOrEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn InvertComparisonOp(op: StaticCanonicalForLoopMatcher_CmpOp) -> StaticCanonicalForLoopMatcher_CmpOp {
        match op {
            static_canonical_for_loop_matcher_cmp_op::kEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kEqual;
            }
            static_canonical_for_loop_matcher_cmp_op::kSignedLessThan => {
                return static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan;
            }
            static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual;
            }
            static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan => {
                return static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan;
            }
            static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual;
            }
            static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThan => {
                return static_canonical_for_loop_matcher_cmp_op::kSignedLessThan;
            }
            static_canonical_for_loop_matcher_cmp_op::kSignedGreaterThanOrEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kSignedLessThanOrEqual;
            }
            static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThan => {
                return static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThan;
            }
            static_canonical_for_loop_matcher_cmp_op::kUnsignedGreaterThanOrEqual => {
                return static_canonical_for_loop_matcher_cmp_op::kUnsignedLessThanOrEqual;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationCount {
    pub kind_: IterationCount_Kind,
    pub count_: usize,
}

pub type IterationCount_Kind = i32;
pub mod iteration_count_kind {
    pub const kExact: i32 = 0;
    pub const kApprox: i32 = 1;
    pub const kUnknown: i32 = 2;
}

impl IterationCount {
    /// Loops with an exact number of iteration could be unrolled.
    #[inline]
    pub unsafe fn Exact(count: usize) -> Self { Self::new_Kind_usize(iteration_count_kind::kExact, count) }

    /// We can remove stack checks from loops with a small number of iterations.
    #[inline]
    pub unsafe fn Approx(count: usize) -> Self { Self::new_Kind_usize(iteration_count_kind::kApprox, count) }

    #[inline]
    pub unsafe fn Unknown() -> Self { Self::new_Kind(iteration_count_kind::kUnknown) }

    #[inline]
    pub unsafe fn new() -> Self { Self { kind_: iteration_count_kind::kUnknown, count_: 0 } }

    #[inline]
    pub unsafe fn new_Kind(kind: IterationCount_Kind) -> Self { Self { kind_: kind, count_: 0 } }

    #[inline]
    pub unsafe fn new_Kind_usize(kind: IterationCount_Kind, count: usize) -> Self {
        Self { kind_: kind, count_: count }
    }

    #[inline]
    pub unsafe fn exact_count(self) -> usize { self.count_ }

    #[inline]
    pub unsafe fn approx_count(self) -> usize { self.count_ }

    #[inline]
    pub unsafe fn IsExact(self) -> bool { self.kind_ == iteration_count_kind::kExact }

    #[inline]
    pub unsafe fn IsApprox(self) -> bool { self.kind_ == iteration_count_kind::kApprox }

    #[inline]
    pub unsafe fn IsUnknown(self) -> bool { self.kind_ == iteration_count_kind::kUnknown }

    #[inline]
    pub unsafe fn IsSmallerThan(this: *mut Self, max: usize) -> bool {
        ((*this).IsExact() || (*this).IsApprox()) && (*this).count_ < max
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCanonicalForLoopMatcher {
    pub matcher_: *const OperationMatcher,
}

impl StaticCanonicalForLoopMatcher {
    // In the context of this class, a "static canonical for-loop" is one of the
    // form `for (let i = cst; i cmp cst; i = i binop cst)`. That is, a fairly
    // simple for-loop, for which we can statically compute the number of
    // iterations.
    //
    // There is an added constraint that this class can only match loops with few
    // iterations (controlled by the `max_iter_` parameter), for performance
    // reasons (because it's a bit tricky to compute how many iterations a loop
    // has, see the `HasFewerIterationsThan` method).
    //
    // This class and its methods are not in OperationMatcher, even though they
    // could fit there, because they seemed a bit too loop-unrolling specific.
    // However, if they can ever be useful for something else, any of the
    // "MatchXXX" method of this class could be moved to OperationMatcher.

    #[inline]
    pub unsafe fn new(matcher: *const OperationMatcher) -> Self { Self { matcher_: matcher } }
}

pub type StaticCanonicalForLoopMatcher_CmpOp = i32;
pub mod static_canonical_for_loop_matcher_cmp_op {
    pub const kEqual: i32 = 0;
    pub const kSignedLessThan: i32 = 1;
    pub const kSignedLessThanOrEqual: i32 = 2;
    pub const kUnsignedLessThan: i32 = 3;
    pub const kUnsignedLessThanOrEqual: i32 = 4;
    pub const kSignedGreaterThan: i32 = 5;
    pub const kSignedGreaterThanOrEqual: i32 = 6;
    pub const kUnsignedGreaterThan: i32 = 7;
    pub const kUnsignedGreaterThanOrEqual: i32 = 8;
}

pub type StaticCanonicalForLoopMatcher_BinOp = i32;
pub mod static_canonical_for_loop_matcher_bin_op {
    pub const kAdd: i32 = 0;
    pub const kMul: i32 = 1;
    pub const kSub: i32 = 2;
    pub const kBitwiseAnd: i32 = 3;
    pub const kBitwiseOr: i32 = 4;
    pub const kBitwiseXor: i32 = 5;
    pub const kOverflowCheckedAdd: i32 = 6;
    pub const kOverflowCheckedMul: i32 = 7;
    pub const kOverflowCheckedSub: i32 = 8;
}

impl StaticCanonicalForLoopMatcher {
    /// When trying to compute the number of iterations of a loop, we simulate the
    /// first {kMaxExactIter} iterations of the loop, and check if the loop ends
    /// during these first few iterations. This is slightly inneficient, hence the
    /// small value for {kMaxExactIter}, but it's simpler than using a formula to
    /// compute the number of iterations (in particular because of overflows).
    pub const kMaxExactIter: usize = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingAnalyzer {
    pub input_graph_: *mut Graph,
    pub matcher_: OperationMatcher,
    pub loop_finder_: LoopFinder,
    /// {loop_iteration_count_} maps loop headers to number of iterations. It
    /// doesn't contain entries for loops for which we don't know the number of
    /// iterations.
    pub loop_iteration_count_: ZoneUnorderedMap_const_Block_ptr_IterationCount,
    pub canonical_loop_matcher_: StaticCanonicalForLoopMatcher,
    pub is_wasm_: bool,
    pub kMaxLoopSizeForPartialUnrolling: usize,
    pub can_unroll_at_least_one_loop_: bool,
    pub stack_checks_to_remove_: *mut ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32,
}

impl rt::Destroy for LoopUnrollingAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoopUnrollingAnalyzer) { LoopUnrollingAnalyzer::dtor(this) }
}

impl LoopUnrollingAnalyzer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_const_Block_ptr_IterationCount::internal_dtor_01029(&raw mut (*this).loop_iteration_count_);
        LoopFinder::dtor(&raw mut (*this).loop_finder_);
    }

    // LoopUnrollingAnalyzer analyzes the loops of the graph, and in particular
    // tries to figure out if some inner loops have a fixed (and known) number of
    // iterations. In particular, it tries to pattern match loops like
    //
    //    for (let i = 0; i < 4; i++) { ... }
    //
    // where `i++` could alternatively be pretty much any WordBinopOp or
    // OverflowCheckedBinopOp, and `i < 4` could be any ComparisonOp.
    // Such loops, if small enough, could be fully unrolled.
    //
    // Loops that don't have statically-known bounds could still be partially
    // unrolled if they are small enough.

    #[inline]
    pub unsafe fn ctor(this: *mut Self, phase_zone: *mut Zone, input_graph: *mut Graph, is_wasm: bool) {
        (*this).input_graph_ = input_graph;
        (*this).matcher_ = OperationMatcher::new(input_graph);
        LoopFinder::ctor(
            &raw mut (*this).loop_finder_,
            phase_zone,
            input_graph,
            EnumSet::<u8, i8> { bits_: 1, _of: std::marker::PhantomData },
        );
        ZoneUnorderedMap_const_Block_ptr_IterationCount::ctor_Zone_ptr(
            &raw mut (*this).loop_iteration_count_,
            phase_zone,
            0,
        );
        (*this).canonical_loop_matcher_ = StaticCanonicalForLoopMatcher::new(&raw const (*this).matcher_);
        (*this).is_wasm_ = is_wasm;
        (*this).kMaxLoopSizeForPartialUnrolling = if (*this).is_wasm_ {
            Self::kWasmMaxLoopSizeForPartialUnrolling
        } else {
            Self::kJSMaxLoopSizeForPartialUnrolling
        };
        (*this).can_unroll_at_least_one_loop_ = false;
        (*this).stack_checks_to_remove_ = Graph::stack_checks_to_remove(input_graph);
        Self::DetectUnrollableLoops(this);
    }

    #[inline]
    pub unsafe fn ShouldFullyUnrollLoop(this: *const Self, loop_header: *const Block) -> bool {
        let header_info = LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, loop_header);
        if header_info.has_inner_loops {
            return false;
        }
        if header_info.op_count > Self::kMaxLoopSizeForFullUnrolling {
            return false;
        }
        let iter_count = Self::GetIterationCount(this, loop_header);
        iter_count.IsExact() && iter_count.exact_count() <= Self::kMaxLoopIterationsForFullUnrolling
    }

    #[inline]
    pub unsafe fn ShouldPartiallyUnrollLoop(this: *const Self, loop_header: *const Block) -> bool {
        let info = LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, loop_header);
        !info.has_inner_loops && !info.has_any_call && info.op_count < (*this).kMaxLoopSizeForPartialUnrolling
    }

    #[inline]
    pub unsafe fn GetLoopOpCount(this: *mut Self, loop_header: *const Block) -> usize {
        LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, loop_header).op_count
    }

    /// The returned unroll count is the total number of copies of the loop body
    /// in the resulting graph, i.e., an unroll count of N means N-1 copies of the
    /// body which were partially unrolled, and 1 for the original/remaining body.
    #[inline]
    pub unsafe fn GetPartialUnrollCount(this: *const Self, loop_header: *const Block) -> usize {
        // Don't unroll if the function is already huge.
        // Otherwise we have run into pathological runtimes or large memory usage,
        // e.g., in register allocation in the past, see https://crbug.com/383661627
        // for an example / reproducer.
        // Even though we return an unroll count of one (i.e., don't unroll at all
        // really), running this phase can speed up subsequent optimizations,
        // probably because it produces loops in a "compact"/good block order for
        // analyses, namely <loop header>, <loop body>, <loop exit>, <rest of code>.
        // In principle, we should fix complexity problems in analyses, make sure
        // loops are already produced in this order, and not rely on the "unrolling"
        // here for the order alone, but this is a longer standing issue.
        if Graph::op_id_count((*this).input_graph_) as usize > Self::kMaxFunctionSizeForPartialUnrolling {
            return 1;
        }
        if (*this).is_wasm_ {
            let info = LoopFinder::GetLoopInfo(&raw const (*this).loop_finder_, loop_header);
            return Self::kMaxPartialUnrollingCount.min(rt::div(Self::kWasmMaxUnrolledLoopSize, info.op_count));
        }
        Self::kMaxPartialUnrollingCount
    }

    #[inline]
    pub unsafe fn ShouldRemoveLoop(this: *const Self, loop_header: *const Block) -> bool {
        let iter_count = Self::GetIterationCount(this, loop_header);
        iter_count.IsExact() && iter_count.exact_count() == 0
    }

    #[inline]
    pub unsafe fn GetIterationCount(this: *const Self, loop_header: *const Block) -> IterationCount {
        let it = unordered_map_const_Block_ptr_edf5::find_Block_ptr_ref(
            &raw const (*this).loop_iteration_count_.base,
            &raw const loop_header,
        );
        if __Cr_op_eq_T_T_7a4cb::<*const Block, IterationCount>(
            it,
            unordered_map_const_Block_ptr_edf5::end_const(&raw const (*this).loop_iteration_count_.base),
        ) {
            return IterationCount::Unknown();
        }
        (*it.op_arrow()).second
    }

    #[inline]
    pub unsafe fn GetLoopBody(ret: *mut ZoneSet_const_Block_ptr_BlockCmp, this: *mut Self, loop_header: *const Block) {
        LoopFinder::GetLoopBody(ret, &raw mut (*this).loop_finder_, loop_header);
    }

    #[inline]
    pub unsafe fn GetLoopHeader(this: *mut Self, block: *const Block) -> *const Block {
        LoopFinder::GetLoopHeader(&raw const (*this).loop_finder_, block)
    }

    #[inline]
    pub unsafe fn CanUnrollAtLeastOneLoop(this: *const Self) -> bool { (*this).can_unroll_at_least_one_loop_ }

    /// TODO(dmercadier): consider tweaking these value for a better size-speed
    /// trade-off. In particular, having the number of iterations to unroll be a
    /// function of the loop's size and a MaxLoopSize could make sense.
    pub const kMaxLoopSizeForFullUnrolling: usize = 150;

    /// This function size limit is quite arbitrary. It is large enough that we
    /// probably never hit it in JavaScript and it is lower than the operation
    /// count we have seen in some huge Wasm functions in the past, e.g., function
    /// #21937 of https://crbug.com/383661627 (1.7M operations, 2.7MB wire bytes).
    pub const kMaxFunctionSizeForPartialUnrolling: usize = 1_000_000;

    pub const kJSMaxLoopSizeForPartialUnrolling: usize = 64;

    pub const kWasmMaxLoopSizeForPartialUnrolling: usize = 80;

    pub const kWasmMaxUnrolledLoopSize: usize = 240;

    pub const kMaxLoopIterationsForFullUnrolling: usize = 4;

    pub const kMaxPartialUnrollingCount: usize = 4;

    pub const kMaxIterForStackCheckRemoval: usize = 5000;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopStackCheckElisionReducer<Next> {
    pub base: Next,
    pub skip_next_stack_check_: bool,
    /// The analysis should have ran before the CopyingPhase starts, and stored in
    /// `PipelineData::Get().stack_checks_to_remove()` the loops whose stack checks
    /// should be removed.
    pub stack_checks_to_remove_: *const ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32,
    pub remove_stack_checks_: bool,
    pub broker_: *mut JSHeapBroker,
}

impl LoopStackCheckElisionReducer<LateLoadEliminationReducer_9dc1> {
    #[inline]
    pub unsafe fn turboshaft_ctor_decea(this: *mut Self) {
        LateLoadEliminationReducer_9dc1::turboshaft_ctor_3d00f(this as *mut LateLoadEliminationReducer_9dc1);
        (*this).skip_next_stack_check_ = false;
        (*this).stack_checks_to_remove_ =
            Graph::stack_checks_to_remove_const(Assembler_GraphVisitor_0a00::input_graph(Self::Asm::<
                Assembler_GraphVisitor_0a00,
            >(this)));
        (*this).remove_stack_checks_ =
            !raw_hash_set_1128::empty(&raw const (*(*this).stack_checks_to_remove_).base.base);
        (*this).broker_ =
            PipelineData::broker(Assembler_GraphVisitor_0a00::data(Self::Asm::<Assembler_GraphVisitor_0a00>(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_482d6(this: *mut Self) {
        LateLoadEliminationReducer_9dc1::turboshaft_dtor_4158f(this as *mut LateLoadEliminationReducer_9dc1);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_5d4a6(this: *mut Self, new_block: *mut Block) {
        BranchEliminationReducer::<EmitProjectionReducer<ValueNumberingReducer_dc90>>::turboshaft_Bind_Block_ptr_0385a(
            this as *mut BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer_dc90>>,
            new_block,
        );
        if !(*this).remove_stack_checks_ {
            return;
        }
        if Block::IsLoop(new_block) {
            let origin = Block::OriginForBlockEnd(new_block);
            if !origin.is_null() {
                if raw_hash_set_1128::contains_u32(
                    &raw const (*(*this).stack_checks_to_remove_).base.base,
                    &Block::index(origin).id(),
                ) {
                    (*this).skip_next_stack_check_ = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphJSStackCheck_V_None__JSStackCheckOp_ref_8d5be(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const JSStackCheckOp,
    ) -> V<None_> {
        if (*this).skip_next_stack_check_ && (*stack_check).kind == js_stack_check_op_kind::kLoop {
            (*this).skip_next_stack_check_ = false;
            return V::<None_>::new();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceInputGraphJSStackCheck_OpIndex_JSStackCheckOp_ref_b476f(this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>, ig_idx.base, stack_check))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphWasmStackCheck_V_None__WasmStackCheckOp_ref_37593(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const WasmStackCheckOp,
    ) -> V<None_> {
        if (*this).skip_next_stack_check_ && (*stack_check).kind == js_stack_check_op_kind::kLoop {
            (*this).skip_next_stack_check_ = false;
            return V::<None_>::Invalid();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_dc90>::turboshaft_ReduceInputGraphWasmStackCheck_OpIndex_WasmStackCheckOp_ref_9c37c(this as *mut UniformReducerAdapter<ValueNumberingReducer_dc90>, ig_idx.base, stack_check))
    }
}

impl LoopStackCheckElisionReducer<LoopUnrollingReducer_c2d0> {
    #[inline]
    pub unsafe fn turboshaft_ctor_0d285(this: *mut Self) {
        LoopUnrollingReducer_c2d0::ctor(this as *mut LoopUnrollingReducer_c2d0);
        (*this).skip_next_stack_check_ = false;
        (*this).stack_checks_to_remove_ =
            Graph::stack_checks_to_remove_const(Assembler_GraphVisitor_5b86::input_graph(Self::Asm::<
                Assembler_GraphVisitor_5b86,
            >(this)));
        (*this).remove_stack_checks_ =
            !raw_hash_set_1128::empty(&raw const (*(*this).stack_checks_to_remove_).base.base);
        (*this).broker_ =
            PipelineData::broker(Assembler_GraphVisitor_5b86::data(Self::Asm::<Assembler_GraphVisitor_5b86>(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_8351a(this: *mut Self) {
        LoopUnrollingReducer_c2d0::dtor(this as *mut LoopUnrollingReducer_c2d0);
    }

    #[inline]
    pub unsafe fn turboshaft_Bind_Block_ptr_6358c(this: *mut Self, new_block: *mut Block) {
        ValueNumberingReducer_6f0a::turboshaft_Bind_Block_ptr_57ab7(this as *mut ValueNumberingReducer_6f0a, new_block);
        if !(*this).remove_stack_checks_ {
            return;
        }
        if Block::IsLoop(new_block) {
            let origin = Block::OriginForBlockEnd(new_block);
            if !origin.is_null() {
                if raw_hash_set_1128::contains_u32(
                    &raw const (*(*this).stack_checks_to_remove_).base.base,
                    &Block::index(origin).id(),
                ) {
                    (*this).skip_next_stack_check_ = true;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphJSStackCheck_V_None__JSStackCheckOp_ref_4f4c3(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const JSStackCheckOp,
    ) -> V<None_> {
        if (*this).skip_next_stack_check_ && (*stack_check).kind == js_stack_check_op_kind::kLoop {
            (*this).skip_next_stack_check_ = false;
            return V::<None_>::new();
        }
        LoopUnrollingReducer_c2d0::ReduceInputGraphJSStackCheck(
            this as *mut LoopUnrollingReducer_c2d0,
            ig_idx,
            stack_check,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphWasmStackCheck_V_None__WasmStackCheckOp_ref_1105e(
        this: *mut Self,
        ig_idx: V<None_>,
        stack_check: *const WasmStackCheckOp,
    ) -> V<None_> {
        if (*this).skip_next_stack_check_ && (*stack_check).kind == js_stack_check_op_kind::kLoop {
            (*this).skip_next_stack_check_ = false;
            return V::<None_>::Invalid();
        }
        LoopUnrollingReducer_c2d0::ReduceInputGraphWasmStackCheck(
            this as *mut LoopUnrollingReducer_c2d0,
            ig_idx,
            stack_check,
        )
    }
}

impl<Next: Copy> LoopStackCheckElisionReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopUnrollingReducer_c2d0 {
    pub base: MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_6f0a>>,
    /// The analysis should be ran ahead of time so that the LoopUnrollingPhase
    /// doesn't trigger the CopyingPhase if there are no loops to unroll.
    pub analyzer_: *mut LoopUnrollingAnalyzer,
    /// {unrolling_} is true if a loop is currently being unrolled.
    pub unrolling_: LoopUnrollingReducer_c2d0_UnrollingStatus,
    pub skip_next_stack_check_: bool,
    pub stack_checks_to_remove_: *const ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32,
    pub current_loop_header_: *const Block,
    pub broker_: *mut JSHeapBroker,
}

impl LoopUnrollingReducer_c2d0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_6f0a>>::turboshaft_ctor_7dea5(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_6f0a>>,
        );
        (*this).analyzer_ = Graph::loop_unrolling_analyzer(Assembler_GraphVisitor_5b86::input_graph(Self::Asm(this)));
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kNotUnrolling;
        (*this).skip_next_stack_check_ = false;
        (*this).stack_checks_to_remove_ =
            Graph::stack_checks_to_remove_const(Assembler_GraphVisitor_5b86::input_graph(Self::Asm(this)));
        (*this).current_loop_header_ = std::ptr::null::<Block>();
        (*this).broker_ = PipelineData::broker(Assembler_GraphVisitor_5b86::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MachineOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer_6f0a>>::turboshaft_dtor_117d3(
            this as *mut MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_6f0a>>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_5b86 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_5b86
    }

    // TODO(dmercadier): Add static_assert that this is ran as part of a
    // CopyingPhase.

    #[inline]
    pub unsafe fn ReduceInputGraphGoto(this: *mut Self, ig_idx: V<None_>, gto: *const GotoOp) -> V<None_> {
        let dst = (*gto).destination as *const Block;
        'no_change: {
            if (*this).unrolling_ == loop_unrolling_reducer_c2d0_unrolling_status::kNotUnrolling
                && Block::IsLoop(dst)
                && !(*gto).is_backedge
            {
                // We trigger unrolling when reaching the GotoOp that jumps to the loop
                // header (note that loop headers only have 2 predecessor, including the
                // backedge), and that isn't the backedge.
                if ShouldSkipOptimizationStep() {
                    break 'no_change;
                }
                if LoopUnrollingAnalyzer::ShouldRemoveLoop((*this).analyzer_, dst) && Self::RemoveLoop(this, dst) {
                    return V::<None_>::new();
                } else if LoopUnrollingAnalyzer::ShouldFullyUnrollLoop((*this).analyzer_, dst)
                    && Self::FullyUnrollLoop(this, dst)
                {
                    return V::<None_>::new();
                } else if LoopUnrollingAnalyzer::ShouldPartiallyUnrollLoop((*this).analyzer_, dst)
                    && Self::PartiallyUnrollLoop(this, dst)
                {
                    return V::<None_>::new();
                }
            } else if (*this).unrolling_ == loop_unrolling_reducer_c2d0_unrolling_status::kUnrolling
                && dst == (*this).current_loop_header_
            {
                // Skipping the backedge of the loop: FullyUnrollLoop and
                // PartiallyUnrollLoop will emit a Goto to the next unrolled iteration.
                return V::<None_>::new();
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceInputGraphGoto_OpIndex_GotoOp_ref_4c9d6(this as *mut UniformReducerAdapter<ValueNumberingReducer_6f0a>, ig_idx.base, gto))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_idx: V<None_>, branch: *const BranchOp) -> V<None_> {
        if (*this).unrolling_ == loop_unrolling_reducer_c2d0_unrolling_status::kRemoveLoop {
            // We know that the branch of the final inlined header of a fully unrolled
            // loop never actually goes to the loop, so we can replace it by a Goto
            // (so that the non-unrolled loop doesn't get emitted). We still need to
            // figure out if we should Goto to the true or false side of the BranchOp.
            let header = Block::OriginForBlockEnd(Assembler_GraphVisitor_5b86::current_block(Self::Asm(this)));
            let is_true_in_loop = LoopUnrollingAnalyzer::GetLoopHeader((*this).analyzer_, (*branch).if_true) == header;
            let is_false_in_loop =
                LoopUnrollingAnalyzer::GetLoopHeader((*this).analyzer_, (*branch).if_false) == header;
            if is_true_in_loop && !is_false_in_loop {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_Goto_Block_ptr_b0544(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_55f6
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    GraphVisitor::<LoopStackCheckElisionReducer<Self>>::MapToNewGraph(
                        &raw const (*Self::Asm(this)).base_GraphVisitor_55f6,
                        (*branch).if_false,
                    ),
                );
                return V::<None_>::new_OpIndex(OpIndex::Invalid());
            } else if is_false_in_loop && !is_true_in_loop {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_Goto_Block_ptr_b0544(
                    &raw mut (*Self::Asm(this))
                        .base_GraphVisitor_55f6
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    GraphVisitor::<LoopStackCheckElisionReducer<Self>>::MapToNewGraph(
                        &raw const (*Self::Asm(this)).base_GraphVisitor_55f6,
                        (*branch).if_true,
                    ),
                );
                return V::<None_>::new_OpIndex(OpIndex::Invalid());
            } else {
                // Both the true and false destinations of this block are in the loop,
                // which means that the exit of the loop is later down the graph. We
                // thus still emit the branch, which will lead to the loop being emitted
                // (unless some other reducers in the stack manage to get rid of the
                // loop).
            }
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceInputGraphBranch_OpIndex_BranchOp_ref_dbb32(this as *mut UniformReducerAdapter<ValueNumberingReducer_6f0a>, ig_idx.base, branch))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphJSStackCheck(
        this: *mut Self,
        ig_idx: V<None_>,
        check: *const JSStackCheckOp,
    ) -> V<None_> {
        if ShouldSkipOptimizationStep() || !(*this).skip_next_stack_check_ {
            return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceInputGraphJSStackCheck_OpIndex_JSStackCheckOp_ref_139de(this as *mut UniformReducerAdapter<ValueNumberingReducer_6f0a>, ig_idx.base, check));
        }
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn ReduceInputGraphWasmStackCheck(
        this: *mut Self,
        ig_idx: V<None_>,
        check: *const WasmStackCheckOp,
    ) -> V<None_> {
        if ShouldSkipOptimizationStep() || !(*this).skip_next_stack_check_ {
            return V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_6f0a>::turboshaft_ReduceInputGraphWasmStackCheck_OpIndex_WasmStackCheckOp_ref_4b1e2(this as *mut UniformReducerAdapter<ValueNumberingReducer_6f0a>, ig_idx.base, check));
        }
        V::<None_>::Invalid()
    }

    #[inline]
    pub unsafe fn StopUnrollingIfUnreachable(
        this: *mut Self,
        mut output_graph_header: __Cr_optional_15d95<*mut Block>,
    ) -> bool {
        if Assembler_GraphVisitor_5b86::generating_unreachable_operations(Self::Asm(this)) {
            // By unrolling the loop, we realized that it was actually exiting early
            // (probably because a Branch inside the loop was using a loop Phi in a
            // condition, and unrolling showed that this loop Phi became true or
            // false), and that lasts iterations were unreachable. We thus don't both
            // unrolling the next iterations of the loop.
            (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kNotUnrolling;
            if output_graph_header.base.base.base.base.base.__Cr_has_value_const_bef97() {
                // The loop that we're unrolling has a header (which means that we're
                // only partially unrolling), which needs to be turned into a Merge (and
                // its PendingLoopPhis into regular Phis).
                Assembler_GraphVisitor_5b86::FinalizeLoop(
                    Self::Asm(this),
                    *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_67575(&raw mut output_graph_header),
                );
            }
            return true;
        }
        false
    }

    pub unsafe fn PartiallyUnrollLoop(this: *mut Self, header: *const Block) -> bool {
        if !VariableReducer::<LoopStackCheckElisionReducer<Self>>::turboshaft_CanCreateNVariables_usize_a9b00(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
            LoopUnrollingAnalyzer::GetLoopOpCount((*this).analyzer_, header),
        ) {
            return false;
        }
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kUnrolling;
        let mut loop_body = rt::room!(ZoneSet_const_Block_ptr_BlockCmp);
        LoopUnrollingAnalyzer::GetLoopBody(&raw mut loop_body, (*this).analyzer_, header);
        let _loop_body = rt::guard(&raw mut loop_body);
        (*this).current_loop_header_ = header;
        let unroll_count = LoopUnrollingAnalyzer::GetPartialUnrollCount((*this).analyzer_, header);
        let _set_true = rt::scoped(ScopedModification::<bool>::new(
            GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turn_loop_without_backedge_into_merge(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6,
            ),
            false,
        ));
        // We remove the stack check of all iterations but the last one.
        // Emitting the 1st iteration of the loop (with a proper loop header). We
        // remove the stack check of all iterations except the last one.
        let _skip_stack_checks =
            rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).skip_next_stack_check_, true));
        let output_graph_header: *mut Block = {
            rt::temp!(t_1, ZoneSet_const_Block_ptr_BlockCmp);
            GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp_ZoneSet_const_Block_ptr_BlockCmp_bool_bool_411_b64ca(&raw mut (*Self::Asm(this)).base_GraphVisitor_55f6, {
                ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(t_1.p(), &raw const loop_body);
                t_1.live()
            }, /* keep_loop_kinds */ true, false)
        };
        if Self::StopUnrollingIfUnreachable(
            this,
            __Cr_optional_15d95::<*mut Block>::__Cr_new_T_389_124fd(output_graph_header),
        ) {
            return true;
        }
        // Emitting the subsequent folded iterations. We set `unrolling_` to
        // kUnrolling so that stack checks are skipped.
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kUnrolling;
        for i in 0..unroll_count.wrapping_sub(1) {
            let is_last_iteration = i == unroll_count.wrapping_sub(2);
            let skip_stack_check = !is_last_iteration
                || raw_hash_set_1128::contains_u32(
                    &raw const (*(*this).stack_checks_to_remove_).base.base,
                    &Block::index(header).id(),
                );
            let _inner_skip_stack_checks =
                rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).skip_next_stack_check_, skip_stack_check));
            {
                rt::temp!(t_2, ZoneSet_const_Block_ptr_BlockCmp);
                GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp_ZoneSet_const_Block_ptr_BlockCmp_bool_bool_411_b64ca(&raw mut (*Self::Asm(this)).base_GraphVisitor_55f6, {
                    ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(t_2.p(), &raw const loop_body);
                    t_2.live()
                }, /* keep_loop_kinds */ false, false);
            }
            if Self::StopUnrollingIfUnreachable(
                this,
                __Cr_optional_15d95::<*mut Block>::__Cr_new_T_389_124fd(output_graph_header),
            ) {
                return true;
            }
        }
        // ReduceInputGraphGoto ignores backedge Gotos while kUnrolling is true, which
        // means that we are still missing the loop's backedge, which we thus emit
        // now.
        let backedge_block = Assembler_GraphVisitor_5b86::current_block(Self::Asm(this));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_944f>>::turboshaft_Goto_Block_ptr_b0544(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base.base.base.base.base.base.base.base.base,
            output_graph_header,
        );
        Self::FixLoopPhis(this, header, output_graph_header, backedge_block);
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kNotUnrolling;
        true
    }

    pub unsafe fn FixLoopPhis(
        this: *mut Self,
        input_graph_loop: *const Block,
        output_graph_loop: *mut Block,
        backedge_block: *const Block,
    ) {
        // FixLoopPhis for partially unrolled loops is a bit tricky: the mapping from
        // input Loop Phis to output Loop Phis is in the Variable Snapshot of the
        // header (`output_graph_loop`), but the mapping from the 2nd input of the
        // input graph loop phis to the 2nd input of the output graph loop phis is in
        // the snapshot of the backedge (`backedge_block`).
        // VariableReducer::ReduceGotoOp (which was called right before this function
        // because we emitted the backedge Goto) already set the current snapshot to
        // be at the loop header. So, we start by computing the mapping input loop
        // phis -> output loop phis (using the loop header's snapshot). Then, we
        // restore the backedge snapshot to compute the mapping input graph 2nd phi
        // input to output graph 2nd phi input.
        // The mapping InputGraphPhi -> OutputGraphPendingPhi should be retrieved from
        // `output_graph_loop`'s snapshot (the current mapping is for the latest
        // folded loop iteration, not for the loop header).
        VariableReducer::<LoopStackCheckElisionReducer<Self>>::SealAndSaveVariableSnapshot(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
        );
        VariableReducer::<LoopStackCheckElisionReducer<Self>>::RestoreTemporaryVariableSnapshotAfter(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
            output_graph_loop,
        );
        rt::local!(phis, SmallVector_65d3);
        SmallVector_65d3::ctor::<{ base_kInlineSize_d7631 }>(phis);
        let _phis = rt::guard(phis);
        let range_1 = Graph::operations_OpIndex_OpIndex_const(
            Assembler_GraphVisitor_5b86::input_graph(Self::Asm(this)),
            Block::begin(input_graph_loop),
            Block::end(input_graph_loop),
        );
        let mut begin_1 =
            iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
        let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
                let input_phi = Operation::turboshaft_TryCast_const_1024_c504d::<
                    PhiOp,
                    { OperationT::<PhiOp>::turboshaft_opcode_bc690 },
                >(op);
                if !input_phi.is_null() {
                    let phi_index = GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_MapToNewGraph_1_OpIndex_i32_237_86c7e(&raw mut (*Self::Asm(this)).base_GraphVisitor_55f6, Graph::Index(Assembler_GraphVisitor_5b86::input_graph(Self::Asm(this)), &raw const (*input_phi).base.base), -1);
                    if !phi_index.valid() || !Block::Contains(output_graph_loop, phi_index) {
                        // Unused phis are skipped, so they are not be mapped to anything in
                        // the new graph. If the phi is reduced to an operation from a
                        // different block, then there is no loop phi in the current loop
                        // header to take care of.
                        break 'next;
                    }
                    SmallVector_65d3::push_back(
                        phis,
                        pair::<*const PhiOp, OpIndex>::__Cr_new_T_T_155_a811d(input_phi, phi_index),
                    );
                }
            }
            Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
        }
        // The mapping for the InputGraphPhi 2nd input should however be retrieved
        // from the last block of the loop.
        VariableReducer::<LoopStackCheckElisionReducer<Self>>::CloseTemporaryVariableSnapshot(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
        );
        VariableReducer::<LoopStackCheckElisionReducer<Self>>::RestoreTemporaryVariableSnapshotAfter(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
            backedge_block,
        );
        for at_2 in rt::each(SmallVector_65d3::begin(phis), SmallVector_65d3::end(phis)) {
            let mut parts = *at_2;
            let input_phi = __Cr_get_T_610_8d36b::<*const PhiOp, OpIndex>(&raw mut parts);
            let output_phi_index = get_1_const_PhiOp_ptr_const_OpIndex(&raw mut parts);
            ReducerBase::<GraphEmitter_944f>::turboshaft_FixLoopPhi_PhiOp_ref_OpIndex_Block_ptr_408a4(
                (Self::Asm(this) as *mut u8).add(32) as *mut ReducerBase<GraphEmitter_944f>,
                *input_phi,
                *output_phi_index,
                output_graph_loop,
            );
        }
        VariableReducer::<LoopStackCheckElisionReducer<Self>>::CloseTemporaryVariableSnapshot(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
        );
    }

    pub unsafe fn RemoveLoop(this: *mut Self, header: *const Block) -> bool {
        if !VariableReducer::<LoopStackCheckElisionReducer<Self>>::turboshaft_CanCreateNVariables_usize_a9b00(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
            LoopUnrollingAnalyzer::GetLoopOpCount((*this).analyzer_, header),
        ) {
            // TODO(dmercadier): in theory, RemoveLoop shouldn't need Variables, since
            // it cannot be called while unrolling an outer loop, since we only unroll
            // innermost loops. We should teach CloneAndInlineBlock that it doesn't
            // always need to introduce Variables, and then remove this bailout.
            return false;
        }
        // When removing a loop, we still need to emit the header (since it has to
        // always be executed before the 1st iteration anyways), but by setting
        // {unrolling_} to `kRemoveLoop`, the final Branch of the loop will become a
        // Goto to outside the loop.
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kRemoveLoop;
        GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_CloneAndInlineBlock_Block_ptr_79d20(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6,
            header,
        );
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kNotUnrolling;
        true
    }

    pub unsafe fn FullyUnrollLoop(this: *mut Self, header: *const Block) -> bool {
        let _skip_stack_checks =
            rt::scoped(ScopedModification::<bool>::new(&raw mut (*this).skip_next_stack_check_, true));
        if !VariableReducer::<LoopStackCheckElisionReducer<Self>>::turboshaft_CanCreateNVariables_usize_a9b00(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6.base.base,
            LoopUnrollingAnalyzer::GetLoopOpCount((*this).analyzer_, header),
        ) {
            return false;
        }
        let iter_count = LoopUnrollingAnalyzer::GetIterationCount((*this).analyzer_, header).exact_count();
        let mut loop_body = rt::room!(ZoneSet_const_Block_ptr_BlockCmp);
        LoopUnrollingAnalyzer::GetLoopBody(&raw mut loop_body, (*this).analyzer_, header);
        let _loop_body = rt::guard(&raw mut loop_body);
        (*this).current_loop_header_ = header;
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kUnrolling;
        for _ in 0..iter_count {
            {
                rt::temp!(t_1, ZoneSet_const_Block_ptr_BlockCmp);
                GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_CloneSubGraph_ZoneSet_const_Block_ptr_BlockCmp_ZoneSet_const_Block_ptr_BlockCmp_bool_bool_411_b64ca(&raw mut (*Self::Asm(this)).base_GraphVisitor_55f6, {
                    ZoneSet_const_Block_ptr_BlockCmp::ctor_ZoneSet_const_Block_ptr_BlockCmp_ref(t_1.p(), &raw const loop_body);
                    t_1.live()
                }, /* keep_loop_kinds */ false, false);
            }
            if Self::StopUnrollingIfUnreachable(
                this,
                __Cr_optional_15d95::<*mut Block>::__Cr_new_nullopt_t_f4201(nullopt),
            ) {
                return true;
            }
        }
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kRemoveLoop;
        GraphVisitor::<LoopStackCheckElisionReducer<Self>>::turboshaft_CloneAndInlineBlock_Block_ptr_79d20(
            &raw mut (*Self::Asm(this)).base_GraphVisitor_55f6,
            header,
        );
        (*this).unrolling_ = loop_unrolling_reducer_c2d0_unrolling_status::kNotUnrolling;
        true
    }
}

pub type LoopUnrollingReducer_c2d0_UnrollingStatus = i32;
pub mod loop_unrolling_reducer_c2d0_unrolling_status {
    /// Not currently unrolling a loop.
    pub const kNotUnrolling: i32 = 0;
    /// Currently unrolling a loop.
    pub const kUnrolling: i32 = 1;
    /// We use kRemoveLoop in 2 cases:
    ///   - When unrolling is finished and we are currently emitting the header
    ///     one last time, and should change its final branch into a Goto.
    ///   - We decided to remove a loop and will just emit its header.
    /// Both cases are fairly similar: we are currently emitting a loop header,
    /// and would like to not emit the loop body that follows.
    pub const kRemoveLoop: i32 = 2;
}
