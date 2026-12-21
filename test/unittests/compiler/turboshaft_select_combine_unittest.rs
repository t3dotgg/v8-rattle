// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft-select-combine-unittest.cc

use std::marker::PhantomData;
use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::operations::{SelectOp, SelectOpImplementation, SupportedOperations};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq, check_float_eq};
use crate::test_::unittests::compiler::turboshaft_codegen_tester::{
    BufferedRawMachineAssemblerTester, CompareWrapper, IntBinopWrapper, TurboshaftBinop, TurboshaftComparison,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
pub struct ConditionalSelectGen<CondType, ResultType> {
    pub vptr: Ptr<rt::Table>,
    pub m: Ptr<BufferedRawMachineAssemblerTester<ResultType>>,
    pub config: GraphConfig,
    pub cmpw: CompareWrapper,
    pub binw: IntBinopWrapper<CondType>,
    pub bin_node: OpIndex,
    pub select: OpIndex,
    pub select_op: SelectOperator,
    pub blocka: Ptr<Block>,
    pub blockb: Ptr<Block>,
    pub _of: PhantomData<(CondType, ResultType)>,
}

impl ConditionalSelectGen<u32, f64> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f64>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F64_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: u32, rhs: u32, tval: f64, fval: f64) -> f64 {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: f64 = if self.p().cast::<UInt32ConditionalSelectGen<f64>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res += bin_node_res as f64;
        }
        res
    }
}

impl ConditionalSelectGen<u32, f32> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F32_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: u32, rhs: u32, tval: f32, fval: f32) -> f32 {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: f32 = if self.p().cast::<UInt32ConditionalSelectGen<f32>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res += bin_node_res as f32;
        }
        res
    }
}

impl ConditionalSelectGen<u32, u32> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<u32>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_U32_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: u32, rhs: u32, tval: u32, fval: u32) -> u32 {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: u32 = if self.p().cast::<UInt32ConditionalSelectGen<u32>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl ConditionalSelectGen<u32, usize> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<usize>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: u32, rhs: u32, tval: usize, fval: usize) -> usize {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: usize = if self.p().cast::<UInt32ConditionalSelectGen<usize>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res as usize);
        }
        res
    }
}

impl ConditionalSelectGen<usize, f64> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f64>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: usize, rhs: usize, tval: f64, fval: f64) -> f64 {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: f64 = if self.p().cast::<UInt64ConditionalSelectGen<f64>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res += bin_node_res as f64;
        }
        res
    }
}

impl ConditionalSelectGen<usize, f32> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: usize, rhs: usize, tval: f32, fval: f32) -> f32 {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: f32 = if self.p().cast::<UInt64ConditionalSelectGen<f32>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res += bin_node_res as f32;
        }
        res
    }
}

impl ConditionalSelectGen<usize, u32> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<u32>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: usize, rhs: usize, tval: u32, fval: u32) -> u32 {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: u32 = if self.p().cast::<UInt64ConditionalSelectGen<u32>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res as u32);
        }
        res
    }
}

