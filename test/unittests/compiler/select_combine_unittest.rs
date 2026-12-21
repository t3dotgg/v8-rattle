// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/select-combine-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::{
    UniquePtrSelectCombineTestFloat32SelectCombineInt32CompareZeroTest,
    UniquePtrSelectCombineTestFloat32SelectCombineInt64CompareZeroTest,
    UniquePtrSelectCombineTestFloat64SelectCombineInt32CompareZeroTest,
    UniquePtrSelectCombineTestFloat64SelectCombineInt64CompareZeroTest,
    UniquePtrSelectCombineTestWord32SelectCombineInt32CompareZeroTest,
    UniquePtrSelectCombineTestWord32SelectCombineInt64CompareZeroTest,
    UniquePtrSelectCombineTestWord64SelectCombineInt32CompareZeroTest,
    UniquePtrSelectCombineTestWord64SelectCombineInt64CompareZeroTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, unreachable};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::{RawMachineAssembler, RawMachineLabel, RawMachineLabelType};
use crate::test_::common::call_tester::CallHelper;
use crate::test_::common::value_helper::{ValueHelper, check_double_eq, check_float_eq};
use crate::test_::unittests::compiler::codegen_tester::{
    BufferedRawMachineAssemblerTester, CompareWrapper, IntBinopWrapper, RawMachineAssemblerTester,
};
use crate::test_::unittests::compiler::run_load_store_unittest::Return;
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
    pub bin_node: Ptr<Node>,
    pub select: Ptr<Node>,
    pub blocka: RawMachineLabel,
    pub blockb: RawMachineLabel,
    pub _of: PhantomData<(CondType, ResultType)>,
}

