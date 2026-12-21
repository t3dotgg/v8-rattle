// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::array::array;
use crate::src::base::logging::check_eq;
use crate::src::base::vector::Vector;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    CompareWrapper, IntBinopWrapper, RawMachineAssemblerTester, TurboshaftBinop, TurboshaftComparison,
};
use crate::test_::unittests::compiler::turboshaft_compare_combine_unittest::{
    BranchPattern, CombineCompareFloat32, CombineCompareFloat32Vtable, CombineCompareFloat64,
    CombineCompareFloat64Vtable, CombineCompareWord32, CombineCompareWord32Vtable, CombineCompareWord64,
    CombineCompareWord64Vtable, CombineCompares, CombineComparesVtable, GRAPH_SHAPES, GraphShape, INVERT_PATTERNS,
    InvertPattern, LOGIC_OPCODES,
};
use rt::{Place as _, Ptr, Text as _};

pub const NUM_INPUTS: u32 = 4;

pub const NUM_COMPARES_1: u32 = 1 + 1;

pub const NUM_COMPARES_2: u32 = 2 + 1;

pub const NUM_COMPARES_3: u32 = 3 + 1;

impl CombineCompares<4, u32, 4, 5> {
    pub const NUM_COMPARES: u32 = 4 + 1;

    // a       b    c       d    a        b       NumInputs = 4
    // |       |    |       |    |        |
    // |       |    |       |    |        |
    // -> cmp <-    -> cmp <-    -> cmp <-        NumCompares = 3
    //     |            |            |
    //     --> logic <--             |            ---------
    //           |                   |            NumLogic = 2
    //           ------> logic <-----             ---------

    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 4>,
        compare_ops: array<TurboshaftComparison, 5>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_4_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, inputs: Ptr<array<u32, 4>>) -> u32 {
        rt::local!(compare_results, array<u32, 5>);
        for i in 0..Self::NUM_COMPARES {
            let cmp_lhs = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let cmp_rhs = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(self.compare_opcode(i));
            let cmp_res = self.p().cast::<CombineCompareWord32<4, 4, 5>>().eval_compare(cmpw.p(), cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compare_results.index_mut(i as usize).m() = self.invert_compare(cmp_res);
            } else {
                *compare_results.index_mut(i as usize).m() = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(0));
        let first_combine = logicw.eval(*compare_results.index_mut(0), *compare_results.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..4u32 {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.invert_logic(combine);
                }
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                combine = logicw.eval(*compare_results.at_mut((i + 1) as usize), combine);
            }
            self.expected_return(combine)
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let first_layer_logic = array::<u32, 2> { __elems: [first_combine, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                *first_layer_logic.index_mut(i as usize).m() = logicw
                    .eval(*compare_results.at_mut((2 * i) as usize), *compare_results.at_mut((2 * i + 1) as usize));
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.invert_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_res = self.invert_logic(logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            self.expected_return(combine)
        }
    }
}

impl CombineCompares<5, u32, 5, 6> {
    pub const NUM_COMPARES: u32 = 5 + 1;

    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 5>,
        compare_ops: array<TurboshaftComparison, 6>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_5_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn build_graph_5(&self, inputs: Ptr<array<OpIndex, 4>>) {
        let compares = array::<V<Word32>, 6>::new_2();
        for i in 0..Self::NUM_COMPARES {
            let a = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let b = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let cmp = self.make_compare(self.compare_opcode(i), a, b);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compares.index_mut(i as usize).m() = self.make_not_compare(cmp);
            } else {
                *compares.index_mut(i as usize).m() = cmp;
            }
        }
        let first_combine = self.make_binop(self.logic_opcode(0), *compares.index_mut(0), *compares.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.make_not_logic(combine);
                }
                combine = self.make_binop(self.logic_opcode(i), *compares.at_mut((i + 1) as usize), combine);
            }
            self.generate_return(combine);
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let first_layer_logic =
                array::<V<Word32>, 3> { __elems: [first_combine, V::<Word32>::new(), V::<Word32>::new()] };
            for i in 1..num_first_layer_logic {
                *first_layer_logic.index_mut(i as usize).m() = self.make_binop(
                    self.logic_opcode(i),
                    *compares.at_mut((2 * i) as usize),
                    *compares.at_mut((2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.make_not_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_node = self.make_not_logic(logic_node);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                combine = self.make_binop(self.logic_opcode(logic_idx), logic_node, combine);
            }
            self.generate_return(combine);
        }
    }

    #[inline]
    pub unsafe fn expected(&self, inputs: Ptr<array<u32, 4>>) -> u32 {
        rt::local!(compare_results, array<u32, 6>);
        for i in 0..Self::NUM_COMPARES {
            let cmp_lhs = *inputs.at_mut((2u32.wrapping_mul(i) % NUM_INPUTS) as usize);
            let cmp_rhs = *inputs.at_mut((2u32.wrapping_mul(i).wrapping_add(1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(self.compare_opcode(i));
            let cmp_res = self.p().cast::<CombineCompareWord32<5, 5, 6>>().eval_compare(cmpw.p(), cmp_lhs, cmp_rhs);
            // Invert every other compare, starting with the first.
            if self.should_invert_compare() && i % 1 != 0 {
                *compare_results.index_mut(i as usize).m() = self.invert_compare(cmp_res);
            } else {
                *compare_results.index_mut(i as usize).m() = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(0));
        let first_combine = logicw.eval(*compare_results.index_mut(0), *compare_results.index_mut(1));
        if matches!(self.graph_shape(), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if self.should_invert_logic() && i % 1 != 0 {
                    combine = self.invert_logic(combine);
                }
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                combine = logicw.eval(*compare_results.at_mut((i + 1) as usize), combine);
            }
            self.expected_return(combine)
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let first_layer_logic = array::<u32, 3> { __elems: [first_combine, 0, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(i));
                *first_layer_logic.index_mut(i as usize).m() = logicw
                    .eval(*compare_results.at_mut((2 * i) as usize), *compare_results.at_mut((2 * i + 1) as usize));
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if self.should_invert_logic() {
                combine = self.invert_logic(combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *first_layer_logic.at_mut(i as usize);
                if self.should_invert_logic() && i % 2 == 0 {
                    logic_res = self.invert_logic(logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(self.logic_opcode(logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            self.expected_return(combine)
        }
    }
}

impl CombineCompares<1, f64, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_1_F64_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<1, f32, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_1_F32_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<1, u32, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_1_U32_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<1, usize, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_1_USIZE_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<2, f64, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_2_F64_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<2, f32, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_2_F32_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<2, u32, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_2_U32_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<2, usize, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_2_USIZE_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<3, u32, 3, 4> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 3>,
        compare_ops: array<TurboshaftComparison, 4>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_3_U32_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

impl CombineCompares<3, usize, 3, 4> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<RawMachineAssemblerTester<u32>>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 3>,
        compare_ops: array<TurboshaftComparison, 4>,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(COMBINE_COMPARES_3_USIZE_VTABLE)),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: Ptr::null(),
            blockb: Ptr::null(),
            logic_ops,
            compare_ops,
            _of: PhantomData,
        }
    }
}

// Given GRAPH_SHAPES and INVERT_PATTERNS, defined above, the graphs produced by
// the test framework, with four compares, are illustrated below. In the cases
// where we insert a branch, this takes the final logic node as the input.

// Balanced - NoInvert
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           ---------> logic <--------

// Balanced - InvertCompare
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           |                         |
//           ---------> logic <--------

// Balanced - InvertCompareDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//           |                         |
//           ---------> logic <--------

// Balanced - InvertLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           ---------> logic <--------

// Balanced - InvertLogicDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           |                         |
//          not                        |
//           ---------> logic <--------

// Balanced - InvertCompareAndLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             --> logic <--
//           |                         |
//          not                        |
//           ---------> logic <--------

// Unbalanced - NoInvert
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//            --------> logic <--             |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertCompare
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//            --------> logic <--             |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertCompareDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//            --------> logic <--             |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//          not                  |            |
//            --------> logic <--             |
//                        |                   |
//                       not                  |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertLogicDouble
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//          not                  |            |
//           |                   |            |
//          not                  |            |
//            --------> logic <--             |
//                        |                   |
//                       not                  |
//                        |                   |
//                       not                  |
//                        |                   |
//                         -----> logic <-----

// Unbalanced - InvertCompareAndLogic
// a       b    c       d    a        b   c       d
// |       |    |       |    |        |   |       |
// |       |    |       |    |        |   |       |
// -> cmp <-    -> cmp <-    -> cmp <-    -> cmp <-
//     |            |            |            |
//    not           |           not           |
//     |            |            |            |
//     --> logic <--             |            |
//           |                   |            |
//          not                  |            |
//            --------> logic <--             |
//                        |                   |
//                       not                  |
//                        |                   |
//                         -----> logic <-----

pub static COMBINE_COMPARES_1_F64_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<1, f64, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<1, f64, 1, 2> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_1_F32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<1, f32, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<1, f32, 1, 2> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_1_U32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<1, u32, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<1, u32, 1, 2> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_1_USIZE_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<1, usize, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<1, usize, 1, 2> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_2_F64_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<2, f64, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<2, f64, 2, 3> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_2_F32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<2, f32, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<2, f32, 2, 3> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_2_U32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<2, u32, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<2, u32, 2, 3> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_2_USIZE_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<2, usize, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<2, usize, 2, 3> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_3_U32_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<3, u32, 3, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<3, u32, 3, 4> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_3_USIZE_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<3, usize, 3, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<3, usize, 3, 4> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_4_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<4, u32, 4, 5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<4, u32, 4, 5> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

pub static COMBINE_COMPARES_5_VTABLE: rt::Const<(rt::VTable<CombineComparesVtable<5, u32, 5, 6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineComparesVtable::<5, u32, 5, 6> {
            eval_compare: |p0, p1, p2, p3| rt::pure_virtual(),
            zero: |p0| rt::pure_virtual(),
            one: |p0| rt::pure_virtual(),
            thirty_two: |p0| rt::pure_virtual(),
        },
    },));

impl CombineCompareWord32<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, u32, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD32_1_VTABLE));
        this
    }
}

impl CombineCompareWord32<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, u32, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD32_2_VTABLE));
        this
    }
}