impl ConditionalSelectGen<usize, usize> {
    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<usize>>,
        c: GraphConfig,
        icmp_op: TurboshaftComparison,
        bin_op: TurboshaftBinop,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: OpIndex::new(),
            select: OpIndex::new(),
            select_op: SelectOperator::Word32,
            blocka: m.base_assembler.new_block(),
            blockb: m.base_assembler.new_block(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn expected(&self, lhs: usize, rhs: usize, tval: usize, fval: usize) -> usize {
        let bin_node_res = self.binw().eval(lhs, rhs);
        let mut res: usize = if self.p().cast::<UInt64ConditionalSelectGen<usize>>().is32() {
            if self.cmpw().int32_compare(bin_node_res as i32, 0) { tval } else { fval }
        } else if self.cmpw().int64_compare(bin_node_res as isize, 0) {
            tval
        } else {
            fval
        };
        if matches!(self.config(), GraphConfig::TwoUsesTwoBlocks) && res >= tval {
            return res;
        }
        if !matches!(self.config(), GraphConfig::OneUse) {
            res = res.wrapping_add(bin_node_res);
        }
        res
    }
}

impl<CondType: Copy, ResultType: Copy> ConditionalSelectGen<CondType, ResultType> {
    #[inline]
    pub unsafe fn build_graph<T: Copy>(
        &self,
        select_op: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) where
        T: Is32 + AddBinopUse,
        BufferedRawMachineAssemblerTester<ResultType>: Return,
    {
        self.compare_and_select::<T>(select_op, lhs, rhs, tval, fval);
        match self.config() {
            GraphConfig::OneUse => {
                <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(&self.m_(), self.select());
            }
            GraphConfig::TwoUsesOneBlock => {
                <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(
                    &self.m_(),
                    self.p().cast::<T>().add_binop_use(),
                );
            }
            GraphConfig::TwoUsesTwoBlocks => {
                <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(
                    &self.m_(),
                    self.add_branch_and_use::<T>(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn compare_and_select<T: Copy>(
        &self,
        selectop: SelectOperator,
        lhs: OpIndex,
        rhs: OpIndex,
        tval: OpIndex,
        fval: OpIndex,
    ) where
        T: Is32,
    {
        let zero: OpIndex = if self.p().cast::<T>().is32() {
            self.m_().base_assembler.base_reducer_stack.word32_constant_i32(0).base
        } else {
            self.m_().base_assembler.base_reducer_stack.word64_constant(0).base
        };
        self.m().bin_node = self.binw().make_node(self.m_().base_assembler.p(), lhs, rhs);
        let cond = self.cmpw().make_node(self.m_().base_assembler.p(), self.bin_node(), zero).base;
        self.m().select = self.make_select(selectop, cond, tval, fval);
        self.m().select_op = selectop;
    }

    #[inline]
    pub unsafe fn add_branch_and_use<T: Copy>(&self) -> OpIndex
    where
        T: AddBinopUse,
        BufferedRawMachineAssemblerTester<ResultType>: Return,
    {
        let cond_second_input = (*self.m_().base_assembler.get(self.select())).cast::<SelectOp>().vtrue().base;
        let cond: V<Word32> =
            match self.select_op() {
                SelectOperator::Float32 => self.m_().base_assembler.base_reducer_stack.float32_less_than(
                    ConstOrV::from_op_index(self.select()),
                    ConstOrV::from_op_index(cond_second_input),
                ),
                SelectOperator::Float64 => self.m_().base_assembler.base_reducer_stack.float64_less_than(
                    ConstOrV::from_op_index(self.select()),
                    ConstOrV::from_op_index(cond_second_input),
                ),
                SelectOperator::Word32 => self.m_().base_assembler.base_reducer_stack.int32_less_than(
                    ConstOrV::from_op_index(self.select()),
                    ConstOrV::from_op_index(cond_second_input),
                ),
                SelectOperator::Word64 => self.m_().base_assembler.base_reducer_stack.int64_less_than(
                    ConstOrV::from_op_index(self.select()),
                    ConstOrV::from_op_index(cond_second_input),
                ),
            };
        self.m_().base_assembler.base_reducer_stack.branch_word32(cond, self.blocka(), self.blockb(), BranchHint::None);
        self.m_().base_assembler.bind(self.blocka());
        let res = self.p().cast::<T>().add_binop_use();
        <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(&self.m_(), res);
        self.m_().base_assembler.bind(self.blockb());
        self.select()
    }

    #[inline]
    pub unsafe fn m_(&self) -> Ptr<BufferedRawMachineAssemblerTester<ResultType>> { self.m }

    #[inline]
    pub unsafe fn config(&self) -> GraphConfig { self.config }

    #[inline]
    pub unsafe fn binw(&self) -> Ptr<IntBinopWrapper<CondType>> { self.binw.p() }

    #[inline]
    pub unsafe fn cmpw(&self) -> Ptr<CompareWrapper> { self.cmpw.p() }

    #[inline]
    pub unsafe fn select(&self) -> OpIndex { self.select }

    #[inline]
    pub unsafe fn select_op(&self) -> SelectOperator { self.select_op }

    #[inline]
    pub unsafe fn bin_node(&self) -> OpIndex { self.bin_node }

    #[inline]
    pub unsafe fn blocka(&self) -> Ptr<Block> { self.blocka }

    #[inline]
    pub unsafe fn blockb(&self) -> Ptr<Block> { self.blockb }

    #[inline]
    pub unsafe fn make_select(&self, op: SelectOperator, cond: OpIndex, vtrue: OpIndex, vfalse: OpIndex) -> OpIndex {
        match op {
            SelectOperator::Word32 => self.m_().base_assembler.base_reducer_stack.select_op_index(
                ConstOrV::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::word32(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
            SelectOperator::Word64 => self.m_().base_assembler.base_reducer_stack.select_op_index(
                ConstOrV::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::word64(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
            SelectOperator::Float32 => self.m_().base_assembler.base_reducer_stack.select_op_index(
                ConstOrV::from_op_index(cond),
                vtrue,
                vfalse,
                RegisterRepresentation::float32(),
                BranchHint::None,
                SelectOpImplementation::ForceCMove,
            ),
            SelectOperator::Float64 => self.m_().base_assembler.base_reducer_stack.select_op_index(
                ConstOrV::from_op_index(cond),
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
pub struct ConditionalSelectGenVtable<CondType, ResultType> {
    pub add_binop_use: unsafe fn(*mut ConditionalSelectGen<CondType, ResultType>) -> OpIndex,
    pub is32: unsafe fn(*const ConditionalSelectGen<CondType, ResultType>) -> bool,
    pub _of: PhantomData<(CondType, ResultType)>,
}

pub static CONDITIONAL_SELECT_GEN_F64_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, f64> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F32_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, f32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_U32_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, u32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<u32, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<u32, usize> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<usize, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<usize, f64> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<usize, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<usize, f32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE: rt::Const<(rt::VTable<ConditionalSelectGenVtable<usize, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConditionalSelectGenVtable::<usize, u32> {
            add_binop_use: |p0| rt::pure_virtual(),
            is32: |p0| rt::pure_virtual(),
            _of: PhantomData,
        },
    },));

pub static CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE: rt::Const<(
    rt::VTable<ConditionalSelectGenVtable<usize, usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConditionalSelectGenVtable::<usize, usize> {
        add_binop_use: |p0| rt::pure_virtual(),
        is32: |p0| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub trait Return: Sized {
    unsafe fn return_(&self, input: OpIndex);
}

pub trait AddBinopUse: Sized {
    unsafe fn add_binop_use(&self) -> OpIndex;
}

pub trait Is32: Sized {
    unsafe fn is32(&self) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<u32, ResultType>,
    pub _of: PhantomData<ResultType>,
}

rt::derives!([ResultType: Copy] UInt32ConditionalSelectGen<ResultType>, base: ConditionalSelectGen<u32, ResultType>);

impl UInt32ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<f64>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f64>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE));
        this
    }
}

impl UInt32ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f32>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE));
        this
    }
}

impl UInt32ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<u32>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, u32>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE));
        this
    }
}

impl UInt32ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<usize>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, usize>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE));
        this
    }
}

