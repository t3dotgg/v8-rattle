// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-compare-combine-unittest.cc

use crate::lib::array::array;
use crate::src::base::logging::check_eq_2;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{OpIndex, V, Word32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::HandleScope;
use crate::src::zone::zone::Zone;
use crate::test_::common::call_tester::CallHelper;
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    CompareWrapper, IntBinopWrapper, RawMachineAssemblerTester, TurboshaftBinop, TurboshaftComparison,
};
use crate::test_::unittests::compiler::turboshaft_compare_combine_unittest::{
    BranchPattern, CombineCompareFloat32, CombineCompareFloat32Vtable, CombineCompareFloat64,
    CombineCompareFloat64Vtable, CombineCompareWord32, CombineCompareWord32Vtable, CombineCompareWord64,
    CombineCompareWord64Vtable, CombineCompares, CombineComparesVtable, GRAPH_SHAPES, GraphShape, INVERT_PATTERNS,
    InvertPattern, LOGIC_OPCODES,
};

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
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 4>,
        compare_ops: array<TurboshaftComparison, 5>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_4_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, inputs: *mut array<u32, 4>) -> u32 {
        rt::local!(compare_results, array<u32, 5>);
        for i in 0..Self::NUM_COMPARES {
            let cmp_lhs = *array::<u32, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<u32, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res = CombineCompareWord32::<4, 4, 5>::eval_compare(
                this as *const CombineCompareWord32<4, 4, 5>,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 5>::index_mut(compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 5>::index_mut(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine = logicw
            .eval(*array::<u32, 5>::index_mut(compare_results, 0), *array::<u32, 5>::index_mut(compare_results, 1));
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..4u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 5>::at_mut(compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let mut first_layer_logic = array::<u32, 2> { __elems: [first_combine, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 2>::index_mut(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 5>::at_mut(compare_results, (2 * i) as usize),
                    *array::<u32, 5>::at_mut(compare_results, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 2>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_res = Self::invert_logic(this, logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::expected_return(this, combine)
        }
    }
}

impl CombineCompares<5, u32, 5, 6> {
    pub const NUM_COMPARES: u32 = 5 + 1;

    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 5>,
        compare_ops: array<TurboshaftComparison, 6>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_5_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn build_graph_5(this: *mut Self, inputs: *mut array<OpIndex, 4>) {
        let mut compares = array::<V<Word32>, 6>::new_2();
        for i in 0..Self::NUM_COMPARES {
            let a = *array::<OpIndex, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let b = *array::<OpIndex, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let cmp = Self::make_compare(this, Self::compare_opcode(this, i), a, b);
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<V<Word32>, 6>::index_mut(&raw mut compares, i as usize) = Self::make_not_compare(this, cmp);
            } else {
                *array::<V<Word32>, 6>::index_mut(&raw mut compares, i as usize) = cmp;
            }
        }
        let first_combine = Self::make_binop(
            this,
            Self::logic_opcode(this, 0),
            *array::<V<Word32>, 6>::index_mut(&raw mut compares, 0),
            *array::<V<Word32>, 6>::index_mut(&raw mut compares, 1),
        );
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::make_not_logic(this, combine);
                }
                combine = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<Word32>, 6>::at_mut(&raw mut compares, (i + 1) as usize),
                    combine,
                );
            }
            Self::generate_return(this, combine);
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let mut first_layer_logic =
                array::<V<Word32>, 3> { __elems: [first_combine, V::<Word32>::new(), V::<Word32>::new()] };
            for i in 1..num_first_layer_logic {
                *array::<V<Word32>, 3>::index_mut(&raw mut first_layer_logic, i as usize) = Self::make_binop(
                    this,
                    Self::logic_opcode(this, i),
                    *array::<V<Word32>, 6>::at_mut(&raw mut compares, (2 * i) as usize),
                    *array::<V<Word32>, 6>::at_mut(&raw mut compares, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::make_not_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_node = *array::<V<Word32>, 3>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_node = Self::make_not_logic(this, logic_node);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                combine = Self::make_binop(this, Self::logic_opcode(this, logic_idx), logic_node, combine);
            }
            Self::generate_return(this, combine);
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, inputs: *mut array<u32, 4>) -> u32 {
        rt::local!(compare_results, array<u32, 6>);
        for i in 0..Self::NUM_COMPARES {
            let cmp_lhs = *array::<u32, 4>::at_mut(inputs, (2 * i % NUM_INPUTS) as usize);
            let cmp_rhs = *array::<u32, 4>::at_mut(inputs, ((2 * i + 1) % NUM_INPUTS) as usize);
            let mut cmpw = CompareWrapper::new(Self::compare_opcode(this, i));
            let cmp_res = CombineCompareWord32::<5, 5, 6>::eval_compare(
                this as *const CombineCompareWord32<5, 5, 6>,
                &raw mut cmpw,
                cmp_lhs,
                cmp_rhs,
            );
            // Invert every other compare, starting with the first.
            if Self::should_invert_compare(this) && i % 1 != 0 {
                *array::<u32, 6>::index_mut(compare_results, i as usize) = Self::invert_compare(this, cmp_res);
            } else {
                *array::<u32, 6>::index_mut(compare_results, i as usize) = cmp_res;
            }
        }
        let mut logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, 0));
        let first_combine = logicw
            .eval(*array::<u32, 6>::index_mut(compare_results, 0), *array::<u32, 6>::index_mut(compare_results, 1));
        if matches!(Self::graph_shape(this), GraphShape::Unbalanced) {
            let mut combine = first_combine;
            for i in 1..5u32 {
                // Invert every other logic operation, beginning with the first.
                if Self::should_invert_logic(this) && i % 1 != 0 {
                    combine = Self::invert_logic(this, combine);
                }
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                combine = logicw.eval(*array::<u32, 6>::at_mut(compare_results, (i + 1) as usize), combine);
            }
            Self::expected_return(this, combine)
        } else {
            let num_first_layer_logic = Self::NUM_COMPARES / 2;
            let mut first_layer_logic = array::<u32, 3> { __elems: [first_combine, 0, 0] };
            for i in 1..num_first_layer_logic {
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, i));
                *array::<u32, 3>::index_mut(&raw mut first_layer_logic, i as usize) = logicw.eval(
                    *array::<u32, 6>::at_mut(compare_results, (2 * i) as usize),
                    *array::<u32, 6>::at_mut(compare_results, (2 * i + 1) as usize),
                );
            }
            let mut combine = first_combine;
            // Invert every other first layer logic operation, beginning with the
            // first.
            if Self::should_invert_logic(this) {
                combine = Self::invert_logic(this, combine);
            }
            for i in 1..num_first_layer_logic {
                let mut logic_res = *array::<u32, 3>::at_mut(&raw mut first_layer_logic, i as usize);
                if Self::should_invert_logic(this) && i % 2 == 0 {
                    logic_res = Self::invert_logic(this, logic_res);
                }
                let logic_idx = num_first_layer_logic + i - 1;
                logicw = IntBinopWrapper::<u32>::new(Self::logic_opcode(this, logic_idx));
                combine = logicw.eval(logic_res, combine);
            }
            Self::expected_return(this, combine)
        }
    }
}

impl CombineCompares<1, f64, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_1_F64_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<1, f32, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_1_F32_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<1, u32, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_1_U32_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<1, usize, 1, 2> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 1>,
        compare_ops: array<TurboshaftComparison, 2>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_1_USIZE_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<2, f64, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_2_F64_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<2, f32, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_2_F32_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<2, u32, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_2_U32_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<2, usize, 2, 3> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 2>,
        compare_ops: array<TurboshaftComparison, 3>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_2_USIZE_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<3, u32, 3, 4> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 3>,
        compare_ops: array<TurboshaftComparison, 4>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_3_U32_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
        }
    }
}