impl ConditionalSelectGen<u32, f64> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F64_U32_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f64>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F64_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F32_U32_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F32_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_U32_U32_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<u32>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_U32_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<usize>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_USIZE_U32_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f64>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F64_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_F32_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<u32>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_U32_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE));
        self.blockb.destroy();
        self.blocka.destroy();
    }

    #[inline]
    pub unsafe fn new(
        m: Ptr<BufferedRawMachineAssemblerTester<usize>>,
        c: GraphConfig,
        icmp_op: IrOpcodeValue,
        bin_op: IrOpcodeValue,
    ) -> Self {
        Self {
            vptr: Ptr::new(rt::table!(CONDITIONAL_SELECT_GEN_USIZE_USIZE_VTABLE)),
            m,
            config: c,
            cmpw: CompareWrapper::new(icmp_op),
            binw: IntBinopWrapper::new(bin_op),
            bin_node: Ptr::null(),
            select: Ptr::null(),
            blocka: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
            blockb: RawMachineLabel::new(RawMachineLabelType::NonDeferred),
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

rt::forward!(ConditionalSelectGen<u32, f64> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<u32, f32> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<u32, u32> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<u32, usize> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<usize, f64> as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<usize, f32> as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<usize, u32> as Destroy_2: destroy(&self) = Self::destroy);
rt::forward!(ConditionalSelectGen<usize, usize> as Destroy_2: destroy(&self) = Self::destroy);

impl<CondType: Copy, ResultType: Copy> ConditionalSelectGen<CondType, ResultType> {
    #[inline]
    pub unsafe fn build_graph<T: Copy>(
        &self,
        select_op: Ptr<Operator>,
        lhs: Ptr<Node>,
        rhs: Ptr<Node>,
        tval: Ptr<Node>,
        fval: Ptr<Node>,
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
        selectop: Ptr<Operator>,
        lhs: Ptr<Node>,
        rhs: Ptr<Node>,
        tval: Ptr<Node>,
        fval: Ptr<Node>,
    ) where
        T: Is32,
    {
        let zero: Ptr<Node> = if self.p().cast::<T>().is32() {
            self.m_().base_raw_machine_assembler.int32_constant(0)
        } else {
            self.m_().base_raw_machine_assembler.int64_constant(0)
        };
        self.m().bin_node = self.m_().base_raw_machine_assembler.add_node_with_n1_with_arg(
            self.binw().op(self.m_().base_raw_machine_assembler.machine()),
            lhs,
            rhs,
        );
        let cond = self.m_().base_raw_machine_assembler.add_node_with_n1_with_arg(
            self.cmpw().op(self.m_().base_raw_machine_assembler.machine()),
            self.bin_node(),
            zero,
        );
        self.m().select = self.m_().base_raw_machine_assembler.add_node_with_n1_with_2_args(selectop, cond, tval, fval);
    }

    #[inline]
    pub unsafe fn add_branch_and_use<T: Copy>(&self) -> Ptr<Node>
    where
        T: AddBinopUse,
        BufferedRawMachineAssemblerTester<ResultType>: Return,
    {
        let cond_op: Ptr<Operator> = match self.select().opcode() {
            IrOpcodeValue::Float32Select => self.m_().base_raw_machine_assembler.machine().float32_less_than(),
            IrOpcodeValue::Float64Select => self.m_().base_raw_machine_assembler.machine().float64_less_than(),
            IrOpcodeValue::Word32Select => self.m_().base_raw_machine_assembler.machine().int32_less_than(),
            IrOpcodeValue::Word64Select => self.m_().base_raw_machine_assembler.machine().int64_less_than(),
            _ => unreachable!(),
        };
        // DCHECK_NOT_NULL(cond_op);
        let cond = self.m_().base_raw_machine_assembler.add_node_with_n1_with_arg(
            cond_op,
            self.select(),
            self.select().input_at(1),
        );
        self.m_().base_raw_machine_assembler.branch(cond, self.blocka(), self.blockb(), BranchHint::None);
        self.m_().base_raw_machine_assembler.bind(self.blocka());
        let res = self.p().cast::<T>().add_binop_use();
        <BufferedRawMachineAssemblerTester<ResultType> as Return>::return_(&self.m_(), res);
        self.m_().base_raw_machine_assembler.bind(self.blockb());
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
    pub unsafe fn select(&self) -> Ptr<Node> { self.select }

    #[inline]
    pub unsafe fn bin_node(&self) -> Ptr<Node> { self.bin_node }

    #[inline]
    pub unsafe fn blocka(&self) -> Ptr<RawMachineLabel> { self.blocka.p() }

    #[inline]
    pub unsafe fn blockb(&self) -> Ptr<RawMachineLabel> { self.blockb.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalSelectGenVtable<CondType, ResultType> {
    pub add_binop_use: unsafe fn(*mut ConditionalSelectGen<CondType, ResultType>) -> *mut Node,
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

pub trait AddBinopUse: Sized {
    unsafe fn add_binop_use(&self) -> Ptr<Node>;
}

pub trait Is32: Sized {
    unsafe fn is32(&self) -> bool;
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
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
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, f64>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE));
        this
    }
}

impl<ResultType: Copy> UInt32ConditionalSelectGen<ResultType> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ConditionalSelectGen<u32, ResultType>: Destroy,
    {
        <ConditionalSelectGen<u32, ResultType> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn add_binop_use(&self) -> Ptr<Node> {
        let m = ConditionalSelectGen::<u32, ResultType>::m_(self);
        let bin_node = self.bin_node();
        let select = self.select();
        let bin_node_use: Ptr<Node>;
        let add_op: Ptr<Operator>;
        match select.opcode() {
            IrOpcodeValue::Float32Select => {
                bin_node_use = m.base_raw_machine_assembler.round_uint32_to_float32(bin_node);
                add_op = m.base_raw_machine_assembler.machine().float32_add();
            }
            IrOpcodeValue::Float64Select => {
                bin_node_use = m.base_raw_machine_assembler.change_uint32_to_float64(bin_node);
                add_op = m.base_raw_machine_assembler.machine().float64_add();
            }
            IrOpcodeValue::Word32Select => {
                bin_node_use = bin_node;
                add_op = m.base_raw_machine_assembler.machine().int32_add();
            }
            IrOpcodeValue::Word64Select => {
                bin_node_use = m.base_raw_machine_assembler.change_uint32_to_uint64(bin_node);
                add_op = m.base_raw_machine_assembler.machine().int64_add();
            }
            _ => {
                unreachable!();
            }
        }
        // DCHECK_NOT_NULL(bin_node_use);
        // DCHECK_NOT_NULL(add_op);
        m.base_raw_machine_assembler.add_node_with_n1_with_arg(add_op, select, bin_node_use)
    }

    #[inline]
    pub unsafe fn is32(&self) -> bool { true }
}

impl UInt32ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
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
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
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
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<u32, usize>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT32_CONDITIONAL_SELECT_GEN_USIZE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt32ConditionalSelectGenVtable<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt32ConditionalSelectGen<ResultType>) -> *mut Node,
    pub is32: unsafe fn(*const UInt32ConditionalSelectGen<ResultType>) -> bool,
    pub _of: PhantomData<ResultType>,
}

impl<ResultType: Copy> rt::Destroy for UInt32ConditionalSelectGen<ResultType>
where
    ConditionalSelectGen<u32, ResultType>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt32ConditionalSelectGen<ResultType>) {
        UInt32ConditionalSelectGen::<ResultType>::destroy(&*this)
    }
}