impl<ResultType: Copy> UInt32ConditionalSelectGen<ResultType> {
    #[inline]
    pub unsafe fn add_binop_use(&self) -> OpIndex {
        let m = ConditionalSelectGen::<u32, ResultType>::m_(self);
        match self.select_op() {
            SelectOperator::Float32 => {
                m.base_assembler
                    .base_reducer_stack
                    .float32_add(
                        ConstOrV::from_op_index(self.select()),
                        ConstOrV::from_v(
                            m.base_assembler
                                .base_reducer_stack
                                .change_uint32_to_float32(ConstOrV::from_op_index(self.bin_node())),
                        ),
                    )
                    .base
            }
            SelectOperator::Float64 => {
                m.base_assembler
                    .base_reducer_stack
                    .float64_add(
                        ConstOrV::from_op_index(self.select()),
                        ConstOrV::from_v(
                            m.base_assembler
                                .base_reducer_stack
                                .change_uint32_to_float64(ConstOrV::from_op_index(self.bin_node())),
                        ),
                    )
                    .base
            }
            SelectOperator::Word32 => {
                m.base_assembler
                    .base_reducer_stack
                    .word32_add(ConstOrV::from_op_index(self.select()), ConstOrV::from_op_index(self.bin_node()))
                    .base
            }
            SelectOperator::Word64 => {
                m.base_assembler
                    .base_reducer_stack
                    .word64_add(
                        ConstOrV::from_op_index(self.select()),
                        ConstOrV::from_v(
                            m.base_assembler
                                .base_reducer_stack
                                .change_uint32_to_uint64(ConstOrV::from_op_index(self.bin_node())),
                        ),
                    )
                    .base
            }
        }
    }