impl CombineCompares<3, usize, 3, 4> {
    #[inline]
    pub unsafe fn new(
        m: *mut RawMachineAssemblerTester<u32>,
        shape: GraphShape,
        invert_pattern: InvertPattern,
        branch_pattern: BranchPattern,
        logic_ops: array<TurboshaftBinop, 3>,
        compare_ops: array<TurboshaftComparison, 4>,
    ) -> Self {
        Self {
            vptr: rt::table!(COMBINE_COMPARES_3_USIZE_VTABLE),
            m,
            graph_shape: shape,
            invert_pattern,
            branch_pattern,
            blocka: std::ptr::null_mut::<Block>(),
            blockb: std::ptr::null_mut::<Block>(),
            logic_ops,
            compare_ops,
            _of: std::marker::PhantomData,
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        type_info: std::ptr::null(),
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
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, u32, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD32_1_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<1, u32, 1, 2>::m(this as *const CombineCompares<1, u32, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<1, u32, 1, 2>::m(this as *const CombineCompares<1, u32, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<1, u32, 1, 2>::m(this as *const CombineCompares<1, u32, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

impl CombineCompareWord32<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, u32, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<2, u32, 2, 3>::m(this as *const CombineCompares<2, u32, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<2, u32, 2, 3>::m(this as *const CombineCompares<2, u32, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<2, u32, 2, 3>::m(this as *const CombineCompares<2, u32, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

impl CombineCompareWord32<3, 3, 4> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 3>,
        p6: array<TurboshaftComparison, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<3, u32, 3, 4>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD32_3_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<3, u32, 3, 4>::m(this as *const CombineCompares<3, u32, 3, 4>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<3, u32, 3, 4>::m(this as *const CombineCompares<3, u32, 3, 4>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<3, u32, 3, 4>::m(this as *const CombineCompares<3, u32, 3, 4>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

impl CombineCompareWord32<4, 4, 5> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 4>,
        p6: array<TurboshaftComparison, 5>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<4, u32, 4, 5>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD32_4_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<4, u32, 4, 5>::m(this as *const CombineCompares<4, u32, 4, 5>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<4, u32, 4, 5>::m(this as *const CombineCompares<4, u32, 4, 5>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<4, u32, 4, 5>::m(this as *const CombineCompares<4, u32, 4, 5>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

impl CombineCompareWord32<5, 5, 6> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 5>,
        p6: array<TurboshaftComparison, 6>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<5, u32, 5, 6>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD32_5_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: u32, rhs: u32) -> u32 {
        (*cmpw).int32_compare(lhs as i32, rhs as i32) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<5, u32, 5, 6>::m(this as *const CombineCompares<5, u32, 5, 6>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<5, u32, 5, 6>::m(this as *const CombineCompares<5, u32, 5, 6>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word32_constant_i32(
            &raw mut (*CombineCompares::<5, u32, 5, 6>::m(this as *const CombineCompares<5, u32, 5, 6>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

pub static COMBINE_COMPARE_WORD32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable::<1, 1, 2> {
            eval_compare: CombineCompareWord32::<1, 1, 2>::eval_compare,
            zero: CombineCompareWord32::<1, 1, 2>::zero,
            one: CombineCompareWord32::<1, 1, 2>::one,
            thirty_two: CombineCompareWord32::<1, 1, 2>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_WORD32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable::<2, 2, 3> {
            eval_compare: CombineCompareWord32::<2, 2, 3>::eval_compare,
            zero: CombineCompareWord32::<2, 2, 3>::zero,
            one: CombineCompareWord32::<2, 2, 3>::one,
            thirty_two: CombineCompareWord32::<2, 2, 3>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_WORD32_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<3, 3, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable::<3, 3, 4> {
            eval_compare: CombineCompareWord32::<3, 3, 4>::eval_compare,
            zero: CombineCompareWord32::<3, 3, 4>::zero,
            one: CombineCompareWord32::<3, 3, 4>::one,
            thirty_two: CombineCompareWord32::<3, 3, 4>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_WORD32_4_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<4, 4, 5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable::<4, 4, 5> {
            eval_compare: CombineCompareWord32::<4, 4, 5>::eval_compare,
            zero: CombineCompareWord32::<4, 4, 5>::zero,
            one: CombineCompareWord32::<4, 4, 5>::one,
            thirty_two: CombineCompareWord32::<4, 4, 5>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_WORD32_5_VTABLE: rt::Const<(rt::VTable<CombineCompareWord32Vtable<5, 5, 6>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord32Vtable::<5, 5, 6> {
            eval_compare: CombineCompareWord32::<5, 5, 6>::eval_compare,
            zero: CombineCompareWord32::<5, 5, 6>::zero,
            one: CombineCompareWord32::<5, 5, 6>::one,
            thirty_two: CombineCompareWord32::<5, 5, 6>::thirty_two,
        },
    },));

impl CombineCompareWord64<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, usize, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD64_1_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<1, usize, 1, 2>::m(this as *const CombineCompares<1, usize, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<1, usize, 1, 2>::m(this as *const CombineCompares<1, usize, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<1, usize, 1, 2>::m(this as *const CombineCompares<1, usize, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

impl CombineCompareWord64<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, usize, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<2, usize, 2, 3>::m(this as *const CombineCompares<2, usize, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<2, usize, 2, 3>::m(this as *const CombineCompares<2, usize, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<2, usize, 2, 3>::m(this as *const CombineCompares<2, usize, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

impl CombineCompareWord64<3, 3, 4> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 3>,
        p6: array<TurboshaftComparison, 4>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<3, usize, 3, 4>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_WORD64_3_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: usize, rhs: usize) -> u32 {
        (*cmpw).int64_compare(lhs as isize, rhs as isize) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<3, usize, 3, 4>::m(this as *const CombineCompares<3, usize, 3, 4>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<3, usize, 3, 4>::m(this as *const CombineCompares<3, usize, 3, 4>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::word64_constant(
            &raw mut (*CombineCompares::<3, usize, 3, 4>::m(this as *const CombineCompares<3, usize, 3, 4>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32,
        )
        .base
    }
}

pub static COMBINE_COMPARE_WORD64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64Vtable::<1, 1, 2> {
            eval_compare: CombineCompareWord64::<1, 1, 2>::eval_compare,
            zero: CombineCompareWord64::<1, 1, 2>::zero,
            one: CombineCompareWord64::<1, 1, 2>::one,
            thirty_two: CombineCompareWord64::<1, 1, 2>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_WORD64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64Vtable::<2, 2, 3> {
            eval_compare: CombineCompareWord64::<2, 2, 3>::eval_compare,
            zero: CombineCompareWord64::<2, 2, 3>::zero,
            one: CombineCompareWord64::<2, 2, 3>::one,
            thirty_two: CombineCompareWord64::<2, 2, 3>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_WORD64_3_VTABLE: rt::Const<(rt::VTable<CombineCompareWord64Vtable<3, 3, 4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareWord64Vtable::<3, 3, 4> {
            eval_compare: CombineCompareWord64::<3, 3, 4>::eval_compare,
            zero: CombineCompareWord64::<3, 3, 4>::zero,
            one: CombineCompareWord64::<3, 3, 4>::one,
            thirty_two: CombineCompareWord64::<3, 3, 4>::thirty_two,
        },
    },));

impl CombineCompareFloat32<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, f32, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_FLOAT32_1_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        (*cmpw).float32_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
            &raw mut (*CombineCompares::<1, f32, 1, 2>::m(this as *const CombineCompares<1, f32, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
            &raw mut (*CombineCompares::<1, f32, 1, 2>::m(this as *const CombineCompares<1, f32, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
            &raw mut (*CombineCompares::<1, f32, 1, 2>::m(this as *const CombineCompares<1, f32, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32.0f64 as f32,
        )
        .base
    }
}

impl CombineCompareFloat32<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, f32, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_FLOAT32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f32, rhs: f32) -> u32 {
        (*cmpw).float32_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
            &raw mut (*CombineCompares::<2, f32, 2, 3>::m(this as *const CombineCompares<2, f32, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
            &raw mut (*CombineCompares::<2, f32, 2, 3>::m(this as *const CombineCompares<2, f32, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1.0f64 as f32,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float32_constant_f32(
            &raw mut (*CombineCompares::<2, f32, 2, 3>::m(this as *const CombineCompares<2, f32, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32.0f64 as f32,
        )
        .base
    }
}

pub static COMBINE_COMPARE_FLOAT32_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat32Vtable::<1, 1, 2> {
            eval_compare: CombineCompareFloat32::<1, 1, 2>::eval_compare,
            zero: CombineCompareFloat32::<1, 1, 2>::zero,
            one: CombineCompareFloat32::<1, 1, 2>::one,
            thirty_two: CombineCompareFloat32::<1, 1, 2>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_FLOAT32_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat32Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat32Vtable::<2, 2, 3> {
            eval_compare: CombineCompareFloat32::<2, 2, 3>::eval_compare,
            zero: CombineCompareFloat32::<2, 2, 3>::zero,
            one: CombineCompareFloat32::<2, 2, 3>::one,
            thirty_two: CombineCompareFloat32::<2, 2, 3>::thirty_two,
        },
    },));

impl CombineCompareFloat64<1, 1, 2> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 1>,
        p6: array<TurboshaftComparison, 2>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<1, f64, 1, 2>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_FLOAT64_1_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        (*cmpw).float64_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
            &raw mut (*CombineCompares::<1, f64, 1, 2>::m(this as *const CombineCompares<1, f64, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
            &raw mut (*CombineCompares::<1, f64, 1, 2>::m(this as *const CombineCompares<1, f64, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
            &raw mut (*CombineCompares::<1, f64, 1, 2>::m(this as *const CombineCompares<1, f64, 1, 2>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32.0,
        )
        .base
    }
}

impl CombineCompareFloat64<2, 2, 3> {
    #[inline]
    pub unsafe fn new(
        p1: *mut RawMachineAssemblerTester<u32>,
        p2: GraphShape,
        p3: InvertPattern,
        p4: BranchPattern,
        p5: array<TurboshaftBinop, 2>,
        p6: array<TurboshaftComparison, 3>,
    ) -> Self {
        let mut this = Self { base: CombineCompares::<2, f64, 2, 3>::new(p1, p2, p3, p4, p5, p6) };
        this.base.vptr = rt::table!(COMBINE_COMPARE_FLOAT64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn eval_compare(this: *const Self, cmpw: *mut CompareWrapper, lhs: f64, rhs: f64) -> u32 {
        (*cmpw).float64_compare(lhs, rhs) as u32
    }

    #[inline]
    pub unsafe fn zero(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
            &raw mut (*CombineCompares::<2, f64, 2, 3>::m(this as *const CombineCompares<2, f64, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            0.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn one(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
            &raw mut (*CombineCompares::<2, f64, 2, 3>::m(this as *const CombineCompares<2, f64, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            1.0,
        )
        .base
    }

    #[inline]
    pub unsafe fn thirty_two(this: *const Self) -> OpIndex {
        AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::float64_constant_f64(
            &raw mut (*CombineCompares::<2, f64, 2, 3>::m(this as *const CombineCompares<2, f64, 2, 3>))
                .base_assembler
                .base_reducer_stack
                as *mut AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
            32.0,
        )
        .base
    }
}

pub static COMBINE_COMPARE_FLOAT64_1_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64Vtable<1, 1, 2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat64Vtable::<1, 1, 2> {
            eval_compare: CombineCompareFloat64::<1, 1, 2>::eval_compare,
            zero: CombineCompareFloat64::<1, 1, 2>::zero,
            one: CombineCompareFloat64::<1, 1, 2>::one,
            thirty_two: CombineCompareFloat64::<1, 1, 2>::thirty_two,
        },
    },));

pub static COMBINE_COMPARE_FLOAT64_2_VTABLE: rt::Const<(rt::VTable<CombineCompareFloat64Vtable<2, 2, 3>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CombineCompareFloat64Vtable::<2, 2, 3> {
            eval_compare: CombineCompareFloat64::<2, 2, 3>::eval_compare,
            zero: CombineCompareFloat64::<2, 2, 3>::zero,
            one: CombineCompareFloat64::<2, 2, 3>::one,
            thirty_two: CombineCompareFloat64::<2, 2, 3>::thirty_two,
        },
    },));

pub unsafe fn combine_compare_logic3_zero_combine_compare_word32(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<u32>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 3);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                RawMachineAssemblerTester::<u32>::parameter(m, 0),
                                RawMachineAssemblerTester::<u32>::parameter(m, 1),
                                CombineCompareWord32::<3, 3, 4>::zero(&raw const gen_),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<3, u32, 3, 4>::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares<3, u32, 3, 4>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [a, b, 0, a] };
                                let expected = CombineCompares::<3, u32, 3, 4>::expected::<CombineCompareWord32<3, 3, 4>>(
                                    &raw mut gen_ as *mut CombineCompares<3, u32, 3, 4>,
                                    &raw mut call_inputs,
                                );
                                let actual =
                                    CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_zero_combine_compare_word64(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<usize>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 3);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3Zero".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                RawMachineAssemblerTester::<u32>::parameter(m, 0),
                                RawMachineAssemblerTester::<u32>::parameter(m, 1),
                                CombineCompareWord64::<3, 3, 4>::zero(&raw const gen_),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<3, usize, 3, 4>::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares<3, usize, 3, 4>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [a, b, 0, a] };
                                let expected =
                                    CombineCompares::<3, usize, 3, 4>::expected::<CombineCompareWord64<3, 3, 4>>(
                                        &raw mut gen_ as *mut CombineCompares<3, usize, 3, 4>,
                                        &raw mut call_inputs,
                                    );
                                let actual = CallHelper::<u32>::call_8::<usize, usize, usize>(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_one_combine_compare_word32(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<u32>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 4);
    let cmp1 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 0);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                CombineCompareWord32::<3, 3, 4>::one(&raw const gen_),
                                RawMachineAssemblerTester::<u32>::parameter(m, 1),
                                RawMachineAssemblerTester::<u32>::parameter(m, 2),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<3, u32, 3, 4>::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares<3, u32, 3, 4>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [1, b, b, a] };
                                let expected = CombineCompares::<3, u32, 3, 4>::expected::<CombineCompareWord32<3, 3, 4>>(
                                    &raw mut gen_ as *mut CombineCompares<3, u32, 3, 4>,
                                    &raw mut call_inputs,
                                );
                                let actual =
                                    CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_one_combine_compare_word64(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<usize>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 4);
    let cmp1 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 1);
    let cmp2 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 0);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone = Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3One".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                CombineCompareWord64::<3, 3, 4>::one(&raw const gen_),
                                RawMachineAssemblerTester::<u32>::parameter(m, 1),
                                RawMachineAssemblerTester::<u32>::parameter(m, 2),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<3, usize, 3, 4>::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares<3, usize, 3, 4>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [1, b, b, a] };
                                let expected =
                                    CombineCompares::<3, usize, 3, 4>::expected::<CombineCompareWord64<3, 3, 4>>(
                                        &raw mut gen_ as *mut CombineCompares<3, usize, 3, 4>,
                                        &raw mut call_inputs,
                                    );
                                let actual = CallHelper::<u32>::call_8::<usize, usize, usize>(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_thirty_two_combine_compare_word32(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 6>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<u32>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 3);
    let cmp2 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 6>::index(cmp_opcodes, 4);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone =
                                Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3ThirtyTwo".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                RawMachineAssemblerTester::<u32>::parameter(m, 0),
                                CombineCompareWord32::<3, 3, 4>::thirty_two(&raw const gen_),
                                RawMachineAssemblerTester::<u32>::parameter(m, 2),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<3, u32, 3, 4>::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares<3, u32, 3, 4>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<u32, 4> { __elems: [a, 32, b, a] };
                                let expected = CombineCompares::<3, u32, 3, 4>::expected::<CombineCompareWord32<3, 3, 4>>(
                                    &raw mut gen_ as *mut CombineCompares<3, u32, 3, 4>,
                                    &raw mut call_inputs,
                                );
                                let actual =
                                    CallHelper::<u32>::call_8::<u32, u32, u32>(m as *mut CallHelper<u32>, a, b, b, a);
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}

pub unsafe fn combine_compare_logic3_thirty_two_combine_compare_word64(
    isolate: *mut Isolate,
    cmp_opcodes: *const array<TurboshaftComparison, 5>,
    input_type: Option<unsafe fn() -> MachineType>,
    input_vector: *const ConstVector<usize>,
) {
    let branch_pattern = BranchPattern::None;
    let cmp0 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 0);
    let cmp1 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 3);
    let cmp2 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 2);
    let cmp3 = *array::<TurboshaftComparison, 5>::index(cmp_opcodes, 4);
    let compare_ops = array::<TurboshaftComparison, 4> { __elems: [cmp0, cmp1, cmp2, cmp3] };
    for logic0 in rt::values_in(LOGIC_OPCODES.p()) {
        for logic1 in rt::values_in(LOGIC_OPCODES.p()) {
            for logic2 in rt::values_in(LOGIC_OPCODES.p()) {
                for shape in rt::values_in(GRAPH_SHAPES.p()) {
                    for invert_pattern in rt::values_in(INVERT_PATTERNS.p()) {
                        let _scope = rt::scoped(HandleScope::new(isolate));
                        rt::object!(
                            zone =
                                Zone::construct(Isolate::allocator(isolate), c"CombineCompareLogic3ThirtyTwo".as_ptr())
                        );
                        rt::object!(
                            m = RawMachineAssemblerTester::<u32>::construct_machine_type(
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
                            __elems: [
                                RawMachineAssemblerTester::<u32>::parameter(m, 0),
                                CombineCompareWord64::<3, 3, 4>::thirty_two(&raw const gen_),
                                RawMachineAssemblerTester::<u32>::parameter(m, 2),
                                RawMachineAssemblerTester::<u32>::parameter(m, 3),
                            ],
                        };
                        CombineCompares::<3, usize, 3, 4>::build_graph::<{ NUM_COMPARES_3 }>(
                            &raw mut gen_ as *mut CombineCompares<3, usize, 3, 4>,
                            &raw mut inputs,
                        );
                        for a in rt::values((*input_vector).begin(), (*input_vector).end()) {
                            for b in rt::values((*input_vector).begin(), (*input_vector).end()) {
                                let mut call_inputs = array::<usize, 4> { __elems: [a, 32, b, a] };
                                let expected =
                                    CombineCompares::<3, usize, 3, 4>::expected::<CombineCompareWord64<3, 3, 4>>(
                                        &raw mut gen_ as *mut CombineCompares<3, usize, 3, 4>,
                                        &raw mut call_inputs,
                                    );
                                let actual = CallHelper::<u32>::call_8::<usize, usize, usize>(
                                    m as *mut CallHelper<u32>,
                                    a,
                                    b,
                                    b,
                                    a,
                                );
                                check_eq_2!(expected, actual, c"expected == actual");
                            }
                        }
                    }
                }
            }
        }
    }
}
