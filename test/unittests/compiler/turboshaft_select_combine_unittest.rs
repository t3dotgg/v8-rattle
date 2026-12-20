// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-select-combine-unittest.cc

use crate::lib::memory::{
    UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest,
    UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq_2, check_eq_3};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, OpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{Operation, SelectOp, SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq, check_float_eq};
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    BufferedRawMachineAssemblerTester, CompareWrapper, IntBinopWrapper, Return, TurboshaftBinop, TurboshaftComparison,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::AssemblerLoadStoreSimplificationReducer_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GraphConfig {
    OneUse,
    TwoUsesOneBlock,
    TwoUsesTwoBlocks,
}

pub static GRAPH_CONFIGS: rt::Const<[GraphConfig; 3]> =
    rt::Const::new([GraphConfig::OneUse, GraphConfig::TwoUsesOneBlock, GraphConfig::TwoUsesTwoBlocks]);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SelectOperator {
    Word32,
    Word64,
    Float32,
    Float64,
}

pub unsafe fn select_is_supported(op: SelectOperator) -> bool {
    // SupportedOperations::Initialize is usually called by the Turboshaft
    // Assembler, but some tests use this function before having created an
    // Assembler, so we manually call it here to make sure that the
    // SupportedOperations list is indeed initialized.
    SupportedOperations::initialize();
    match op {
        SelectOperator::Word32 => SupportedOperations::word32_select(),
        SelectOperator::Word64 => SupportedOperations::word64_select(),
        SelectOperator::Float32 => SupportedOperations::float32_select(),
        SelectOperator::Float64 => SupportedOperations::float64_select(),
    }
}

// OneUse:
// (bin_res = binop lhs, rhs)
// (return (select (compare bin_res, zero, cond), tval, fval))
//
// TwoUsesOneBlock:
// (bin_res = binop lhs, rhs)
// (return (add (select (compare bin_res, zero, cond), tval, fval), bin_res))
//
// TwoUsesTwoBlocks:
// Same as above, but the final addition is conditionally executed in a
// different block.
// (bin_res = binop lhs, rhs)
// (select_res = (select (compare bin_res, zero, cond), tval, fval))
// (select_res >= tval)
//   ? (return select_res)
//   : (return (add select_res, bin_res))

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGenVtable<CondType, ResultType> {
    pub vptr: *const rt::Table,
    pub m: *mut BufferedRawMachineAssemblerTester<ResultType>,
    pub config: GraphConfig,
    pub cmpw: CompareWrapper,
    pub binw: IntBinopWrapper<CondType>,
    pub bin_node: OpIndex,
    pub select: OpIndex,
    pub select_op: SelectOperator,
    pub blocka: *mut Block,
    pub blockb: *mut Block,
    pub _of: std::marker::PhantomData<(CondType, ResultType)>,
}

impl ConditionalSelectGenVtable<u32, f64> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_F64_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: f64, fval: f64) -> f64 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f64 = if UInt32ConditionalSelectGen::<f64>::is32(this as *const UInt32ConditionalSelectGen<f64>) {
            if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res += bin_node_res as f64;
        }
        res
    }
}

impl ConditionalSelectGenVtable<u32, f32> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_F32_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: f32, fval: f32) -> f32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f32 = if UInt32ConditionalSelectGen::<f32>::is32(this as *const UInt32ConditionalSelectGen<f32>) {
            if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res += bin_node_res as f32;
        }
        res
    }
}

impl ConditionalSelectGenVtable<u32, u32> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_U32_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: u32, fval: u32) -> u32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: u32 = if UInt32ConditionalSelectGen::<u32>::is32(this as *const UInt32ConditionalSelectGen<u32>) {
            if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl ConditionalSelectGenVtable<u32, usize> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<u32>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: u32, rhs: u32, tval: usize, fval: usize) -> usize {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: usize =
            if UInt32ConditionalSelectGen::<usize>::is32(this as *const UInt32ConditionalSelectGen<usize>) {
                if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
            } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
                tval
            } else {
                fval
            };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res as usize);
        }
        res
    }
}