impl CombineCompareWord32<3, 3, 4> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 3>,
        p6: array<TurboshaftComparison, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<3, u32, 3, 4>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD32_3_VTABLE));
        this
    }
}

impl CombineCompareWord32<4, 4, 5> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 4>,
        p6: array<TurboshaftComparison, 5>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<4, u32, 4, 5>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD32_4_VTABLE));
        this
    }
}

impl CombineCompareWord32<5, 5, 6> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 5>,
        p6: array<TurboshaftComparison, 6>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<5, u32, 5, 6>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD32_5_VTABLE));
        this
    }
}

pub static COMBINE_COMPARE_WORD32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord32Vtable::<1, 1, 2> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_WORD32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord32Vtable::<2, 2, 3> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_WORD32_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<3, 3, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord32Vtable::<3, 3, 4> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_WORD32_4_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<4, 4, 5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord32Vtable::<4, 4, 5> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_WORD32_5_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<5, 5, 6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord32Vtable::<5, 5, 6> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

impl CombineCompareWord64<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, usize, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD64_1_VTABLE));
        this
    }
}

impl CombineCompareWord64<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, usize, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD64_2_VTABLE));
        this
    }
}

impl CombineCompareWord64<3, 3, 4> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 3>,
        p6: array<TurboshaftComparison, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<3, usize, 3, 4>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_WORD64_3_VTABLE));
        this
    }
}