pub static UINT32_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<f64> {
            add_binop_use: |p0| unsafe {
                let p_ = (*p0).add_binop_use();
                p_.raw()
            },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<f32> {
            add_binop_use: |p0| unsafe {
                let p_ = (*p0).add_binop_use();
                p_.raw()
            },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT32_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt32ConditionalSelectGenVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt32ConditionalSelectGenVtable::<u32> {
            add_binop_use: |p0| unsafe {
                let p_ = (*p0).add_binop_use();
                p_.raw()
            },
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
        add_binop_use: |p0| unsafe {
            let p_ = (*p0).add_binop_use();
            p_.raw()
        },
        is32: |p0| unsafe { (*p0).is32() },
        _of: PhantomData,
    },
},));

impl<ResultType: Copy> AddBinopUse for UInt32ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn add_binop_use(&self) -> Ptr<Node> { UInt32ConditionalSelectGen::<ResultType>::add_binop_use(self) }
}

impl<ResultType: Copy> Is32 for UInt32ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn is32(&self) -> bool { UInt32ConditionalSelectGen::<ResultType>::is32(self) }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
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
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, f64>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE));
        this
    }
}

impl<ResultType: Copy> UInt64ConditionalSelectGen<ResultType> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ConditionalSelectGen<usize, ResultType>: Destroy_2,
    {
        <ConditionalSelectGen<usize, ResultType> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn add_binop_use(&self) -> Ptr<Node> {
        let m = ConditionalSelectGen::<usize, ResultType>::m_(self);
        let bin_node = self.bin_node();
        let select = self.select();
        let bin_node_use: Ptr<Node>;
        let add_op: Ptr<Operator>;
        match select.opcode() {
            IrOpcodeValue::Float32Select => {
                bin_node_use = m.base_raw_machine_assembler.round_uint64_to_float32(bin_node);
                add_op = m.base_raw_machine_assembler.machine().float32_add();
            }
            IrOpcodeValue::Float64Select => {
                bin_node_use = m.base_raw_machine_assembler.round_uint64_to_float64(bin_node);
                add_op = m.base_raw_machine_assembler.machine().float64_add();
            }
            IrOpcodeValue::Word32Select => {
                bin_node_use = m.base_raw_machine_assembler.truncate_int64_to_int32(bin_node);
                add_op = m.base_raw_machine_assembler.machine().int32_add();
            }
            IrOpcodeValue::Word64Select => {
                bin_node_use = bin_node;
                add_op = m.base_raw_machine_assembler.machine().int64_add();
            }
            _ => {
                unreachable!();
            }
        }
        // DCHECK(bin_node_use);
        // DCHECK(add_op);
        m.base_raw_machine_assembler.add_node_with_n1_with_arg(add_op, select, bin_node_use)
    }

    #[inline]
    pub unsafe fn is32(&self) -> bool { false }
}

impl UInt64ConditionalSelectGen<f32> {
    #[inline]
    pub unsafe fn new(
        p1: Ptr<BufferedRawMachineAssemblerTester<f32>>,
        p2: GraphConfig,
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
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
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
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
        p3: IrOpcodeValue,
        p4: IrOpcodeValue,
    ) -> Self {
        let mut this = Self { base: ConditionalSelectGen::<usize, usize>::new(p1, p2, p3, p4), _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(UINT64_CONDITIONAL_SELECT_GEN_USIZE_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UInt64ConditionalSelectGenVtable<ResultType> {
    pub add_binop_use: unsafe fn(*mut UInt64ConditionalSelectGen<ResultType>) -> *mut Node,
    pub is32: unsafe fn(*const UInt64ConditionalSelectGen<ResultType>) -> bool,
    pub _of: PhantomData<ResultType>,
}

impl<ResultType: Copy> rt::Destroy for UInt64ConditionalSelectGen<ResultType>
where
    ConditionalSelectGen<usize, ResultType>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut UInt64ConditionalSelectGen<ResultType>) {
        UInt64ConditionalSelectGen::<ResultType>::destroy(&*this)
    }
}

pub static UINT64_CONDITIONAL_SELECT_GEN_F64_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<f64> {
            add_binop_use: |p0| unsafe {
                let p_ = (*p0).add_binop_use();
                p_.raw()
            },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_F32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<f32> {
            add_binop_use: |p0| unsafe {
                let p_ = (*p0).add_binop_use();
                p_.raw()
            },
            is32: |p0| unsafe { (*p0).is32() },
            _of: PhantomData,
        },
    },));