impl ConditionalSelectGenVtable<usize, f64> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f64>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: f64, fval: f64) -> f64 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f64 = if UInt64ConditionalSelectGen::<f64>::is32(this as *const UInt64ConditionalSelectGen<f64>) {
            if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res += bin_node_res as f64;
        }
        res
    }
}

impl ConditionalSelectGenVtable<usize, f32> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<f32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: f32, fval: f32) -> f32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: f32 = if UInt64ConditionalSelectGen::<f32>::is32(this as *const UInt64ConditionalSelectGen<f32>) {
            if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res += bin_node_res as f32;
        }
        res
    }
}

impl ConditionalSelectGenVtable<usize, u32> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<u32>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: u32, fval: u32) -> u32 {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: u32 = if UInt64ConditionalSelectGen::<u32>::is32(this as *const UInt64ConditionalSelectGen<u32>) {
            if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res as u32);
        }
        res
    }
}

impl ConditionalSelectGenVtable<usize, usize> {
    #[inline]
    pub unsafe fn new(
        m: *mut BufferedRawMachineAssemblerTester<usize>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: &raw const CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE.0.0.slots as *const rt::Table,
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::<usize>::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            blockb: AssemblerLoadStoreSimplificationReducer_2::new_block(&raw mut (*m).base.base_assembler),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(this: *mut Self, lhs: usize, rhs: usize, tval: usize, fval: usize) -> usize {
        let bin_node_res = (*Self::binw(this)).eval(lhs, rhs);
        let mut res: usize =
            if UInt64ConditionalSelectGen::<usize>::is32(this as *const UInt64ConditionalSelectGen<usize>) {
                if (*Self::cmpw(this)).int32_compare(bin_node_res as i32, 0) { tval } else { fval }
            } else if (*Self::cmpw(this)).int64_compare(bin_node_res as isize, 0) {
                tval
            } else {
                fval
            };
        if matches!(Self::config(this), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(Self::config(this), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl<CondType: Copy, ResultType: Copy> ConditionalSelectGenVtable<CondType, ResultType> {
    #[inline]
    pub unsafe fn build_graph<T: Copy>(
        this: *mut Self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) where
        T: Is32 + AddBinopUse,
        BufferedRawMachineAssemblerTester<ResultType>: Return,
    {
        Self::compare_and_select::<T>(this, select_op, lhs, rhs, tval, fval);
        match Self::config(this) {
            GraphConfig::OneUse => {
                <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(Self::m(this), Self::select(this));
            }
            GraphConfig::TwoUsesOneBlock => {
                <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(
                    Self::m(this),
                    <T as AddBinopUse>::add_binop_use(this as *mut T),
                );
            }
            GraphConfig::TwoUsesTwoBlocks => {
                <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(
                    Self::m(this),
                    Self::add_branch_and_use::<T>(this),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn compare_and_select<T: Copy>(
        this: *mut Self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) where
        T: Is32,
    {
        let zero: OpIndex = if <T as Is32>::is32(this as *const T) {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word32_constant_i32(&raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word64_constant(&raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, 0).base
        };
        (*this).bin_node = (*Self::binw(this)).make_node(&raw mut (*Self::m(this)).base.base_assembler, lhs, rhs);
        let cond = (*Self::cmpw(this))
            .make_node(&raw mut (*Self::m(this)).base.base_assembler, Self::bin_node(this), zero)
            .base;
        (*this).select = Self::make_select(this, selectop, cond, tval, fval);
        (*this).select_op = selectop;
    }

    #[inline]
    pub unsafe fn add_branch_and_use<T: Copy>(this: *mut Self) -> OpIndex
    where
        T: AddBinopUse,
        BufferedRawMachineAssemblerTester<ResultType>: Return,
    {
        let cond_second_input =
            SelectOp::vtrue(Operation::cast_const::<SelectOp>(AssemblerLoadStoreSimplificationReducer_2::get(
                &raw const (*Self::m(this)).base.base_assembler,
                Self::select(this),
            )))
            .base;
        let cond: V<WordWithBits<32>> = match Self::select_op(this) {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_less_than(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(Self::select(this)),
                ConstOrVFloat32::from_op_index(cond_second_input),
            ),
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_less_than(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(Self::select(this)),
                ConstOrVFloat64::from_op_index(cond_second_input),
            ),
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int32_less_than(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(Self::select(this)),
                ConstOrVWord32::from_op_index(cond_second_input),
            ),
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::int64_less_than(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(Self::select(this)),
                ConstOrVWord64::from_op_index(cond_second_input),
            ),
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::branch_word32(&raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, cond, Self::blocka(this), Self::blockb(this), BranchHint::None);
        AssemblerLoadStoreSimplificationReducer_2::bind(
            &raw mut (*Self::m(this)).base.base_assembler,
            Self::blocka(this),
        );
        let res: OpIndex = <T as AddBinopUse>::add_binop_use(this as *mut T);
        <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(Self::m(this), res);
        AssemblerLoadStoreSimplificationReducer_2::bind(
            &raw mut (*Self::m(this)).base.base_assembler,
            Self::blockb(this),
        );
        Self::select(this)
    }

    #[inline]
    pub unsafe fn m(this: *mut Self) -> *mut BufferedRawMachineAssemblerTester<ResultType> { (*this).m }

    #[inline]
    pub unsafe fn config(this: *const Self) -> GraphConfig { (*this).config }

    #[inline]
    pub unsafe fn binw(this: *mut Self) -> *mut IntBinopWrapper<CondType> { &raw mut (*this).binw }

    #[inline]
    pub unsafe fn cmpw(this: *mut Self) -> *mut CompareWrapper { &raw mut (*this).cmpw }

    #[inline]
    pub unsafe fn select(this: *const Self) -> OpIndex { (*this).select }

    #[inline]
    pub unsafe fn select_op(this: *const Self) -> SelectOperator { (*this).select_op }

    #[inline]
    pub unsafe fn bin_node(this: *const Self) -> OpIndex { (*this).bin_node }

    #[inline]
    pub unsafe fn blocka(this: *mut Self) -> *mut Block { (*this).blocka }

    #[inline]
    pub unsafe fn blockb(this: *mut Self) -> *mut Block { (*this).blockb }

    #[inline]
    pub unsafe fn make_select(
        this: *mut Self,
        op: SelectOperator,
        cond: OpIndex,
        vtrue: OpIndex,
        vfalse: OpIndex,
    ) -> OpIndex {
        match op {
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::select_op_index(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::word32(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::select_op_index(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::word64(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::select_op_index(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::float32(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::select_op_index(
                &raw mut (*Self::m(this)).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::float64(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGenVtable_2<CondType, ResultType> {
    pub add_binop_use: unsafe fn(*mut ConditionalSelectGenVtable<CondType, ResultType>) -> OpIndex,
    pub is32: unsafe fn(*const ConditionalSelectGenVtable<CondType, ResultType>) -> bool,
    pub _of: std::marker::PhantomData<(CondType, ResultType)>,
}

pub static CONDITIONAL_SELECT_GEN_F64_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<u32, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<u32, f64> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F32_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<u32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<u32, f32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_U32_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<u32, u32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<u32, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<u32, usize> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<usize, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<usize, f64> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<usize, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<usize, f32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable_2<usize, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConditionalSelectGenVtable_2::<usize, u32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE: rt::Const<(
    rt::VTable<ConditionalSelectGenVtable_2<usize, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConditionalSelectGenVtable_2::<usize, usize> {
        add_binop_use: |p0| rt::pure_virtual(),
        is32: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGenVtable<u32, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl UInt32ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<u32, f64>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<u32, f64>::m(this as *mut ConditionalSelectGenVtable<u32, f64>);
        match ConditionalSelectGenVtable::<u32, f64>::select_op(this as *const ConditionalSelectGenVtable<u32, f64>) {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<u32, f64>::select(
                    this as *const ConditionalSelectGenVtable<u32, f64>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f64>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, f64>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<u32, f64>::select(
                    this as *const ConditionalSelectGenVtable<u32, f64>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f64>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, f64>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f64>::select(
                    this as *const ConditionalSelectGenVtable<u32, f64>,
                )),
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f64>::bin_node(
                    this as *const ConditionalSelectGenVtable<u32, f64>,
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<u32, f64>::select(
                    this as *const ConditionalSelectGenVtable<u32, f64>,
                )),
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_uint64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f64>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, f64>,
                    )),
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<u32, f32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<u32, f32>::m(this as *mut ConditionalSelectGenVtable<u32, f32>);
        match ConditionalSelectGenVtable::<u32, f32>::select_op(this as *const ConditionalSelectGenVtable<u32, f32>) {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<u32, f32>::select(
                    this as *const ConditionalSelectGenVtable<u32, f32>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f32>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, f32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<u32, f32>::select(
                    this as *const ConditionalSelectGenVtable<u32, f32>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f32>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, f32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f32>::select(
                    this as *const ConditionalSelectGenVtable<u32, f32>,
                )),
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f32>::bin_node(
                    this as *const ConditionalSelectGenVtable<u32, f32>,
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<u32, f32>::select(
                    this as *const ConditionalSelectGenVtable<u32, f32>,
                )),
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_uint64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, f32>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, f32>,
                    )),
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<u32, u32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<u32, u32>::m(this as *mut ConditionalSelectGenVtable<u32, u32>);
        match ConditionalSelectGenVtable::<u32, u32>::select_op(this as *const ConditionalSelectGenVtable<u32, u32>) {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<u32, u32>::select(
                    this as *const ConditionalSelectGenVtable<u32, u32>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, u32>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, u32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<u32, u32>::select(
                    this as *const ConditionalSelectGenVtable<u32, u32>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, u32>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, u32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, u32>::select(
                    this as *const ConditionalSelectGenVtable<u32, u32>,
                )),
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, u32>::bin_node(
                    this as *const ConditionalSelectGenVtable<u32, u32>,
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<u32, u32>::select(
                    this as *const ConditionalSelectGenVtable<u32, u32>,
                )),
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_uint64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, u32>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, u32>,
                    )),
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

impl UInt32ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<u32, usize>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<u32, usize>::m(this as *mut ConditionalSelectGenVtable<u32, usize>);
        match ConditionalSelectGenVtable::<u32, usize>::select_op(this as *const ConditionalSelectGenVtable<u32, usize>)
        {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<u32, usize>::select(
                    this as *const ConditionalSelectGenVtable<u32, usize>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, usize>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, usize>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<u32, usize>::select(
                    this as *const ConditionalSelectGenVtable<u32, usize>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, usize>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, usize>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, usize>::select(
                    this as *const ConditionalSelectGenVtable<u32, usize>,
                )),
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, usize>::bin_node(
                    this as *const ConditionalSelectGenVtable<u32, usize>,
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<u32, usize>::select(
                    this as *const ConditionalSelectGenVtable<u32, usize>,
                )),
                ConstOrVWord64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint32_to_uint64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<u32, usize>::bin_node(
                        this as *const ConditionalSelectGenVtable<u32, usize>,
                    )),
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen_2<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt32ConditionalSelectGen<ResultType>) -> OpIndex,
    pub is32: unsafe fn(*const UInt32ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

pub static UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_2::<f64> {
            add_binop_use: UInt32ConditionalSelectGen::<f64>::add_binop_use,
            is32: UInt32ConditionalSelectGen::<f64>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_2<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_2::<f32> {
            add_binop_use: UInt32ConditionalSelectGen::<f32>::add_binop_use,
            is32: UInt32ConditionalSelectGen::<f32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_2::<u32> {
            add_binop_use: UInt32ConditionalSelectGen::<u32>::add_binop_use,
            is32: UInt32ConditionalSelectGen::<u32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGen_2<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt32ConditionalSelectGen_2::<usize> {
            add_binop_use: UInt32ConditionalSelectGen::<usize>::add_binop_use,
            is32: UInt32ConditionalSelectGen::<usize>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub trait AddBinopUse: Sized {
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex;
}

impl AddBinopUse for UInt32ConditionalSelectGen<f64> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt32ConditionalSelectGen::<f64>::add_binop_use(this) }
}

impl AddBinopUse for UInt32ConditionalSelectGen<f32> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt32ConditionalSelectGen::<f32>::add_binop_use(this) }
}

impl AddBinopUse for UInt32ConditionalSelectGen<u32> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt32ConditionalSelectGen::<u32>::add_binop_use(this) }
}

impl AddBinopUse for UInt32ConditionalSelectGen<usize> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt32ConditionalSelectGen::<usize>::add_binop_use(this) }
}

pub trait Is32: Sized {
    unsafe fn is32(this: *const Self) -> bool;
}

impl Is32 for UInt32ConditionalSelectGen<f64> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt32ConditionalSelectGen::<f64>::is32(this) }
}

impl Is32 for UInt32ConditionalSelectGen<f32> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt32ConditionalSelectGen::<f32>::is32(this) }
}

impl Is32 for UInt32ConditionalSelectGen<u32> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt32ConditionalSelectGen::<u32>::is32(this) }
}

impl Is32 for UInt32ConditionalSelectGen<usize> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt32ConditionalSelectGen::<usize>::is32(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGenVtable<usize, ResultType>,
    pub _of: std::marker::PhantomData<ResultType>,
}

impl UInt64ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f64>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<usize, f64>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<usize, f64>::m(this as *mut ConditionalSelectGenVtable<usize, f64>);
        match ConditionalSelectGenVtable::<usize, f64>::select_op(this as *const ConditionalSelectGenVtable<usize, f64>)
        {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<usize, f64>::select(
                    this as *const ConditionalSelectGenVtable<usize, f64>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f64>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, f64>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<usize, f64>::select(
                    this as *const ConditionalSelectGenVtable<usize, f64>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f64>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, f64>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<usize, f64>::select(
                    this as *const ConditionalSelectGenVtable<usize, f64>,
                )),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::truncate_word64_to_word32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f64>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, f64>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f64>::select(
                    this as *const ConditionalSelectGenVtable<usize, f64>,
                )),
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f64>::bin_node(
                    this as *const ConditionalSelectGenVtable<usize, f64>,
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<f32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<usize, f32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<usize, f32>::m(this as *mut ConditionalSelectGenVtable<usize, f32>);
        match ConditionalSelectGenVtable::<usize, f32>::select_op(this as *const ConditionalSelectGenVtable<usize, f32>)
        {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<usize, f32>::select(
                    this as *const ConditionalSelectGenVtable<usize, f32>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f32>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, f32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<usize, f32>::select(
                    this as *const ConditionalSelectGenVtable<usize, f32>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f32>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, f32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<usize, f32>::select(
                    this as *const ConditionalSelectGenVtable<usize, f32>,
                )),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::truncate_word64_to_word32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f32>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, f32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f32>::select(
                    this as *const ConditionalSelectGenVtable<usize, f32>,
                )),
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, f32>::bin_node(
                    this as *const ConditionalSelectGenVtable<usize, f32>,
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<u32>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this =
            Self { base: ConditionalSelectGenVtable::<usize, u32>::new(p1, p2, p3, p4), _of: std::marker::PhantomData };
        this.base.vptr = &raw const UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<usize, u32>::m(this as *mut ConditionalSelectGenVtable<usize, u32>);
        match ConditionalSelectGenVtable::<usize, u32>::select_op(this as *const ConditionalSelectGenVtable<usize, u32>)
        {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<usize, u32>::select(
                    this as *const ConditionalSelectGenVtable<usize, u32>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, u32>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, u32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<usize, u32>::select(
                    this as *const ConditionalSelectGenVtable<usize, u32>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, u32>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, u32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<usize, u32>::select(
                    this as *const ConditionalSelectGenVtable<usize, u32>,
                )),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::truncate_word64_to_word32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, u32>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, u32>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, u32>::select(
                    this as *const ConditionalSelectGenVtable<usize, u32>,
                )),
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, u32>::bin_node(
                    this as *const ConditionalSelectGenVtable<usize, u32>,
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

impl UInt64ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new(
        p1: *mut BufferedRawMachineAssemblerTester<usize>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self {
            base: ConditionalSelectGenVtable::<usize, usize>::new(p1, p2, p3, p4),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn add_binop_use(this: *mut Self) -> OpIndex {
        let m = ConditionalSelectGenVtable::<usize, usize>::m(this as *mut ConditionalSelectGenVtable<usize, usize>);
        match ConditionalSelectGenVtable::<usize, usize>::select_op(
            this as *const ConditionalSelectGenVtable<usize, usize>,
        ) {
            SelectOperator::Float32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat32::from_op_index(ConditionalSelectGenVtable::<usize, usize>::select(
                    this as *const ConditionalSelectGenVtable<usize, usize>,
                )),
                ConstOrVFloat32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, usize>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, usize>,
                    )),
                )),
            )
            .base,
            SelectOperator::Float64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::float64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVFloat64::from_op_index(ConditionalSelectGenVtable::<usize, usize>::select(
                    this as *const ConditionalSelectGenVtable<usize, usize>,
                )),
                ConstOrVFloat64::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::change_uint64_to_float64(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, usize>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, usize>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word32 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word32_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord32::from_op_index(ConditionalSelectGenVtable::<usize, usize>::select(
                    this as *const ConditionalSelectGenVtable<usize, usize>,
                )),
                ConstOrVWord32::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::truncate_word64_to_word32(
                    &raw mut (*m).base.base_assembler.base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >,
                    ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, usize>::bin_node(
                        this as *const ConditionalSelectGenVtable<usize, usize>,
                    )),
                )),
            )
            .base,
            SelectOperator::Word64 => AssemblerOpInterface::<
                ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
            >::word64_add(
                &raw mut (*m).base.base_assembler.base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                    >,
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, usize>::select(
                    this as *const ConditionalSelectGenVtable<usize, usize>,
                )),
                ConstOrVWord64::from_op_index(ConditionalSelectGenVtable::<usize, usize>::bin_node(
                    this as *const ConditionalSelectGenVtable<usize, usize>,
                )),
            )
            .base,
        }
    }

    #[inline]
    pub unsafe fn is32(this: *const Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen_2<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt64ConditionalSelectGen<ResultType>) -> OpIndex,
    pub is32: unsafe fn(*const UInt64ConditionalSelectGen<ResultType>) -> bool,
    pub _of: std::marker::PhantomData<ResultType>,
}

pub static UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_2::<f64> {
            add_binop_use: UInt64ConditionalSelectGen::<f64>::add_binop_use,
            is32: UInt64ConditionalSelectGen::<f64>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_2<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_2::<f32> {
            add_binop_use: UInt64ConditionalSelectGen::<f32>::add_binop_use,
            is32: UInt64ConditionalSelectGen::<f32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_2<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_2::<u32> {
            add_binop_use: UInt64ConditionalSelectGen::<u32>::add_binop_use,
            is32: UInt64ConditionalSelectGen::<u32>::is32,
            _of: std::marker::PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGen_2<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UInt64ConditionalSelectGen_2::<usize> {
            add_binop_use: UInt64ConditionalSelectGen::<usize>::add_binop_use,
            is32: UInt64ConditionalSelectGen::<usize>::is32,
            _of: std::marker::PhantomData,
        },
    },));

impl AddBinopUse for UInt64ConditionalSelectGen<f64> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt64ConditionalSelectGen::<f64>::add_binop_use(this) }
}

impl AddBinopUse for UInt64ConditionalSelectGen<f32> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt64ConditionalSelectGen::<f32>::add_binop_use(this) }
}

impl AddBinopUse for UInt64ConditionalSelectGen<u32> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt64ConditionalSelectGen::<u32>::add_binop_use(this) }
}

impl AddBinopUse for UInt64ConditionalSelectGen<usize> {
    #[inline(always)]
    unsafe fn add_binop_use(this: *mut Self) -> OpIndex { UInt64ConditionalSelectGen::<usize>::add_binop_use(this) }
}

impl Is32 for UInt64ConditionalSelectGen<f64> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt64ConditionalSelectGen::<f64>::is32(this) }
}

impl Is32 for UInt64ConditionalSelectGen<f32> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt64ConditionalSelectGen::<f32>::is32(this) }
}

impl Is32 for UInt64ConditionalSelectGen<u32> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt64ConditionalSelectGen::<u32>::is32(this) }
}

impl Is32 for UInt64ConditionalSelectGen<usize> {
    #[inline(always)]
    unsafe fn is32(this: *const Self) -> bool { UInt64ConditionalSelectGen::<usize>::is32(this) }
}

pub static INT32_CMP_OPCODES: rt::Const<[TurboshaftComparison; 5]> = rt::Const::new([
    TurboshaftComparison::Word32Equal,
    TurboshaftComparison::Int32LessThan,
    TurboshaftComparison::Int32LessThanOrEqual,
    TurboshaftComparison::Uint32LessThan,
    TurboshaftComparison::Uint32LessThanOrEqual,
]);

pub static INT32_BIN_OPCODES: rt::Const<[TurboshaftBinop; 6]> = rt::Const::new([
    TurboshaftBinop::Word32Add,
    TurboshaftBinop::Word32Sub,
    TurboshaftBinop::Word32Mul,
    TurboshaftBinop::Word32BitwiseAnd,
    TurboshaftBinop::Word32BitwiseOr,
    TurboshaftBinop::Word32BitwiseXor,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Word32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Int32(),
                            MachineType::Int32()
                        )
                    );
                    let mut gen_ = UInt32ConditionalSelectGen::<u32>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 3);
                    ConditionalSelectGenVtable::<u32, u32>::build_graph::<UInt32ConditionalSelectGen<u32>>(
                        &raw mut gen_.base,
                        SelectOperator::Word32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected =
                                ConditionalSelectGenVtable::<u32, u32>::expected(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester::<u32>::call::<u32>(m, a, b, 2, 1);
                            check_eq_2!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Word32SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                270,
            ),
            UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_word32_select_combine_int32_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Word64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint64(),
                            MachineType::Uint64()
                        )
                    );
                    let mut gen_ = UInt32ConditionalSelectGen::<usize>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 3);
                    ConditionalSelectGenVtable::<u32, usize>::build_graph::<UInt32ConditionalSelectGen<usize>>(
                        &raw mut gen_.base,
                        SelectOperator::Word64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected =
                                ConditionalSelectGenVtable::<u32, usize>::expected(&raw mut gen_.base, a, b, c, d);
                            let actual = BufferedRawMachineAssemblerTester::<usize>::call::<u32>(m, a, b, c, d);
                            check_eq_3!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_word64_select_combine_int32_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Word64SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    300,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                300,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                300,
            ),
            UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_word64_select_combine_int32_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Float32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Float32(),
                            MachineType::Float32()
                        )
                    );
                    let mut gen_ = UInt32ConditionalSelectGen::<f32>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 3);
                    ConditionalSelectGenVtable::<u32, f32>::build_graph::<UInt32ConditionalSelectGen<f32>>(
                        &raw mut gen_.base,
                        SelectOperator::Float32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected =
                                ConditionalSelectGenVtable::<u32, f32>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester::<f32>::call::<u32>(m, a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float32_select_combine_int32_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Float32SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    332,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                332,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                332,
            ),
            UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_float32_select_combine_int32_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Float64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Float64(),
                            MachineType::Float64()
                        )
                    );
                    let mut gen_ = UInt32ConditionalSelectGen::<f64>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 3);
                    ConditionalSelectGenVtable::<u32, f64>::build_graph::<UInt32ConditionalSelectGen<f64>>(
                        &raw mut gen_.base,
                        SelectOperator::Float64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected =
                                ConditionalSelectGenVtable::<u32, f64>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester::<f64>::call::<u32>(m, a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float64_select_combine_int32_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Float64SelectCombineInt32CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    362,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                362,
            ),
            UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_float64_select_combine_int32_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static INT64_BIN_OPCODES: rt::Const<[TurboshaftBinop; 6]> = rt::Const::new([
    TurboshaftBinop::Word64Add,
    TurboshaftBinop::Word64Sub,
    TurboshaftBinop::Word64Mul,
    TurboshaftBinop::Word64BitwiseAnd,
    TurboshaftBinop::Word64BitwiseOr,
    TurboshaftBinop::Word64BitwiseXor,
]);

pub static INT64_CMP_OPCODES: rt::Const<[TurboshaftComparison; 5]> = rt::Const::new([
    TurboshaftComparison::Word64Equal,
    TurboshaftComparison::Int64LessThan,
    TurboshaftComparison::Int64LessThanOrEqual,
    TurboshaftComparison::Uint64LessThan,
    TurboshaftComparison::Uint64LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Word32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Int32(),
                            MachineType::Int32()
                        )
                    );
                    let mut gen_ = UInt64ConditionalSelectGen::<u32>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<u32>::parameter(m, 3);
                    ConditionalSelectGenVtable::<usize, u32>::build_graph::<UInt64ConditionalSelectGen<u32>>(
                        &raw mut gen_.base,
                        SelectOperator::Word32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected =
                                ConditionalSelectGenVtable::<usize, u32>::expected(&raw mut gen_.base, a, b, 2, 1);
                            let actual = BufferedRawMachineAssemblerTester::<u32>::call::<usize>(m, a, b, 2, 1);
                            check_eq_2!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_word32_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Word32SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    403,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                403,
            ),
            UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_word32_select_combine_int64_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Word64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Uint64()
                        )
                    );
                    let mut gen_ = UInt64ConditionalSelectGen::<usize>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<usize>::parameter(m, 3);
                    ConditionalSelectGenVtable::<usize, usize>::build_graph::<UInt64ConditionalSelectGen<usize>>(
                        &raw mut gen_.base,
                        SelectOperator::Word64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected =
                                ConditionalSelectGenVtable::<usize, usize>::expected(&raw mut gen_.base, a, b, c, d);
                            let actual = BufferedRawMachineAssemblerTester::<usize>::call::<usize>(m, a, b, c, d);
                            check_eq_3!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_word64_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Word64SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                433,
            ),
            UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_word64_select_combine_int64_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Float32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Float32(),
                            MachineType::Float32()
                        )
                    );
                    let mut gen_ = UInt64ConditionalSelectGen::<f32>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f32>::parameter(m, 3);
                    ConditionalSelectGenVtable::<usize, f32>::build_graph::<UInt64ConditionalSelectGen<f32>>(
                        &raw mut gen_.base,
                        SelectOperator::Float32,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected =
                                ConditionalSelectGenVtable::<usize, f32>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester::<f32>::call::<usize>(m, a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float32_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Float32SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    465,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                465,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                465,
            ),
            UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_float32_select_combine_int64_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !select_is_supported(SelectOperator::Float64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Float64(),
                            MachineType::Float64()
                        )
                    );
                    let mut gen_ = UInt64ConditionalSelectGen::<f64>::new(m, config, cmp, bin);
                    let lhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 0);
                    let rhs = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 1);
                    let tval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 2);
                    let fval = BufferedRawMachineAssemblerTester::<f64>::parameter(m, 3);
                    ConditionalSelectGenVtable::<usize, f64>::build_graph::<UInt64ConditionalSelectGen<f64>>(
                        &raw mut gen_.base,
                        SelectOperator::Float64,
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected =
                                ConditionalSelectGenVtable::<usize, f64>::expected(&raw mut gen_.base, a, b, 2.0, 1.0);
                            let actual = BufferedRawMachineAssemblerTester::<f64>::call::<usize>(m, a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float64_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TurboshaftSelectCombineTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"Float64SelectCombineInt64CompareZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".as_ptr(),
                495,
            ),
            UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest>>(TestFactoryImplVtable::<TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_float64_select_combine_int64_compare_zero_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub setup: unsafe fn(
        *mut TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable {
        destroy: TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest::destroy,
        delete: |p0| unsafe {
            TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