pub static COMBINE_COMPARE_WORD64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord64Vtable::<1, 1, 2> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_WORD64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord64Vtable::<2, 2, 3> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_WORD64_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable<3, 3, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareWord64Vtable::<3, 3, 4> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

impl CombineCompareFloat32<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, f32, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_FLOAT32_1_VTABLE));
        this
    }
}

impl CombineCompareFloat32<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, f32, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_FLOAT32_2_VTABLE));
        this
    }
}

pub static COMBINE_COMPARE_FLOAT32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareFloat32Vtable::<1, 1, 2> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_FLOAT32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareFloat32Vtable::<2, 2, 3> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

impl CombineCompareFloat64<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, f64, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_FLOAT64_1_VTABLE));
        this
    }
}

impl CombineCompareFloat64<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<RawMachineAssemblerTester<u32>>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, f64, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.vptr = Ptr::new(rt::table!(COMBINE_COMPARE_FLOAT64_2_VTABLE));
        this
    }
}

pub static COMBINE_COMPARE_FLOAT64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareFloat64Vtable::<1, 1, 2> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub static COMBINE_COMPARE_FLOAT64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CombineCompareFloat64Vtable::<2, 2, 3> {
            eval_compare: |p0, p1, p2, p3| unsafe { (*p0).eval_compare(Ptr::new(p1), p2, p3) },
            zero: |p0| unsafe { (*p0).zero() },
            one: |p0| unsafe { (*p0).one() },
            thirty_two: |p0| unsafe { (*p0).thirty_two() },
        },
    },));