pub static UINT64_CONDITIONAL_SELECT_GEN_U32_VTABLE: rt::Const<(rt::VTable<UInt64ConditionalSelectGenVtable<u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UInt64ConditionalSelectGenVtable::<u32> {
            add_binop_use: |p0| unsafe {
                let p_ = (*p0).add_binop_use();
                p_.raw()
            },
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
        add_binop_use: |p0| unsafe {
            let p_ = (*p0).add_binop_use();
            p_.raw()
        },
        is32: |p0| unsafe { (*p0).is32() },
        _of: PhantomData,
    },
},));

impl<ResultType: Copy> AddBinopUse for UInt64ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn add_binop_use(&self) -> Ptr<Node> { UInt64ConditionalSelectGen::<ResultType>::add_binop_use(self) }
}

impl<ResultType: Copy> Is32 for UInt64ConditionalSelectGen<ResultType> {
    #[inline(always)]
    unsafe fn is32(&self) -> bool { UInt64ConditionalSelectGen::<ResultType>::is32(self) }
}

pub static INT32_CMP_OPCODES: rt::Const<[IrOpcodeValue; 5]> = rt::Const::new([
    IrOpcodeValue::Word32Equal,
    IrOpcodeValue::Int32LessThan,
    IrOpcodeValue::Int32LessThanOrEqual,
    IrOpcodeValue::Uint32LessThan,
    IrOpcodeValue::Uint32LessThanOrEqual,
]);