    #[inline]
    pub unsafe fn is32(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGenVtable<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt32ConditionalSelectGen<ResultType>) -> OpIndex,
    pub is32: unsafe fn(*const UInt32ConditionalSelectGen<ResultType>) -> bool,
    pub _of: PhantomData<ResultType>,
}

pub static UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<f64> {
            add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<f32> {
            add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<u32> {
            add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE: rt::Const<(
    rt::VTable<UInt32ConditionalSelectGenVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UInt32ConditionalSelectGenVtable::<usize> {
        add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
        is32: |p0| unsafe { (*p0).is32() },
        _of: PhantomData,
    },
},));

impl<ResultType: Copy> AddBinopUse for UInt32ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn add_binop_use(&self) -> OpIndex { UInt32ConditionalSelectGen::<ResultType>::add_binop_use(self) }
}

impl<ResultType: Copy> Is32 for UInt32ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn is32(&self) -> bool { UInt32ConditionalSelectGen::<ResultType>::is32(self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGen<ResultType> {
    pub base: ConditionalSelectGen<usize, ResultType>,
    pub _of: PhantomData<ResultType>,
}

rt::derives!([ResultType: Copy] UInt64ConditionalSelectGen<ResultType>, base: ConditionalSelectGen<usize, ResultType>);

impl UInt64ConditionalSelectGen<f64> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<f64>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f64>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE));
        this
    }
}

impl UInt64ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f32>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE));
        this
    }
}

impl UInt64ConditionalSelectGen<u32> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<u32>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, u32>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE));
        this
    }
}

impl UInt64ConditionalSelectGen<usize> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<usize>>,
        p2: GraphConfig,
        p3: TurboshaftComparison,
        p4: TurboshaftBinop,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, usize>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE));
        this
    }
}

impl<ResultType: Copy> UInt64ConditionalSelectGen<ResultType> {
    #[inline]
    pub unsafe fn add_binop_use(&self) -> OpIndex {
        let m = ConditionalSelectGen::<usize, ResultType>::m_(self);
        match self.select_op() {
            SelectOperator::Float32 => {
                m.base_assembler
                    .base_reducer_stack
                    .float32_add(
                        ConstOrV::from_op_index(self.select()),
                        ConstOrV::from_v(
                            m.base_assembler
                                .base_reducer_stack
                                .change_uint64_to_float32(ConstOrV::from_op_index(self.bin_node())),
                        ),
                    )
                    .base
            }
            SelectOperator::Float64 => {
                m.base_assembler
                    .base_reducer_stack
                    .float64_add(
                        ConstOrV::from_op_index(self.select()),
                        ConstOrV::from_v(
                            m.base_assembler
                                .base_reducer_stack
                                .change_uint64_to_float64(ConstOrV::from_op_index(self.bin_node())),
                        ),
                    )
                    .base
            }
            SelectOperator::Word32 => {
                m.base_assembler
                    .base_reducer_stack
                    .word32_add(
                        ConstOrV::from_op_index(self.select()),
                        ConstOrV::from_v(
                            m.base_assembler
                                .base_reducer_stack
                                .truncate_word64_to_word32(ConstOrV::from_op_index(self.bin_node())),
                        ),
                    )
                    .base
            }
            SelectOperator::Word64 => {
                m.base_assembler
                    .base_reducer_stack
                    .word64_add(ConstOrV::from_op_index(self.select()), ConstOrV::from_op_index(self.bin_node()))
                    .base
            }
        }
    }