pub unsafe fn combine_compare_logic3_zero_combine_compare_word32(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, 6>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<u32>>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(0);
    let cmp1 = *cmp_opcodes.index(1);
    let cmp2 = *cmp_opcodes.index(2);
    let cmp3 = *cmp_opcodes.index(3);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic3Zero".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32::<3, 3, 4>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [m.parameter(0), m.parameter(1), gen_.zero(), m.parameter(3)],
                        };
                        gen_.build_graph::<{ NUM_COMPARES_3 }>(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [a, b, 0, a] };
                                let expected = gen_.expected::<CombineCompareWord32<3, 3, 4>>(call_inputs.p());
                                let actual = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_zero_combine_compare_word64(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, 5>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<usize>>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(0);
    let cmp1 = *cmp_opcodes.index(1);
    let cmp2 = *cmp_opcodes.index(2);
    let cmp3 = *cmp_opcodes.index(3);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic3Zero".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64::<3, 3, 4>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [m.parameter(0), m.parameter(1), gen_.zero(), m.parameter(3)],
                        };
                        gen_.build_graph::<{ NUM_COMPARES_3 }>(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [a, b, 0, a] };
                                let expected = gen_.expected::<CombineCompareWord64<3, 3, 4>>(call_inputs.p());
                                let actual = m.call_with_4_args::<usize, usize, usize, usize, usize, usize>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_one_combine_compare_word32(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, 6>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<u32>>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(4);
    let cmp1 = *cmp_opcodes.index(1);
    let cmp2 = *cmp_opcodes.index(2);
    let cmp3 = *cmp_opcodes.index(0);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic3One".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32::<3, 3, 4>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [gen_.one(), m.parameter(1), m.parameter(2), m.parameter(3)],
                        };
                        gen_.build_graph::<{ NUM_COMPARES_3 }>(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [1, b, b, a] };
                                let expected = gen_.expected::<CombineCompareWord32<3, 3, 4>>(call_inputs.p());
                                let actual = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_one_combine_compare_word64(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, 5>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<usize>>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(4);
    let cmp1 = *cmp_opcodes.index(1);
    let cmp2 = *cmp_opcodes.index(2);
    let cmp3 = *cmp_opcodes.index(0);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic3One".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64::<3, 3, 4>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [gen_.one(), m.parameter(1), m.parameter(2), m.parameter(3)],
                        };
                        gen_.build_graph::<{ NUM_COMPARES_3 }>(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [1, b, b, a] };
                                let expected = gen_.expected::<CombineCompareWord64<3, 3, 4>>(call_inputs.p());
                                let actual = m.call_with_4_args::<usize, usize, usize, usize, usize, usize>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_thirty_two_combine_compare_word32(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, 6>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<u32>>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(0);
    let cmp1 = *cmp_opcodes.index(3);
    let cmp2 = *cmp_opcodes.index(2);
    let cmp3 = *cmp_opcodes.index(4);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic3ThirtyTwo".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord32::<3, 3, 4>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [m.parameter(0), gen_.thirty_two(), m.parameter(2), m.parameter(3)],
                        };
                        gen_.build_graph::<{ NUM_COMPARES_3 }>(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [a, 32, b, a] };
                                let expected = gen_.expected::<CombineCompareWord32<3, 3, 4>>(call_inputs.p());
                                let actual = m.call_with_4_args::<u32, u32, u32, u32, u32, u32>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_thirty_two_combine_compare_word64(
    isolate: Ptr<Isolate>,
    cmp_opcodes: Ptr<array<TurboshaftComparison, 5>>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: Ptr<Vector<usize>>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *cmp_opcodes.index(0);
    let cmp1 = *cmp_opcodes.index(3);
    let cmp2 = *cmp_opcodes.index(2);
    let cmp3 = *cmp_opcodes.index(4);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(zone = Zone::construct(isolate.allocator(), c"CombineCompareLogic3ThirtyTwo".p()));
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_with_4_args(
                                isolate,
                                zone,
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)(),
                                rt::known(input_type)()
                            )
                        );
                        let logic_ops = array::<TurboshaftBinop, 3> { __elems: [logic0, logic1, logic2] };
                        let mut gen_ = CombineCompareWord64::<3, 3, 4>::new(
                            m,
                            shape,
                            invert_pattern,
                            branch_pattern,
                            logic_ops,
                            compare_ops,
                        );
                        let mut inputs = array::<OpIndex, 4> {
                            __elems: [m.parameter(0), gen_.thirty_two(), m.parameter(2), m.parameter(3)],
                        };
                        gen_.build_graph::<{ NUM_COMPARES_3 }>(inputs.p());
                        for a in rt::values(input_vector.begin(), input_vector.end()) {
                            for b in rt::values(input_vector.begin(), input_vector.end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [a, 32, b, a] };
                                let expected = gen_.expected::<CombineCompareWord64<3, 3, 4>>(call_inputs.p());
                                let actual = m.call_with_4_args::<usize, usize, usize, usize, usize, usize>(a, b, b, a);
                                check_eq!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}