pub static INT32_BIN_OPCODES: rt::Const<[IrOpcodeValue; 6]> = rt::Const::new([
    IrOpcodeValue::Int32Add,
    IrOpcodeValue::Int32Sub,
    IrOpcodeValue::Int32Mul,
    IrOpcodeValue::Word32And,
    IrOpcodeValue::Word32Or,
    IrOpcodeValue::Word32Xor,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestWord32SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<i32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint32()
            )
        );
        if !rt::base_after!(features, CallHelper<i32>, RawMachineAssembler).machine().word32_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Int32(),
                            MachineType::Int32()
                        )
                    );
                    rt::scoped!(
                        UInt32ConditionalSelectGen<u32>,
                        gen_ = UInt32ConditionalSelectGen::<u32>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<u32>>(
                        m.base_raw_machine_assembler.machine().word32_select().op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2, 1);
                            let actual = m.call_i32(a, b, 2, 1);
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
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word32SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 239), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestWord32SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord32SelectCombineInt32CompareZeroTest>::new_select_combine_test_word32_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestWord32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt32CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestWord32SelectCombineInt32CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestWord32SelectCombineInt32CompareZeroTestVtable {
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
pub struct SelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestWord64SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<i32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int32()
            )
        );
        if !rt::base_after!(features, CallHelper<i32>, RawMachineAssembler).machine().word64_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Uint64(),
                            MachineType::Uint64()
                        )
                    );
                    rt::scoped!(
                        UInt32ConditionalSelectGen<usize>,
                        gen_ = UInt32ConditionalSelectGen::<usize>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<usize>>(
                        m.base_raw_machine_assembler.machine().word64_select().op(),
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
                            let expected = gen_.expected(a, b, c, d);
                            let actual = m.call_usize(a, b, c, d);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_word64_select_combine_int32_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word64SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 271), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestWord64SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord64SelectCombineInt32CompareZeroTest>::new_select_combine_test_word64_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestWord64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt32CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestWord64SelectCombineInt32CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestWord64SelectCombineInt32CompareZeroTestVtable {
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
pub struct SelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestFloat32SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint32()
            )
        );
        if !rt::base_after!(features, CallHelper<u32>, RawMachineAssembler).machine().float32_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Float32(),
                            MachineType::Float32()
                        )
                    );
                    rt::scoped!(
                        UInt32ConditionalSelectGen<f32>,
                        gen_ = UInt32ConditionalSelectGen::<f32>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<f32>>(
                        m.base_raw_machine_assembler.machine().float32_select().op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call_f32_2(a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float32_select_combine_int32_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 305)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 305), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 305), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestFloat32SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat32SelectCombineInt32CompareZeroTest>::new_select_combine_test_float32_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestFloat32SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt32CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt32CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestFloat32SelectCombineInt32CompareZeroTestVtable {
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
pub struct SelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestFloat64SelectCombineInt32CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint32()
            )
        );
        if !rt::base_after!(features, CallHelper<u32>, RawMachineAssembler).machine().float64_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT32_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT32_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint32(),
                            MachineType::Uint32(),
                            MachineType::Float64(),
                            MachineType::Float64()
                        )
                    );
                    rt::scoped!(
                        UInt32ConditionalSelectGen<f64>,
                        gen_ = UInt32ConditionalSelectGen::<f64>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt32ConditionalSelectGen<f64>>(
                        m.base_raw_machine_assembler.machine().float64_select().op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint32_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint32_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call_f64_2(a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float64_select_combine_int32_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64SelectCombineInt32CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 337)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 337), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 337), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestFloat64SelectCombineInt32CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat64SelectCombineInt32CompareZeroTest>::new_select_combine_test_float64_select_combine_int32_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestFloat64SelectCombineInt32CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt32CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt32CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT32_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestFloat64SelectCombineInt32CompareZeroTestVtable {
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

pub static INT64_BIN_OPCODES: rt::Const<[IrOpcodeValue; 6]> = rt::Const::new([
    IrOpcodeValue::Int64Add,
    IrOpcodeValue::Int64Sub,
    IrOpcodeValue::Int64Mul,
    IrOpcodeValue::Word64And,
    IrOpcodeValue::Word64Or,
    IrOpcodeValue::Word64Xor,
]);

pub static INT64_CMP_OPCODES: rt::Const<[IrOpcodeValue; 5]> = rt::Const::new([
    IrOpcodeValue::Word64Equal,
    IrOpcodeValue::Int64LessThan,
    IrOpcodeValue::Int64LessThanOrEqual,
    IrOpcodeValue::Uint64LessThan,
    IrOpcodeValue::Uint64LessThanOrEqual,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestWord32SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<i32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Int32()
            )
        );
        if !rt::base_after!(features, CallHelper<i32>, RawMachineAssembler).machine().word32_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<u32>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Int32(),
                            MachineType::Int32()
                        )
                    );
                    rt::scoped!(
                        UInt64ConditionalSelectGen<u32>,
                        gen_ = UInt64ConditionalSelectGen::<u32>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<u32>>(
                        m.base_raw_machine_assembler.machine().word32_select().op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2, 1);
                            let actual = m.call_i32(a, b, 2, 1);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_word32_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word32SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 378)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 378), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 378), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestWord32SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord32SelectCombineInt64CompareZeroTest>::new_select_combine_test_word32_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestWord32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestWord32SelectCombineInt64CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestWord32SelectCombineInt64CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_WORD32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestWord32SelectCombineInt64CompareZeroTestVtable {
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
pub struct SelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestWord64SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint32()
            )
        );
        if !rt::base_after!(features, CallHelper<u32>, RawMachineAssembler).machine().word64_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<usize>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Uint64()
                        )
                    );
                    rt::scoped!(
                        UInt64ConditionalSelectGen<usize>,
                        gen_ = UInt64ConditionalSelectGen::<usize>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<usize>>(
                        m.base_raw_machine_assembler.machine().word64_select().op(),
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
                            let expected = gen_.expected(a, b, c, d);
                            let actual = m.call_usize(a, b, c, d);
                            check_eq!(expected, actual, c"expected == actual");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_word64_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Word64SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 410)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 410), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestWord64SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestWord64SelectCombineInt64CompareZeroTest>::new_select_combine_test_word64_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestWord64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestWord64SelectCombineInt64CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestWord64SelectCombineInt64CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_WORD64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestWord64SelectCombineInt64CompareZeroTestVtable {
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
pub struct SelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestFloat32SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint32()
            )
        );
        if !rt::base_after!(features, CallHelper<u32>, RawMachineAssembler).machine().float32_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f32>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Float32(),
                            MachineType::Float32()
                        )
                    );
                    rt::scoped!(
                        UInt64ConditionalSelectGen<f32>,
                        gen_ = UInt64ConditionalSelectGen::<f32>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<f32>>(
                        m.base_raw_machine_assembler.machine().float32_select().op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call_f32_2(a, b, 2.0, 1.0);
                            check_float_eq!(expected, actual, c"FloatWrapper(expected) == FloatWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float32_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float32SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 444)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 444), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 444), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestFloat32SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat32SelectCombineInt64CompareZeroTest>::new_select_combine_test_float32_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestFloat32SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt64CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestFloat32SelectCombineInt64CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_FLOAT32_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestFloat32SelectCombineInt64CompareZeroTestVtable {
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
pub struct SelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(SelectCombineTestFloat64SelectCombineInt64CompareZeroTest, base: TestWithIsolateAndZone);

impl SelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            features = RawMachineAssemblerTester::<u32>::construct_with_arg(
                TestWithIsolate::i_isolate(self),
                self.zone(),
                MachineType::Uint32()
            )
        );
        if !rt::base_after!(features, CallHelper<u32>, RawMachineAssembler).machine().float64_select().is_supported() {
            return;
        }
        for config in rt::values_in(GRAPH_CONFIGS.p()) {
            for cmp in rt::values_in(INT64_CMP_OPCODES.p()) {
                for bin in rt::values_in(INT64_BIN_OPCODES.p()) {
                    rt::object!(
                        m = BufferedRawMachineAssemblerTester::<f64>::construct_with_4_args(
                            TestWithIsolate::i_isolate(self),
                            self.zone(),
                            MachineType::Uint64(),
                            MachineType::Uint64(),
                            MachineType::Float64(),
                            MachineType::Float64()
                        )
                    );
                    rt::scoped!(
                        UInt64ConditionalSelectGen<f64>,
                        gen_ = UInt64ConditionalSelectGen::<f64>::new(m, config, cmp, bin)
                    );
                    let lhs = m.parameter(0);
                    let rhs = m.parameter(1);
                    let tval = m.parameter(2);
                    let fval = m.parameter(3);
                    gen_.build_graph::<UInt64ConditionalSelectGen<f64>>(
                        m.base_raw_machine_assembler.machine().float64_select().op(),
                        lhs,
                        rhs,
                        tval,
                        fval,
                    );
                    let range = ValueHelper::uint64_vector();
                    for a in rt::values(range.begin(), range.end()) {
                        let range_2 = ValueHelper::uint64_vector();
                        for b in rt::values(range_2.begin(), range_2.end()) {
                            let expected = gen_.expected(a, b, 2.0, 1.0);
                            let actual = m.call_f64_2(a, b, 2.0, 1.0);
                            check_double_eq!(expected, actual, c"DoubleWrapper(expected) == DoubleWrapper(actual)");
                        }
                    }
                }
            }
        }
    }
}

pub static SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_select_combine_test_float64_select_combine_int64_compare_zero_test_test_info() {
    *SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SelectCombineTest".p(), rt::zeroed!(allocator<i8>))).0), c"Float64SelectCombineInt64CompareZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 476)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 476), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/select-combine-unittest.cc".p(), 476), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSelectCombineTestFloat64SelectCombineInt64CompareZeroTest>(TestFactoryImpl::<SelectCombineTestFloat64SelectCombineInt64CompareZeroTest>::new_select_combine_test_float64_select_combine_int64_compare_zero_test())).0).release().cast())
    };
}

impl SelectCombineTestFloat64SelectCombineInt64CompareZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable {
    pub destroy: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub delete: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub set_up: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub tear_down: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub test_body: unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt64CompareZeroTest),
    pub setup:
        unsafe fn(*mut SelectCombineTestFloat64SelectCombineInt64CompareZeroTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SELECT_COMBINE_TEST_FLOAT64_SELECT_COMBINE_INT64_COMPARE_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<SelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SelectCombineTestFloat64SelectCombineInt64CompareZeroTestVtable {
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