    #[inline]
    pub unsafe fn is32(&self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGenVtable<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt64ConditionalSelectGen<ResultType>) -> OpIndex,
    pub is32: unsafe fn(*const UInt64ConditionalSelectGen<ResultType>) -> bool,
    pub _of: PhantomData<ResultType>,
}

pub static UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<f64> {
            add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<f32> {
            add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<u32> {
            add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE: rt::Const<(
    rt::VTable<UInt64ConditionalSelectGenVtable<usize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UInt64ConditionalSelectGenVtable::<usize> {
        add_binop_use: |p0| unsafe { (*p0).add_binop_use() },
        is32: |p0| unsafe { (*p0).is32() },
        _of: PhantomData,
    },
},));

impl<ResultType: Copy> AddBinopUse for UInt64ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn add_binop_use(&self) -> OpIndex { UInt64ConditionalSelectGen::<ResultType>::add_binop_use(self) }
}

impl<ResultType: Copy> Is32 for UInt64ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn is32(&self) -> bool { UInt64ConditionalSelectGen::<ResultType>::is32(self) }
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
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Word32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Int32(),
                            MachineType::Int32()
                        )
                    );
                    let gen_ = UInt32ConditionalSelectGen::<u32>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<u32>>(SelectOperator::Word32, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2, 1);
                            let actual = m.call(a, b, 2, 1);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word32SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 270)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 270), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 270), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_word32_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Word64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint64(),
                            MachineType::Uint64()
                        )
                    );
                    let gen_ = UInt32ConditionalSelectGen::<usize>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<usize>>(SelectOperator::Word64, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected = gen_.expected(a, b, c, d);
                            let actual = m.call(a, b, c, d);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_word64_select_combine_int32_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word64SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 300)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 300), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 300), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_word64_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Float32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Float32(),
                            MachineType::Float32()
                        )
                    );
                    let gen_ = UInt32ConditionalSelectGen::<f32>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<f32>>(SelectOperator::Float32, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call(a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float32_select_combine_int32_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 332)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 332), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 332), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_float32_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Float64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Float64(),
                            MachineType::Float64()
                        )
                    );
                    let gen_ = UInt32ConditionalSelectGen::<f64>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<f64>>(SelectOperator::Float64, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call(a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float64_select_combine_int32_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 362)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 362), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 362), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest>::new_turboshaft_select_combine_test_float64_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Word32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Int32(),
                            MachineType::Int32()
                        )
                    );
                    let gen_ = UInt64ConditionalSelectGen::<u32>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<u32>>(SelectOperator::Word32, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2, 1);
                            let actual = m.call(a, b, 2, 1);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_word32_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word32SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 403)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 403), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 403), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_word32_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Word64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Uint64()
                        )
                    );
                    let gen_ = UInt64ConditionalSelectGen::<usize>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<usize>>(SelectOperator::Word64, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let c: usize = 2;
                            let d: usize = 1;
                            let expected = gen_.expected(a, b, c, d);
                            let actual = m.call(a, b, c, d);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_word64_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word64SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 433)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 433), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_word64_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Float32) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Float32(),
                            MachineType::Float32()
                        )
                    );
                    let gen_ = UInt64ConditionalSelectGen::<f32>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<f32>>(SelectOperator::Float32, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call(a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float32_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 465)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 465), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 465), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_float32_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        if !select_is_supported(SelectOperator::Float64) {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Float64(),
                            MachineType::Float64()
                        )
                    );
                    let gen_ = UInt64ConditionalSelectGen::<f64>::new(m, config, cmp, bin);
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<f64>>(SelectOperator::Float64, lhs, rhs, tval, fval);
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call(a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_select_combine_test_float64_select_combine_int64_compare_zero_test_test_info() {
    *TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TurboshaftSelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 495)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 495), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft-select-combine-unittest.cc".p(), 495), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest>::new_turboshaft_select_combine_test_float64_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TURBOSHAFT_SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: TurboshaftSelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
